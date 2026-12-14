//! Erros da API e o extractor de JSON que os converte em `400`.

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use rpg_rules::validate::Issue;
use serde::{Serialize, de::DeserializeOwned};

/// Erro de API. Serializado como `{error, message?, issues?}`.
#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict(String),
    Validation { message: String, issues: Vec<Issue> },
    Internal(anyhow::Error),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    issues: Option<&'a [Issue]>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let AppError::Internal(err) = &self {
            tracing::error!("erro interno: {err:?}");
        }
        let (status, code, message, issues): (StatusCode, &str, Option<String>, Option<&[Issue]>) =
            match &self {
                AppError::BadRequest(m) => (
                    StatusCode::BAD_REQUEST,
                    "bad_request",
                    Some(m.clone()),
                    None,
                ),
                AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", None, None),
                AppError::Forbidden => (StatusCode::FORBIDDEN, "forbidden", None, None),
                AppError::NotFound => (StatusCode::NOT_FOUND, "not_found", None, None),
                AppError::Conflict(m) => (StatusCode::CONFLICT, "conflict", Some(m.clone()), None),
                AppError::Validation { message, issues } => (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "validation",
                    Some(message.clone()),
                    (!issues.is_empty()).then_some(issues.as_slice()),
                ),
                AppError::Internal(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    Some("erro interno".to_string()),
                    None,
                ),
            };
        let body = ErrorBody {
            error: code,
            message: message.as_deref(),
            issues,
        };
        (status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Internal(err.into())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Internal(err.into())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Internal(err)
    }
}

/// JSON do corpo; qualquer falha de leitura vira `400 bad_request`.
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(ApiJson(value)),
            Err(rejection @ JsonRejection::JsonDataError(_))
            | Err(rejection @ JsonRejection::JsonSyntaxError(_))
            | Err(rejection @ JsonRejection::MissingJsonContentType(_))
            | Err(rejection @ JsonRejection::BytesRejection(_)) => {
                Err(AppError::BadRequest(rejection.body_text()))
            }
            Err(rejection) => Err(AppError::BadRequest(rejection.body_text())),
        }
    }
}
