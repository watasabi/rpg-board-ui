//! Servidor do app de fichas: API REST em `/api`, WebSocket em `/api/ws` e
//! arquivos estáticos da UI. O servidor é a única autoridade das regras: os
//! derivados e as rolagens são calculados por `rpg_rules`.

pub mod auth;
pub mod combat;
pub mod config;
pub mod db;
pub mod error;
pub mod hub;
pub mod local;
pub mod perm;
pub mod routes;
pub mod sheet;
pub mod store;
pub mod views;
pub mod ws;

use std::{path::Path, sync::Arc};

use axum::{Router, body::Bytes};
use rpg_rules::content::Compendium;
use sqlx::SqlitePool;

/// Estado compartilhado pelos handlers.
pub struct AppState {
    pub pool: SqlitePool,
    pub comp: &'static Compendium,
    pub hub: hub::Hub,
    pub allow_registration: bool,
    /// Compêndio serializado uma vez na subida (corpo de `GET /api/compendium`).
    pub compendium_body: Bytes,
    pub compendium_etag: String,
}

pub type SharedState = Arc<AppState>;

impl AppState {
    /// Serializa o compêndio e calcula o ETag a partir dos bytes.
    pub fn new(
        pool: SqlitePool,
        comp: &'static Compendium,
        allow_registration: bool,
    ) -> anyhow::Result<SharedState> {
        let body = serde_json::to_vec(comp)?;
        let compendium_etag = format!("\"{}\"", auth::sha256_hex(&body));
        Ok(Arc::new(Self {
            pool,
            comp,
            hub: hub::Hub::new(),
            allow_registration,
            compendium_body: Bytes::from(body),
            compendium_etag,
        }))
    }
}

/// Monta só a API e o WebSocket em `/api`; quem embute o servidor acrescenta a própria UI.
pub fn api(state: SharedState) -> Router {
    routes::api_router(state)
}

/// Monta o roteador completo (API, WebSocket e UI estática em `web_dir`).
pub fn app(state: SharedState, web_dir: &Path) -> Router {
    routes::router(state, web_dir)
}
