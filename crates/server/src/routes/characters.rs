//! Personagens: criação, leitura, edição de build, campanha, ações e rolagens.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use rpg_rules::actions::{
    self, CharacterAction, DeathSavePurpose, LogEntry, RollKind, RollOutcome, RollRequest,
    RollVisibility,
};
use rpg_rules::character::{ActiveEffect, CharacterBuild, CharacterState};
use rpg_rules::derive::{CharacterSheet, CharacterSummary};
use rpg_rules::expr::RollTerm;
use rpg_rules::validate::Issue;
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use uuid::Uuid;

use super::{character_view, chat_payloads, load_row, post_chat, viewer_for};
use crate::auth::AuthUser;
use crate::db;
use crate::error::{ApiJson, AppError};
use crate::hub::HubEvent;
use crate::sheet::{self, Loaded};
use crate::store::{self, CharRow};
use crate::views::{CharacterView, ChatPayload};
use crate::{SharedState, combat};

#[derive(Deserialize)]
pub struct BuildBody {
    build: CharacterBuild,
}

#[derive(Deserialize)]
pub struct CreateBody {
    build: CharacterBuild,
    /// Estado de uma ficha trazida de outro servidor; ausente em personagem novo.
    state: Option<CharacterState>,
}

#[derive(Deserialize)]
pub struct UpdateBody {
    version: i64,
    build: CharacterBuild,
    /// Estado vindo da cópia da ficha em outro servidor; ausente numa edição comum.
    state: Option<CharacterState>,
}

#[derive(Deserialize)]
pub struct CampaignBody {
    campaign_id: Option<String>,
}

#[derive(Deserialize)]
pub struct ActionBody {
    action: CharacterAction,
    source_character_id: Option<String>,
}

#[derive(Deserialize)]
pub struct RollBody {
    #[serde(flatten)]
    request: RollRequest,
    /// CD de Concentração, quando a rolagem é o teste que a mantém.
    dc: Option<i64>,
}

#[derive(Serialize)]
pub struct CharacterList {
    owned: Vec<CharacterSummary>,
    campaign: Vec<CharacterSummary>,
}

#[derive(Serialize)]
pub struct PreviewResponse {
    sheet: CharacterSheet,
    issues: Vec<Issue>,
}

#[derive(Serialize)]
pub struct ActionResponse {
    sheet: CharacterSheet,
    log: Vec<LogEntry>,
}

/// `GET /api/characters` — fichas próprias e fichas de outros jogadores nas mesas do usuário.
pub async fn list(
    State(state): State<SharedState>,
    user: AuthUser,
) -> Result<Json<CharacterList>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let mut owned = Vec::new();
    for row in store::characters_owned(&mut conn, &user.id).await? {
        owned.push(summary_of(&row, state.comp)?);
    }
    let mut campaign = Vec::new();
    for row in store::characters_of_campaigns(&mut conn, &user.id).await? {
        if row.owner_user_id != user.id {
            campaign.push(summary_of(&row, state.comp)?);
        }
    }
    Ok(Json(CharacterList { owned, campaign }))
}

/// `POST /api/characters/preview` — deriva a ficha sem persistir.
pub async fn preview(
    State(state): State<SharedState>,
    _user: AuthUser,
    ApiJson(body): ApiJson<BuildBody>,
) -> Result<Json<PreviewResponse>, AppError> {
    let comp = state.comp;
    let issues = sheet::check(&body.build, comp);
    let initial = sheet::initial_state(&body.build, comp);
    let sheet = sheet::derive_sheet(&body.build, &initial, comp, "", 1, None);
    Ok(Json(PreviewResponse { sheet, issues }))
}

/// `POST /api/characters` — valida, monta o estado inicial (ou adota o trazido) e persiste.
pub async fn create(
    State(state): State<SharedState>,
    user: AuthUser,
    ApiJson(body): ApiJson<CreateBody>,
) -> Result<(StatusCode, Json<CharacterSheet>), AppError> {
    let comp = state.comp;
    let mut build = body.build;
    reject_invalid(&build, comp)?;
    sheet::resolve_pending(&mut build, comp);
    let carried = body
        .state
        .map(|s| sheet::carried_state(s, &CharacterState::new(0)));
    let hp = carried.as_ref().map_or(i64::MAX, |s| s.hp_current);
    let mut char_state = carried.unwrap_or_else(|| sheet::initial_state(&build, comp));
    let probe = sheet::derive_sheet(&build, &char_state, comp, "", 1, None);
    char_state.hp_current = hp.min(probe.hp_max);
    let id = Uuid::new_v4().to_string();
    let row = CharRow {
        id: id.clone(),
        owner_user_id: user.id,
        campaign_id: None,
        name: build.name.clone(),
        build_json: sheet::to_json(&build)?,
        state_json: sheet::to_json(&char_state)?,
        version: 1,
    };
    let mut conn = state.pool.acquire().await?;
    store::insert_character(&mut conn, &row).await?;
    let sheet = sheet::derive_sheet(&build, &char_state, comp, &id, 1, None);
    state.hub.publish(HubEvent::CharacterChanged { id });
    Ok((StatusCode::CREATED, Json(sheet)))
}

