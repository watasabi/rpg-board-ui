//! WebSocket: envia a cada usuário os eventos do hub já filtrados por permissão.

use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

use crate::SharedState;
use crate::auth::{self, AuthUser};
use crate::combat;
use crate::error::AppError;
use crate::hub::HubEvent;
use crate::routes::{character_view, viewer_for};
use crate::store;
use crate::views::ChatMessageView;

const KEEPALIVE: Duration = Duration::from_secs(30);

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    pub token: String,
}

/// `GET /api/ws?token=…`: autentica pelo token da query e faz o upgrade.
pub async fn handler(
    State(state): State<SharedState>,
    Query(query): Query<WsQuery>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, AppError> {
    let user = auth::authenticate(&state.pool, &query.token)
        .await?
        .ok_or(AppError::Unauthorized)?;
    Ok(upgrade.on_upgrade(move |socket| session(socket, state, user)))
}

async fn session(socket: WebSocket, state: SharedState, user: AuthUser) {
    let (mut sender, mut receiver) = socket.split();
    let mut events = state.hub.subscribe();
    let mut keepalive = tokio::time::interval(KEEPALIVE);
    keepalive.tick().await;
    loop {
        tokio::select! {
            event = events.recv() => {
                let text = match event {
                    Ok(event) => match render(&state, &user, event).await {
                        Ok(Some(value)) => value.to_string(),
                        Ok(None) => continue,
                        Err(err) => {
                            tracing::warn!(error = ?err, "falha ao montar evento do WebSocket");
                            continue;
                        }
                    },
                    Err(RecvError::Lagged(_)) => json!({"type": "resync"}).to_string(),
                    Err(RecvError::Closed) => break,
                };
                if sender.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
            _ = keepalive.tick() => {
                if sender.send(Message::Ping(Bytes::new())).await.is_err() {
                    break;
                }
            }
            incoming = receiver.next() => match incoming {
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
        }
    }
}

/// Monta a mensagem de um evento para o usuário; `None` quando ele não pode ver o evento.
async fn render(
    state: &SharedState,
    user: &AuthUser,
    event: HubEvent,
) -> Result<Option<Value>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let value = match event {
        HubEvent::CharacterChanged { id } => {
            let Some(row) = store::character(&mut conn, &id).await? else {
                return Ok(None);
            };
            let viewer = viewer_for(&mut conn, &user.id, &row).await?;
            let Some(view) = character_view(&row, &viewer, state.comp)? else {
                return Ok(None);
            };
            let mut value = serde_json::to_value(view)?;
            value["type"] = json!("character");
            value["id"] = json!(id);
            value
        }
        HubEvent::CharacterDeleted { id } => json!({"type": "character_deleted", "id": id}),
        HubEvent::CombatChanged { campaign_id } => {
            let Some(role) = store::member_role(&mut conn, &campaign_id, &user.id).await? else {
                return Ok(None);
            };
            let data = combat::load_data(&mut conn, &campaign_id).await?;
            let combat = if data.active {
                let rows = store::characters_in_campaign(&mut conn, &campaign_id).await?;
                let snaps = combat::snapshots(&rows, state.comp)?;
                serde_json::to_value(data.view(&snaps, role == "gm"))?
            } else {
                Value::Null
            };
            json!({"type": "combat", "campaign_id": campaign_id, "combat": combat})
        }
        HubEvent::Chat {
            campaign_id,
            message_id,
        } => {
            let Some(role) = store::member_role(&mut conn, &campaign_id, &user.id).await? else {
                return Ok(None);
            };
            let Some(row) = store::chat_by_id(&mut conn, message_id).await? else {
                return Ok(None);
            };
            if row.visibility == "gm" && role != "gm" {
                return Ok(None);
            }
            let message: ChatMessageView = ChatMessageView::from_row(row)?;
            json!({"type": "chat", "campaign_id": campaign_id, "message": message})
        }
        HubEvent::CampaignDeleted { campaign_id } => {
            json!({"type": "campaign_deleted", "campaign_id": campaign_id})
        }
        HubEvent::CampaignChanged { campaign_id } => {
            if store::member_role(&mut conn, &campaign_id, &user.id)
                .await?
                .is_none()
            {
                return Ok(None);
            }
            json!({"type": "campaign", "campaign_id": campaign_id})
        }
    };
    Ok(Some(value))
}
