//! Mesas: criação, convite, membros e chat da campanha.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use rand::Rng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::characters::publish_chat;
use super::{character_view, member_role_or_404, post_chat, require_gm, viewer_for};
use crate::SharedState;
use crate::auth::AuthUser;
use crate::db;
use crate::error::{ApiJson, AppError};
use crate::hub::HubEvent;
use crate::store;
use crate::views::{
    CampaignDetail, CampaignListItem, CharacterView, ChatMessageView, ChatPayload, Member,
};

/// Alfabeto do código de convite: sem `0/O/1/I` para evitar confusão ao digitar.
const INVITE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const INVITE_LEN: usize = 6;
const NAME_MAX: usize = 100;
const TEXT_MAX: usize = 2000;

/// Gera um código de convite aleatório (sem segurar o RNG através de `.await`).
fn new_invite_code() -> String {
    let mut rng = rand::thread_rng();
    (0..INVITE_LEN)
        .map(|_| INVITE_ALPHABET[rng.gen_range(0..INVITE_ALPHABET.len())] as char)
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct CreateCampaign {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CampaignCreated {
    pub id: String,
    pub name: String,
    pub invite_code: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinCampaign {
    pub invite_code: String,
}

#[derive(Debug, Serialize)]
pub struct InviteCode {
    pub invite_code: String,
}

#[derive(Debug, Deserialize)]
pub struct ChatQuery {
    pub before: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct PostChat {
    pub text: String,
    pub visibility: String,
}

/// `GET /campaigns`: mesas do usuário com o papel dele.
pub async fn list(
    State(state): State<SharedState>,
    user: AuthUser,
) -> Result<Json<Vec<CampaignListItem>>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let rows = store::campaigns_of_user(&mut conn, &user.id).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| CampaignListItem {
                id: r.id,
                name: r.name,
                role: r.role,
            })
            .collect(),
    ))
}

/// `POST /campaigns`: cria a mesa; o criador vira GM e recebe o código de convite.
pub async fn create(
    State(state): State<SharedState>,
    user: AuthUser,
    ApiJson(body): ApiJson<CreateCampaign>,
) -> Result<(StatusCode, Json<CampaignCreated>), AppError> {
    let name = body.name.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX {
        return Err(AppError::BadRequest(format!(
            "nome da mesa deve ter entre 1 e {NAME_MAX} caracteres"
        )));
    }
    let id = Uuid::new_v4().to_string();
    let mut tx = db::begin_write(&state.pool).await?;
    let mut code = new_invite_code();
    while store::campaign_by_invite(&mut tx, &code).await?.is_some() {
        code = new_invite_code();
    }
    store::insert_campaign(&mut tx, &id, name, &user.id, &code).await?;
    store::insert_member(&mut tx, &id, &user.id, "gm").await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(CampaignCreated {
            id,
            name: name.to_owned(),
            invite_code: code,
        }),
    ))
}

/// `POST /campaigns/join`: entra na mesa pelo código; idempotente para quem já é membro.
pub async fn join(
    State(state): State<SharedState>,
    user: AuthUser,
    ApiJson(body): ApiJson<JoinCampaign>,
) -> Result<Json<CampaignListItem>, AppError> {
    let code = body.invite_code.trim().to_ascii_uppercase();
    let mut tx = db::begin_write(&state.pool).await?;
    let campaign = store::campaign_by_invite(&mut tx, &code)
        .await?
        .ok_or(AppError::NotFound)?;
    let role = match store::member_role(&mut tx, &campaign.id, &user.id).await? {
        Some(role) => role,
        None => {
            store::insert_member(&mut tx, &campaign.id, &user.id, "player").await?;
            tx.commit().await?;
            state.hub.publish(HubEvent::CampaignChanged {
                campaign_id: campaign.id.clone(),
            });
            "player".to_owned()
        }
    };
    Ok(Json(CampaignListItem {
        id: campaign.id,
        name: campaign.name,
        role,
    }))
}

