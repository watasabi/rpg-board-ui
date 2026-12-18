//! Servidor embutido: escuta local permanente e, sob demanda, a sala aberta na rede.

use anyhow::Context;
use axum::{
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    Router,
};
use rpg_server::{db, local, views::User, AppState, SharedState};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tokio::{net::TcpListener, sync::OnceCell};

/// Porta da sala; a mesma do `rpg-board-server`, para os jogadores usarem sempre o mesmo endereço.
const ROOM_PORT: u16 = 7420;

/// Endereço e sessão do servidor deste PC.
#[derive(Clone, Serialize)]
pub struct LocalServer {
    url: String,
    token: String,
    user: User,
}

/// Endereço deste PC em uma das redes (LAN, VPN…).
#[derive(Clone, Serialize)]
pub struct RoomAddress {
    network: String,
    url: String,
}

#[derive(Clone, Serialize)]
pub struct Room {
    addresses: Vec<RoomAddress>,
}

struct Running {
    server: LocalServer,
    state: SharedState,
}

#[derive(Default)]
pub struct Host {
    running: OnceCell<Running>,
    room: OnceCell<()>,
}

impl Host {
    pub async fn local(&self, app: &AppHandle) -> anyhow::Result<LocalServer> {
        Ok(self.running(app).await?.server.clone())
    }

    pub async fn open_room(&self, app: &AppHandle) -> anyhow::Result<Room> {
        let running = self.running(app).await?;
        self.room
            .get_or_try_init(|| async {
                let listener = TcpListener::bind(("0.0.0.0", ROOM_PORT))
                    .await
                    .with_context(|| {
                        format!("Não foi possível abrir a sala na porta {ROOM_PORT}; outro programa pode estar usando essa porta")
                    })?;
                serve(listener, room_router(app.clone(), running.state.clone()));
                anyhow::Ok(())
            })
            .await?;
        Ok(room())
    }

    pub fn current_room(&self) -> Option<Room> {
        self.room.get().map(|()| room())
    }

    async fn running(&self, app: &AppHandle) -> anyhow::Result<&Running> {
        self.running.get_or_try_init(|| start(app)).await
    }
}

async fn start(app: &AppHandle) -> anyhow::Result<Running> {
    let dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("sem acesso à pasta {}", dir.display()))?;
    let pool = db::open_file(&dir.join("rpg-board.db"))
        .await
        .context("falha ao abrir o banco de dados")?;
    let state = AppState::new(pool, rpg_content::embedded(), true)?;
    let session = local::local_session(&state)
        .await
        .map_err(|e| anyhow::anyhow!("falha ao abrir a sessão local: {e:?}"))?;

    // Porta livre qualquer: só este app precisa conhecê-la.
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let url = format!("http://{}", listener.local_addr()?);
    serve(listener, rpg_server::api(state.clone()));

    Ok(Running {
        server: LocalServer {
            url,
            token: session.token,
            user: session.user,
        },
        state,
    })
}

fn serve(listener: TcpListener, router: Router) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = axum::serve(listener, router).await {
            eprintln!("servidor embutido parou: {e}");
        }
    });
}

/// API mais a UI embutida no app, para quem entra na sala pelo navegador.
fn room_router(app: AppHandle, state: SharedState) -> Router {
    rpg_server::api(state).fallback(move |uri: Uri| {
        let app = app.clone();
        async move { ui_asset(&app, uri.path()) }
    })
}

/// O resolvedor do Tauri já devolve `index.html` para as rotas da SPA.
fn ui_asset(app: &AppHandle, path: &str) -> Response {
    match app.asset_resolver().get(path.to_string()) {
        Some(asset) => (
            [(header::CONTENT_TYPE, asset.mime_type().to_string())],
            asset.bytes().to_vec(),
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Endereços IPv4 deste PC. Lidos a cada consulta: a VPN pode ser ligada com a sala já aberta.
fn room() -> Room {
    let addresses = local_ip_address::list_afinet_netifas()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(network, ip)| match ip {
            std::net::IpAddr::V4(v4) if !v4.is_loopback() && !v4.is_link_local() => {
                Some(RoomAddress {
                    network,
                    url: format!("http://{v4}:{ROOM_PORT}"),
                })
            }
            _ => None,
        })
        .collect();
    Room { addresses }
}
