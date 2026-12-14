//! Binário `rpg-board-server`: serve a API REST/WS e a UI estática.

use anyhow::Context;
use rpg_server::config::Config;
use rpg_server::{AppState, app, db};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::default().add_directive(config.log_level.into()))
        .init();

    let pool = db::open_file(&config.db_path).await?;
    let comp = rpg_content::embedded();
    let state = AppState::new(pool, comp, config.allow_registration)?;
    let listener = tokio::net::TcpListener::bind(&config.bind)
        .await
        .with_context(|| format!("não foi possível escutar em {}", config.bind))?;
    let local = listener.local_addr()?;
    tracing::info!(url = %format!("http://{local}"), db = %config.db_path.display(), "servidor iniciado");

    axum::serve(listener, app(state, &config.web_dir)).await?;
    Ok(())
}