/// `GET /api/characters/{id}` — ficha completa ou resumo, conforme a permissão.
pub async fn get_one(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<CharacterView>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let row = load_row(&mut conn, &id).await?;
    let viewer = viewer_for(&mut conn, &user.id, &row).await?;
    let view = character_view(&row, &viewer, state.comp)?.ok_or(AppError::NotFound)?;
    Ok(Json(view))
}

/// `DELETE /api/characters/{id}` — somente o dono.
pub async fn delete(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let mut conn = state.pool.acquire().await?;
    let row = load_row(&mut conn, &id).await?;
    let viewer = viewer_for(&mut conn, &user.id, &row).await?;
    if !viewer.is_owner {
        return Err(not_editable(viewer.can_view()));
    }
    store::delete_character(&mut conn, &id).await?;
    state.hub.publish(HubEvent::CharacterDeleted { id });
    publish_campaigns(&state, [row.campaign_id]);
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/characters/{id}/build` — troca o build com controle de versão otimista.
pub async fn update_build(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<UpdateBody>,
) -> Result<Json<CharacterView>, AppError> {
    let comp = state.comp;
    let mut conn = state.pool.acquire().await?;
    let row = load_row(&mut conn, &id).await?;
    let viewer = viewer_for(&mut conn, &user.id, &row).await?;
    if !viewer.can_edit_build() {
        return Err(not_editable(viewer.can_view()));
    }
    if body.state.is_some() && !viewer.is_owner {
        return Err(AppError::Forbidden);
    }
    if row.version != body.version {
        return Err(AppError::Conflict("version_mismatch".into()));
    }
    let mut build = body.build;
    reject_invalid(&build, comp)?;
    let notes = sheet::resolve_pending(&mut build, comp);

    let new_version = row.version + 1;
    let campaign = row.campaign_id.as_deref();
    let mut char_state = sheet::parse_state(&row)?;
    if let Some(carried) = body.state {
        char_state = sheet::carried_state(carried, &char_state);
    }
    let probe = sheet::derive_sheet(
        &build,
        &char_state,
        comp,
        &row.id,
        to_u32(new_version),
        campaign,
    );
    char_state.hp_current = char_state.hp_current.min(probe.hp_max);
    let sheet = sheet::derive_sheet(
        &build,
        &char_state,
        comp,
        &row.id,
        to_u32(new_version),
        campaign,
    );

    let updated = store::update_character_build(
        &mut conn,
        &row.id,
        row.version,
        &build.name,
        &sheet::to_json(&build)?,
        &sheet::to_json(&char_state)?,
        new_version,
    )
    .await?;
    if updated == 0 {
        return Err(AppError::Conflict("version_mismatch".into()));
    }
    let mut message_ids = Vec::new();
    if let Some(campaign_id) = campaign {
        for entry in notes {
            let payload = ChatPayload::Log {
                entries: vec![LogEntry::Note { message: entry }],
                character_id: Some(row.id.clone()),
            };
            message_ids.push(
                post_chat(
                    &mut conn,
                    campaign_id,
                    &user.id,
                    Some(&row.id),
                    "public",
                    &payload,
                )
                .await?,
            );
        }
    }
    publish_chat(&state, campaign, message_ids);
    state.hub.publish(HubEvent::CharacterChanged { id: row.id });
    Ok(Json(CharacterView::full(sheet)))
}

/// `PUT /api/characters/{id}/campaign` — vincula ou desvincula a ficha de uma mesa.
pub async fn set_campaign(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<CampaignBody>,
) -> Result<Json<CharacterView>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let row = load_row(&mut conn, &id).await?;
    let viewer = viewer_for(&mut conn, &user.id, &row).await?;
    if !viewer.is_owner {
        return Err(not_editable(viewer.can_view()));
    }
    if let Some(campaign_id) = body.campaign_id.as_deref()
        && store::member_role(&mut conn, campaign_id, &user.id)
            .await?
            .is_none()
    {
        return Err(AppError::Forbidden);
    }
    let previous = row.campaign_id.clone();
    store::set_character_campaign(&mut conn, &row.id, body.campaign_id.as_deref()).await?;
    let row = load_row(&mut conn, &id).await?;
    let viewer = viewer_for(&mut conn, &user.id, &row).await?;
    let view = character_view(&row, &viewer, state.comp)?.ok_or(AppError::NotFound)?;
    state.hub.publish(HubEvent::CharacterChanged { id });
    if previous != row.campaign_id {
        publish_campaigns(&state, [previous, row.campaign_id]);
    }
    Ok(Json(view))
}

/// Avisa as mesas cuja lista de fichas mudou; `CharacterChanged` só atualiza fichas já listadas.
fn publish_campaigns<const N: usize>(state: &SharedState, campaigns: [Option<String>; N]) {
    for campaign_id in campaigns.into_iter().flatten() {
        state.hub.publish(HubEvent::CampaignChanged { campaign_id });
    }
}

/// `POST /api/characters/{id}/actions` — aplica uma ação de regra e grava o registro no chat.
pub async fn action(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<ActionBody>,
) -> Result<Response, AppError> {
    let comp = state.comp;
    let mut tx = db::begin_write(&state.pool).await?;
    let row = load_row(&mut tx, &id).await?;
    let viewer = viewer_for(&mut tx, &user.id, &row).await?;
    let source = match body.source_character_id.as_deref() {
        Some(source_id) => store::character(&mut tx, source_id).await?.filter(|s| {
            s.owner_user_id == user.id
                && s.campaign_id.is_some()
                && s.campaign_id == row.campaign_id
        }),
        None => None,
    };
    if !viewer.can_act(&body.action, source.is_some()) {
        return Err(AppError::Forbidden);
    }

    let is_add_effect = matches!(body.action, CharacterAction::AddEffect { .. });
    let Loaded {
        build,
        state: mut char_state,
        sheet,
    } = sheet::load(&row, comp)?;
    let log = sheet::with_rng(|rng| {
        actions::apply_action(&mut char_state, &sheet, comp, &build, body.action, rng)
    });
    if is_add_effect
        && let (Some(source), Some(effect)) = (source.as_ref(), char_state.effects.last_mut())
    {
        effect.source_character = Uuid::parse_str(&source.id).ok();
    }

    let mut message_ids = Vec::new();
    if let Some(campaign_id) = row.campaign_id.as_deref() {
        for payload in chat_payloads(log.clone(), &row.id) {
            message_ids.push(
                post_chat(
                    &mut tx,
                    campaign_id,
                    &user.id,
                    Some(&row.id),
                    "public",
                    &payload,
                )
                .await?,
            );
        }
    }
    let version = to_u32(row.version);
    let campaign = row.campaign_id.as_deref();
    store::update_character_state(&mut tx, &row.id, &sheet::to_json(&char_state)?).await?;
    let after = sheet::derive_sheet(&build, &char_state, comp, &row.id, version, campaign);
    tx.commit().await?;

    publish_chat(&state, campaign, message_ids);
    state.hub.publish(HubEvent::CharacterChanged { id: row.id });
    if viewer.can_view_full() {
        Ok(Json(ActionResponse { sheet: after, log }).into_response())
    } else {
        Ok((StatusCode::OK, Json(serde_json::json!({ "log": log }))).into_response())
    }
}

/// `POST /api/characters/{id}/rolls` — rola pela ficha, registra no chat e aplica efeitos da rolagem.
pub async fn roll(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<RollBody>,
) -> Result<Json<RollOutcome>, AppError> {
    let comp = state.comp;
    let mut tx = db::begin_write(&state.pool).await?;
    let row = load_row(&mut tx, &id).await?;
    let viewer = viewer_for(&mut tx, &user.id, &row).await?;
    if !viewer.can_view_full() {
        return Err(not_editable(viewer.can_view()));
    }
    let RollBody { request, dc } = body;
    let Loaded {
        build: _,
        state: mut char_state,
        sheet,
    } = sheet::load(&row, comp)?;
    let outcome = sheet::with_rng(|rng| actions::roll(&request, &sheet, comp, rng))
        .ok_or_else(|| AppError::BadRequest("pedido de rolagem inválido".into()))?;

    let campaign = row.campaign_id.clone();
    let mut log = Vec::new();
    let mut combat_changed = false;
    match &request.kind {
        RollKind::Save {
            purpose: DeathSavePurpose::Death,
            ..
        } => {
            log = actions::apply_death_save(&mut char_state, natural_die(&outcome));
        }
        RollKind::Save {
            purpose: DeathSavePurpose::Concentration,
            ..
        } if dc.is_some_and(|dc| outcome.result.total < dc) => {
            log = actions::end_concentration(&mut char_state);
            let caster = Uuid::parse_str(&row.id).ok();
            drop_concentration_effects(&mut char_state.effects, caster);
            if let Some(campaign_id) = campaign.as_deref() {
                clear_concentration_elsewhere(&mut tx, campaign_id, &row.id, caster).await?;
            }
        }
        RollKind::Initiative => {
            if let Some(campaign_id) = campaign.as_deref() {
                combat_changed =
                    set_combat_initiative(&mut tx, campaign_id, &row.id, outcome.result.total)
                        .await?;
            }
        }
        _ => {}
    }

    let mut message_ids = Vec::new();
    if let Some(campaign_id) = campaign.as_deref() {
        let visibility = match request.visibility {
            RollVisibility::Gm => "gm",
            RollVisibility::Public => "public",
        };
        let payload = ChatPayload::Roll {
            outcome: outcome.clone(),
            character_id: Some(row.id.clone()),
        };
        message_ids.push(
            post_chat(
                &mut tx,
                campaign_id,
                &user.id,
                Some(&row.id),
                visibility,
                &payload,
            )
            .await?,
        );
        for payload in chat_payloads(log, &row.id) {
            message_ids.push(
                post_chat(
                    &mut tx,
                    campaign_id,
                    &user.id,
                    Some(&row.id),
                    "public",
                    &payload,
                )
                .await?,
            );
        }
    }
    store::update_character_state(&mut tx, &row.id, &sheet::to_json(&char_state)?).await?;
    tx.commit().await?;

    publish_chat(&state, campaign.as_deref(), message_ids);
    state.hub.publish(HubEvent::CharacterChanged { id: row.id });
    if combat_changed && let Some(campaign_id) = campaign {
        state.hub.publish(HubEvent::CombatChanged { campaign_id });
    }
    Ok(Json(outcome))
}

/// Dado natural do d20 da rolagem (primeiro dado mantido), usado nas salvaguardas contra morte.
fn natural_die(outcome: &RollOutcome) -> u8 {
    outcome
        .result
        .terms
        .iter()
        .find_map(|term| match term {
            RollTerm::Dice { results, .. } => results.first().copied(),
            RollTerm::Const { .. } => None,
        })
        .unwrap_or(0)
}

fn drop_concentration_effects(effects: &mut Vec<ActiveEffect>, caster: Option<Uuid>) {
    effects.retain(|e| !matches!(e.concentration_of, Some((src, _)) if Some(src) == caster));
}

/// Remove os efeitos de concentração do conjurador nos demais personagens da mesa.
async fn clear_concentration_elsewhere(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    caster_id: &str,
    caster: Option<Uuid>,
) -> Result<(), AppError> {
    for other in store::characters_in_campaign(conn, campaign_id).await? {
        if other.id == caster_id {
            continue;
        }
        let mut other_state = sheet::parse_state(&other)?;
        let before = other_state.effects.len();
        drop_concentration_effects(&mut other_state.effects, caster);
        if other_state.effects.len() != before {
            store::update_character_state(conn, &other.id, &sheet::to_json(&other_state)?).await?;
        }
    }
    Ok(())
}

/// Grava a iniciativa do personagem no combate ativo. Devolve `true` se houve alteração.
async fn set_combat_initiative(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    character_id: &str,
    total: i64,
) -> Result<bool, AppError> {
    let mut data = combat::load_data(conn, campaign_id).await?;
    if !data.active {
        return Ok(false);
    }
    let Some(combatant) = data
        .combatants
        .iter_mut()
        .find(|c| matches!(&c.kind, combat::CombatantKind::Character { id } if id == character_id))
    else {
        return Ok(false);
    };
    combatant.initiative = Some(total as i32);
    data.sort();
    combat::save_data(conn, campaign_id, &data).await?;
    Ok(true)
}

/// Verifica o build (erros bloqueiam) e devolve 422 com os `issues`.
pub fn reject_invalid(
    build: &CharacterBuild,
    comp: &rpg_rules::content::Compendium,
) -> Result<(), AppError> {
    let issues = sheet::check(build, comp);
    if sheet::has_errors(&issues) {
        return Err(AppError::Validation {
            message: "ficha inválida".into(),
            issues,
        });
    }
    Ok(())
}

fn summary_of(
    row: &CharRow,
    comp: &rpg_rules::content::Compendium,
) -> Result<CharacterSummary, AppError> {
    Ok(sheet::summarize(&sheet::load(row, comp)?.sheet))
}

/// Erro de edição/ação: 403 se o usuário enxerga a ficha, 404 caso contrário.
pub fn not_editable(can_view: bool) -> AppError {
    if can_view {
        AppError::Forbidden
    } else {
        AppError::NotFound
    }
}

fn to_u32(value: i64) -> u32 {
    u32::try_from(value).unwrap_or(0)
}

/// Publica os ids de mensagens recém-gravadas no chat da campanha.
pub fn publish_chat(state: &SharedState, campaign_id: Option<&str>, message_ids: Vec<i64>) {
    let Some(campaign_id) = campaign_id else {
        return;
    };
    for message_id in message_ids {
        state.hub.publish(HubEvent::Chat {
            campaign_id: campaign_id.to_owned(),
            message_id,
        });
    }
}
