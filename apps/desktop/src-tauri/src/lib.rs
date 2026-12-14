//! Casca Tauri 2 do RPG Board: carrega a mesma UI web (`apps/web/build`) e
//! conversa com um servidor `rpg-board-server` remoto configurado em `/connect`.
//! Não contém regras de jogo nem lógica de negócio — só a janela do app.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("erro ao rodar a aplicação Tauri");
}
