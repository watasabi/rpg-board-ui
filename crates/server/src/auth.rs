//! Senhas (argon2id), sessões por token e extractor de usuário autenticado.

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{Duration, SecondsFormat, Utc};
use sha2::{Digest, Sha256};
use sqlx::{SqliteConnection, SqlitePool};

use crate::{SharedState, error::AppError, store};

/// Validade de uma sessão, em dias.
const TOKEN_TTL_DAYS: i64 = 30;

/// Usuário autenticado pelo header `Authorization: Bearer <token>`.
pub struct AuthUser {
    pub id: String,
    pub username: String,
    pub token_hash: String,
}

/// SHA-256 em hexadecimal minúsculo.
pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Token de sessão: 32 bytes aleatórios em base64url.
pub fn new_token() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}

/// Gera o hash argon2id de uma senha (síncrono; use `hash_password_async` em rotas).
pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::encode_b64(&rand::random::<[u8; 16]>())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?;
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?;
    Ok(hash.to_string())
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

pub async fn hash_password_async(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(e.into()))?
}

pub async fn verify_password_async(password: String, hash: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| AppError::Internal(e.into()))
}

/// Cria uma sessão para o usuário. Só o hash do token é gravado; o token em claro volta ao cliente.
pub async fn create_session(
    conn: &mut SqliteConnection,
    user_id: &str,
) -> Result<String, AppError> {
    let token = new_token();
    let expires_at =
        (Utc::now() + Duration::days(TOKEN_TTL_DAYS)).to_rfc3339_opts(SecondsFormat::Millis, true);
    store::insert_token(conn, &sha256_hex(token.as_bytes()), user_id, &expires_at).await?;
    Ok(token)
}

/// Resolve um token de sessão válido para o usuário dono dele.
pub async fn authenticate(pool: &SqlitePool, token: &str) -> Result<Option<AuthUser>, AppError> {
    let token_hash = sha256_hex(token.as_bytes());
    let mut conn = pool.acquire().await?;
    let found = store::user_by_token(&mut conn, &token_hash, &store::now()).await?;
    Ok(found.map(|(id, username)| AuthUser {
        id,
        username,
        token_hash,
    }))
}

impl FromRequestParts<SharedState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &SharedState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        authenticate(&state.pool, token)
            .await?
            .ok_or(AppError::Unauthorized)
    }
}
