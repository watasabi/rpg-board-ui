//! Roteador HTTP (`/api`), estáticos da UI e helpers de acesso compartilhados pelos handlers.

pub mod auth;
pub mod campaigns;
pub mod characters;
pub mod combat;
pub mod compendium;
pub mod dice;

use std::path::Path;

use axum::Router;
use axum::http::{HeaderName, Method, header};
use axum::routing::{delete, get, post, put};
use rpg_rules::actions::LogEntry;
use sqlx::SqliteConnection;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

use crate::error::AppError;
use crate::perm::Viewer;
use crate::sheet;
use crate::store::{self, CharRow};
use crate::views::{CharacterView, ChatPayload};
use crate::{SharedState, ws};

/// Monta o roteador completo: API em `/api`, estáticos da UI com fallback para `index.html`.
pub fn router(state: SharedState, web_dir: &Path) -> Router {
    let spa = ServeDir::new(web_dir).fallback(ServeFile::new(web_dir.join("index.html")));
    with_layers(api_routes(state).fallback_service(spa))
}

/// Monta só a API em `/api`, sem UI.
pub fn api_router(state: SharedState) -> Router {
    with_layers(api_routes(state))
}

fn api_routes(state: SharedState) -> Router {
    let api = Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/compendium", get(compendium::get))
        .route("/dice", post(dice::roll))
        .route(
            "/characters",
            get(characters::list).post(characters::create),
        )
        .route("/characters/preview", post(characters::preview))
        .route(
            "/characters/{id}",
            get(characters::get_one).delete(characters::delete),
        )
        .route("/characters/{id}/build", put(characters::update_build))
        .route("/characters/{id}/campaign", put(characters::set_campaign))
        .route("/characters/{id}/actions", post(characters::action))
        .route("/characters/{id}/rolls", post(characters::roll))
        .route("/campaigns", get(campaigns::list).post(campaigns::create))
        .route("/campaigns/join", post(campaigns::join))
        .route(
            "/campaigns/{id}",
            get(campaigns::detail).delete(campaigns::delete),
        )
        .route("/campaigns/{id}/invite-code", post(campaigns::new_invite))
        .route(
            "/campaigns/{id}/members/{user_id}",
            delete(campaigns::remove_member),
        )
        .route(
            "/campaigns/{id}/chat",
            get(campaigns::chat_list).post(campaigns::chat_post),
        )
        .route("/campaigns/{id}/combat", get(combat::get))
        .route("/campaigns/{id}/combat/actions", post(combat::action))
        .route("/ws", get(ws::handler));

    Router::new().nest("/api", api).with_state(state)
}

/// Compressão e CORS, comuns ao servidor dedicado e ao embutido no app desktop.
fn with_layers(router: Router) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::any())
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::HEAD,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::IF_NONE_MATCH,
        ])
        .expose_headers([HeaderName::from_static("etag")]);

    router.layer(CompressionLayer::new()).layer(cors)
}

/// Relação do usuário com a ficha, calculada a partir do banco.
pub async fn viewer_for(
    conn: &mut SqliteConnection,
    user_id: &str,
    row: &CharRow,
) -> Result<Viewer, AppError> {
    let (is_gm, is_member) = match row.campaign_id.as_deref() {
        Some(campaign_id) => {
            let gm = store::campaign(conn, campaign_id)
                .await?
                .is_some_and(|c| c.gm_user_id == user_id);
            let member = gm
                || store::member_role(conn, campaign_id, user_id)
                    .await?
                    .is_some();
            (gm, member)
        }
        None => (false, false),
    };
    Ok(Viewer {
        user_id: user_id.to_owned(),
        is_owner: row.owner_user_id == user_id,
        is_gm,
        is_member,
    })
}

/// Visão da ficha para o usuário: completa, resumida ou nenhuma (`None`).
pub fn character_view(
    row: &CharRow,
    viewer: &Viewer,
    comp: &rpg_rules::content::Compendium,
) -> Result<Option<CharacterView>, AppError> {
    if viewer.can_view_full() {
        let loaded = sheet::load(row, comp)?;
        Ok(Some(CharacterView::full(loaded.sheet)))
    } else if viewer.can_view_summary() {
        let loaded = sheet::load(row, comp)?;
        Ok(Some(CharacterView::Summary {
            summary: sheet::summarize(&loaded.sheet),
        }))
    } else {
        Ok(None)
    }
}

/// Papel do usuário na campanha; não-membro recebe 404 para não revelar a existência da mesa.
pub async fn member_role_or_404(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
) -> Result<String, AppError> {
    store::member_role(conn, campaign_id, user_id)
        .await?
        .ok_or(AppError::NotFound)
}

pub fn require_gm(role: &str) -> Result<(), AppError> {
    if role == "gm" {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

/// Carrega a linha de um personagem; inexistente vira 404.
pub async fn load_row(conn: &mut SqliteConnection, id: &str) -> Result<CharRow, AppError> {
    store::character(conn, id).await?.ok_or(AppError::NotFound)
}

/// Persiste uma mensagem de chat da campanha e devolve o id gerado.
pub async fn post_chat(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
    character_id: Option<&str>,
    visibility: &str,
    payload: &ChatPayload,
) -> Result<i64, AppError> {
    let json = sheet::to_json(payload)?;
    Ok(store::insert_chat(conn, campaign_id, user_id, character_id, visibility, &json).await?)
}

/// Converte o registro de uma ação em mensagens de chat: concentração tem payload próprio.
pub fn chat_payloads(log: Vec<LogEntry>, character_id: &str) -> Vec<ChatPayload> {
    log.into_iter()
        .map(|entry| match entry {
            LogEntry::ConcentrationCheck { dc } => ChatPayload::Concentration {
                character_id: character_id.to_owned(),
                dc,
            },
            other => ChatPayload::Log {
                entries: vec![other],
                character_id: Some(character_id.to_owned()),
            },
        })
        .collect()
}
