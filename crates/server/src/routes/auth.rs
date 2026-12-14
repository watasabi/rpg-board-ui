//! Registro, login, logout e identidade do usuário.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::SharedState;
use crate::auth::{self, AuthUser};
use crate::error::{ApiJson, AppError};
use crate::sheet::invalid;
use crate::store;
use crate::views::{AuthResponse, User};

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}

/// `POST /api/auth/register` — cria a conta e devolve o token de sessão.
pub async fn register(
    State(state): State<SharedState>,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    if !state.allow_registration {
        return Err(AppError::Forbidden);
    }
    let username = normalize_username(&body.username)?;
    if body.password.chars().count() < 8 {
        return Err(invalid(
            "password",
            "a senha deve ter ao menos 8 caracteres",
        ));
    }
    let hash = auth::hash_password_async(body.password).await?;
    let id = Uuid::new_v4().to_string();

    let mut conn = state.pool.acquire().await?;
    match store::insert_user(&mut conn, &id, &username, &hash).await {
        Ok(()) => {}
        Err(e) if store::is_unique_violation(&e) => {
            return Err(AppError::Conflict("username_taken".into()));
        }
        Err(e) => return Err(e.into()),
    }
    let token = auth::create_session(&mut conn, &id).await?;
    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            user: User { id, username },
        }),
    ))
}

/// `POST /api/auth/login` — credenciais inválidas retornam 401 sem indicar qual campo falhou.
pub async fn login(
    State(state): State<SharedState>,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<Json<AuthResponse>, AppError> {
    let username = body.username.trim().to_lowercase();
    let mut conn = state.pool.acquire().await?;
    let row = store::user_by_username(&mut conn, &username)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !auth::verify_password_async(body.password, row.password_hash).await? {
        return Err(AppError::Unauthorized);
    }
    let token = auth::create_session(&mut conn, &row.id).await?;
    Ok(Json(AuthResponse {
        token,
        user: User {
            id: row.id,
            username: row.username,
        },
    }))
}

/// `POST /api/auth/logout` — invalida o token atual.
pub async fn logout(
    State(state): State<SharedState>,
    user: AuthUser,
) -> Result<StatusCode, AppError> {
    let mut conn = state.pool.acquire().await?;
    store::delete_token(&mut conn, &user.token_hash).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/me`.
pub async fn me(user: AuthUser) -> Json<User> {
    Json(User {
        id: user.id,
        username: user.username,
    })
}

fn normalize_username(raw: &str) -> Result<String, AppError> {
    let username = raw.trim().to_lowercase();
    let valid_chars = username
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'));
    if !(3..=32).contains(&username.len()) || !valid_chars {
        return Err(invalid(
            "username",
            "use de 3 a 32 caracteres: letras, números, _, . ou -",
        ));
    }
    Ok(username)
}
