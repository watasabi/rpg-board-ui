//! Compêndio completo, com ETag para cache condicional.

use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::SharedState;

/// `GET /api/compendium` — 304 quando `If-None-Match` coincide com o ETag do conteúdo.
pub async fn get(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    let etag = HeaderValue::from_str(&state.compendium_etag).expect("ETag é ASCII");
    if headers.get(header::IF_NONE_MATCH) == Some(&etag) {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response();
    }
    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            ),
            (header::ETAG, etag),
        ],
        state.compendium_body.clone(),
    )
        .into_response()
}
