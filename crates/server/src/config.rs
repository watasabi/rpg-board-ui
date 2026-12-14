//! Configuração por variáveis de ambiente, com padrões para uso local.

use std::{env, path::PathBuf};

use anyhow::bail;
use tracing::Level;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind: String,
    pub db_path: PathBuf,
    pub web_dir: PathBuf,
    pub allow_registration: bool,
    pub log_level: Level,
}

impl Config {
    /// Lê `RPG_BIND`, `RPG_DB`, `RPG_WEB_DIR`, `RPG_ALLOW_REGISTRATION` e `RUST_LOG`.
    /// `RUST_LOG` aceita um nível simples (`info`, `debug`…); valores não reconhecidos usam `info`.
    pub fn from_env() -> anyhow::Result<Self> {
        let allow_registration = parse_bool(&env_or("RPG_ALLOW_REGISTRATION", "true"))?;
        let log_level = env::var("RUST_LOG")
            .ok()
            .and_then(|v| v.parse::<Level>().ok())
            .unwrap_or(Level::INFO);
        Ok(Self {
            bind: env_or("RPG_BIND", "0.0.0.0:7420"),
            db_path: PathBuf::from(env_or("RPG_DB", "./rpg-board.db")),
            web_dir: PathBuf::from(env_or("RPG_WEB_DIR", "./apps/web/build")),
            allow_registration,
            log_level,
        })
    }
}

fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn parse_bool(value: &str) -> anyhow::Result<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        other => bail!("valor booleano inválido: {other}"),
    }
}
