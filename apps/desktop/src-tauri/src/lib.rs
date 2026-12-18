//! App desktop do RPG Board: a mesma UI web (`apps/web/build`) com o servidor embutido.
//!
//! O servidor local só atende este PC. A rede só enxerga o app depois de `open_room`.
//! As regras de jogo continuam todas no `rpg_server`; aqui só há a janela e a inicialização.

mod host;

use host::{Host, LocalServer, Room};
use tauri::{AppHandle, State};

/// Sobe o servidor deste PC (uma vez) e devolve o endereço e a sessão do usuário local.
#[tauri::command]
async fn local_server(app: AppHandle, host: State<'_, Host>) -> Result<LocalServer, String> {
    host.local(&app)
        .await
        .map_err(|e| format!("Não foi possível iniciar o servidor deste PC: {e:#}"))
}

/// Abre a sala: passa a aceitar jogadores da LAN/VPN até o app ser fechado.
#[tauri::command]
async fn open_room(app: AppHandle, host: State<'_, Host>) -> Result<Room, String> {
    host.open_room(&app).await.map_err(|e| format!("{e:#}"))
}

/// Sala aberta no momento, se houver.
#[tauri::command]
async fn current_room(host: State<'_, Host>) -> Result<Option<Room>, String> {
    Ok(host.current_room())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Host::default())
        .invoke_handler(tauri::generate_handler![
            local_server,
            open_room,
            current_room
        ])
        .run(tauri::generate_context!())
        .expect("erro ao rodar a aplicação Tauri");
}