/// `GET /campaigns/{id}`: membros e fichas visíveis; só o GM recebe o código de convite.
pub async fn detail(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<CampaignDetail>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let campaign = store::campaign(&mut conn, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    let role = member_role_or_404(&mut conn, &id, &user.id).await?;
    let members = store::members(&mut conn, &id)
        .await?
        .into_iter()
        .map(|m| Member {
            user_id: m.user_id,
            username: m.username,
            role: m.role,
        })
        .collect();
    let mut characters: Vec<CharacterView> = Vec::new();
    for row in store::characters_in_campaign(&mut conn, &id).await? {
        let viewer = viewer_for(&mut conn, &user.id, &row).await?;
        if let Some(view) = character_view(&row, &viewer, state.comp)? {
            characters.push(view);
        }
    }
    let invite_code = (role == "gm").then_some(campaign.invite_code);
    Ok(Json(CampaignDetail {
        id: campaign.id,
        name: campaign.name,
        role,
        invite_code,
        members,
        characters,
    }))
}

/// `DELETE /campaigns/{id}`: exclui a mesa (só GM). As fichas continuam com os donos.
pub async fn delete(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let mut tx = db::begin_write(&state.pool).await?;
    let role = member_role_or_404(&mut tx, &id, &user.id).await?;
    require_gm(&role)?;
    let characters = store::characters_in_campaign(&mut tx, &id).await?;
    store::delete_campaign(&mut tx, &id).await?;
    tx.commit().await?;
    state
        .hub
        .publish(HubEvent::CampaignDeleted { campaign_id: id });
    for row in characters {
        state.hub.publish(HubEvent::CharacterChanged { id: row.id });
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /campaigns/{id}/invite-code`: gera um novo código de convite (só GM).
pub async fn new_invite(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<InviteCode>, AppError> {
    let mut tx = db::begin_write(&state.pool).await?;
    let role = member_role_or_404(&mut tx, &id, &user.id).await?;
    require_gm(&role)?;
    let mut code = new_invite_code();
    while store::campaign_by_invite(&mut tx, &code).await?.is_some() {
        code = new_invite_code();
    }
    store::set_invite_code(&mut tx, &id, &code).await?;
    tx.commit().await?;
    state
        .hub
        .publish(HubEvent::CampaignChanged { campaign_id: id });
    Ok(Json(InviteCode { invite_code: code }))
}

/// `DELETE /campaigns/{id}/members/{user_id}`: tira um jogador da mesa e desvincula as fichas dele.
/// O GM tira qualquer jogador; o jogador só sai por conta própria.
pub async fn remove_member(
    State(state): State<SharedState>,
    user: AuthUser,
    Path((id, target)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let mut tx = db::begin_write(&state.pool).await?;
    let role = member_role_or_404(&mut tx, &id, &user.id).await?;
    if target != user.id {
        require_gm(&role)?;
    }
    let target_role = store::member_role(&mut tx, &id, &target)
        .await?
        .ok_or(AppError::NotFound)?;
    if target_role == "gm" {
        return Err(AppError::BadRequest(
            "o mestre não pode ser removido da mesa".into(),
        ));
    }
    let affected = store::character_ids_of(&mut tx, &id, &target).await?;
    store::unlink_characters(&mut tx, &id, &target).await?;
    store::delete_member(&mut tx, &id, &target).await?;
    tx.commit().await?;
    state
        .hub
        .publish(HubEvent::CampaignChanged { campaign_id: id });
    for character_id in affected {
        state
            .hub
            .publish(HubEvent::CharacterChanged { id: character_id });
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /campaigns/{id}/chat`: página de mensagens, da mais nova para a mais antiga.
/// Jogadores não recebem mensagens `gm`.
pub async fn chat_list(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    Query(query): Query<ChatQuery>,
) -> Result<Json<Vec<ChatMessageView>>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let role = member_role_or_404(&mut conn, &id, &user.id).await?;
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let include_gm = role == "gm";
    let rows = store::chat_page(&mut conn, &id, query.before, limit, include_gm).await?;
    let views = rows
        .into_iter()
        .map(ChatMessageView::from_row)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(views))
}

/// `POST /campaigns/{id}/chat`: mensagem de texto da mesa.
pub async fn chat_post(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<PostChat>,
) -> Result<(StatusCode, Json<ChatMessageView>), AppError> {
    let text = body.text.trim();
    if text.is_empty() || text.chars().count() > TEXT_MAX {
        return Err(AppError::BadRequest(format!(
            "mensagem deve ter entre 1 e {TEXT_MAX} caracteres"
        )));
    }
    if body.visibility != "public" && body.visibility != "gm" {
        return Err(AppError::BadRequest(
            "visibilidade deve ser public ou gm".into(),
        ));
    }
    let mut tx = db::begin_write(&state.pool).await?;
    member_role_or_404(&mut tx, &id, &user.id).await?;
    let payload = ChatPayload::Text {
        text: text.to_owned(),
    };
    let message_id = post_chat(&mut tx, &id, &user.id, None, &body.visibility, &payload).await?;
    let row = store::chat_by_id(&mut tx, message_id)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("mensagem gravada não encontrada")))?;
    let view = ChatMessageView::from_row(row)?;
    tx.commit().await?;
    publish_chat(&state, Some(&id), vec![message_id]);
    Ok((StatusCode::CREATED, Json(view)))
}
