//! Rotas de combate: visão por papel e ações do rastreador de iniciativa.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use rpg_rules::actions::{self, CharacterAction};
use sqlx::{Sqlite, SqliteConnection, Transaction};
use uuid::Uuid;

use super::characters::publish_chat;
use super::{chat_payloads, load_row, member_role_or_404, post_chat};
use crate::SharedState;
use crate::auth::AuthUser;
use crate::combat::{
    self, Combat, CombatAction, CombatData, CombatantKind, NpcStats, StoredCombatant,
};
use crate::db;
use crate::error::{ApiJson, AppError};
use crate::hub::HubEvent;
use crate::sheet::{self, Loaded};
use crate::store::{self, CharRow};

const NAME_MAX: usize = 60;

/// `GET /campaigns/{id}/combat`: visão do combate para o papel do usuário; `null` sem combate ativo.
pub async fn get(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Option<Combat>>, AppError> {
    let mut conn = state.pool.acquire().await?;
    let role = member_role_or_404(&mut conn, &id, &user.id).await?;
    let data = combat::load_data(&mut conn, &id).await?;
    if !data.active {
        return Ok(Json(None));
    }
    let rows = store::characters_in_campaign(&mut conn, &id).await?;
    let snaps = combat::snapshots(&rows, state.comp)?;
    Ok(Json(Some(data.view(&snaps, role == "gm"))))
}

/// `POST /campaigns/{id}/combat/actions`: aplica uma ação do rastreador (GM; jogador só a própria iniciativa).
pub async fn action(
    State(state): State<SharedState>,
    user: AuthUser,
    Path(id): Path<String>,
    ApiJson(action): ApiJson<CombatAction>,
) -> Result<StatusCode, AppError> {
    let comp = state.comp;
    let mut tx = db::begin_write(&state.pool).await?;
    let role = member_role_or_404(&mut tx, &id, &user.id).await?;
    let is_gm = role == "gm";
    if !is_gm {
        // Jogador: só pode mexer na própria iniciativa (ficha vinculada a ele), seja digitando
        // o valor (`SetInitiative`) ou rolando (`RollInitiative` com um único uid, o seu).
        let uid = match &action {
            CombatAction::SetInitiative { uid, .. } => *uid,
            CombatAction::RollInitiative {
                uids: Some(uids),
                all_npcs: false,
            } if uids.len() == 1 => uids[0],
            _ => return Err(AppError::Forbidden),
        };
        let mut data = combat::load_data(&mut tx, &id).await?;
        let character_id = data
            .combatants
            .iter()
            .find(|c| c.uid == uid)
            .and_then(|c| match &c.kind {
                CombatantKind::Character { id } => Some(id.clone()),
                _ => None,
            })
            .ok_or(AppError::Forbidden)?;
        let owned = store::character(&mut tx, &character_id)
            .await?
            .is_some_and(|c| c.owner_user_id == user.id);
        if !owned {
            return Err(AppError::Forbidden);
        }
        let value = match &action {
            CombatAction::SetInitiative { value, .. } => *value,
            CombatAction::RollInitiative { .. } => {
                let c = data
                    .combatants
                    .iter()
                    .find(|c| c.uid == uid)
                    .ok_or(AppError::NotFound)?;
                sheet::roll_die(20) as i32 + c.init_bonus
            }
            _ => unreachable!(),
        };
        data.sort();
        return finish_set_initiative(tx, &state, &id, data, uid, value).await;
    }

    let mut data = combat::load_data(&mut tx, &id).await?;
    let mut message_ids = Vec::new();
    let mut touched = Vec::new();
    match action {
        CombatAction::Start => {
            if data.active {
                return Err(AppError::BadRequest(
                    "o combate já está em andamento".into(),
                ));
            }
            data.start();
        }
        CombatAction::End => data = CombatData::default(),
        CombatAction::AddCharacter { character_id } => {
            let row = store::character(&mut tx, &character_id)
                .await?
                .filter(|r| r.campaign_id.as_deref() == Some(id.as_str()))
                .ok_or(AppError::NotFound)?;
            let already = data
                .combatants
                .iter()
                .any(|c| matches!(&c.kind, CombatantKind::Character { id: cid } if *cid == row.id));
            if already {
                return Err(AppError::BadRequest("personagem já está no combate".into()));
            }
            let Loaded { sheet, .. } = sheet::load(&row, comp)?;
            data.combatants.push(StoredCombatant {
                uid: Uuid::new_v4(),
                kind: CombatantKind::Character { id: row.id.clone() },
                name: row.name.clone(),
                initiative: None,
                init_bonus: i32::try_from(sheet.initiative).unwrap_or(0),
                npc: None,
            });
        }
        CombatAction::AddCreature { creature_id, count } => {
            if !(1..=20).contains(&count) {
                return Err(AppError::BadRequest(
                    "quantidade deve estar entre 1 e 20".into(),
                ));
            }
            let creature = comp
                .creatures
                .get(creature_id.as_str())
                .ok_or_else(|| AppError::BadRequest("criatura desconhecida".into()))?;
            let hp = creature.hp_avg;
            let ac = creature.ac;
            let init_bonus = dex_modifier(creature.abilities[1]);
            let existing = data
                .combatants
                .iter()
                .filter(|c| matches!(&c.kind, CombatantKind::Creature { creature_id: cid } if *cid == creature_id))
                .count();
            for n in 0..count as usize {
                data.combatants.push(StoredCombatant {
                    uid: Uuid::new_v4(),
                    kind: CombatantKind::Creature {
                        creature_id: creature_id.clone(),
                    },
                    name: format!("{} {}", creature.name, existing + n + 1),
                    initiative: None,
                    init_bonus,
                    npc: Some(NpcStats {
                        hp,
                        hp_max: hp,
                        ac,
                        conditions: Vec::new(),
                    }),
                });
            }
        }
        CombatAction::AddQuickNpc {
            name,
            ac,
            hp,
            init_bonus,
        } => {
            let name = name.trim();
            if name.is_empty() || name.chars().count() > NAME_MAX {
                return Err(AppError::BadRequest(format!(
                    "nome deve ter entre 1 e {NAME_MAX} caracteres"
                )));
            }
            if hp < 1 {
                return Err(AppError::BadRequest("PV deve ser maior que zero".into()));
            }
            data.combatants.push(StoredCombatant {
                uid: Uuid::new_v4(),
                kind: CombatantKind::Quick,
                name: name.to_owned(),
                initiative: None,
                init_bonus,
                npc: Some(NpcStats {
                    hp,
                    hp_max: hp,
                    ac,
                    conditions: Vec::new(),
                }),
            });
        }
        CombatAction::Remove { uid } => {
            let pos = data.position(uid).ok_or(AppError::NotFound)?;
            data.combatants.remove(pos);
            if pos < data.turn_index {
                data.turn_index -= 1;
            }
            if data.turn_index >= data.combatants.len() {
                data.turn_index = 0;
            }
        }
        CombatAction::RollInitiative { uids, all_npcs } => {
            let targets: Vec<Uuid> = if all_npcs {
                data.combatants
                    .iter()
                    .filter(|c| c.npc.is_some())
                    .map(|c| c.uid)
                    .collect()
            } else {
                uids.ok_or_else(|| AppError::BadRequest("informe uids ou all_npcs".into()))?
            };
            for uid in targets {
                let c = data
                    .combatants
                    .iter_mut()
                    .find(|c| c.uid == uid)
                    .ok_or(AppError::NotFound)?;
                let roll = sheet::roll_die(20) as i32;
                c.initiative = Some(roll + c.init_bonus);
            }
        }
        CombatAction::SetInitiative { uid, value } => {
            return finish_set_initiative(tx, &state, &id, data, uid, value).await;
        }
        CombatAction::Next => {
            if !data.active || data.combatants.is_empty() {
                return Err(AppError::BadRequest("combate não iniciado".into()));
            }
            if let Some(uid) = data.next()
                && let Some(CombatantKind::Character { id: character_id }) = data
                    .combatants
                    .iter()
                    .find(|c| c.uid == uid)
                    .map(|c| c.kind.clone())
            {
                let row = load_row(&mut tx, &character_id).await?;
                message_ids.extend(start_turn(&mut tx, &row, &user.id, comp).await?);
                touched.push(character_id);
            }
        }
        CombatAction::Prev => {
            if !data.active || data.combatants.is_empty() {
                return Err(AppError::BadRequest("combate não iniciado".into()));
            }
            data.prev();
        }
        CombatAction::NpcDamage { uid, amount } => {
            if amount < 0 {
                return Err(AppError::BadRequest("dano não pode ser negativo".into()));
            }
            let npc = npc_mut(&mut data, uid)?;
            npc.hp = (npc.hp - amount).max(0);
        }
        CombatAction::NpcHeal { uid, amount } => {
            if amount < 0 {
                return Err(AppError::BadRequest("cura não pode ser negativa".into()));
            }
            let npc = npc_mut(&mut data, uid)?;
            npc.hp = (npc.hp + amount).min(npc.hp_max);
        }
        CombatAction::NpcCondition {
            uid,
            condition_id,
            add,
        } => {
            if add && !comp.conditions.contains_key(condition_id.as_str()) {
                return Err(AppError::BadRequest("condição desconhecida".into()));
            }
            let npc = npc_mut(&mut data, uid)?;
            if add {
                if !npc.conditions.contains(&condition_id) {
                    npc.conditions.push(condition_id);
                }
            } else {
                npc.conditions.retain(|c| *c != condition_id);
            }
        }
    }
    data.sort();
    combat::save_data(&mut tx, &id, &data).await?;
    tx.commit().await?;

    publish_chat(&state, Some(&id), message_ids);
    for character_id in touched {
        state
            .hub
            .publish(HubEvent::CharacterChanged { id: character_id });
    }
    state
        .hub
        .publish(HubEvent::CombatChanged { campaign_id: id });
    Ok(StatusCode::NO_CONTENT)
}

/// Grava a iniciativa de um combatente (PJ ou NPC) e reordena; usado por GM e jogador, tanto para
/// digitar um valor (`SetInitiative`) quanto para rolar (`RollInitiative` da própria ficha).
async fn finish_set_initiative(
    mut tx: Transaction<'_, Sqlite>,
    state: &SharedState,
    campaign_id: &str,
    mut data: CombatData,
    uid: Uuid,
    value: i32,
) -> Result<StatusCode, AppError> {
    if !data.active {
        return Err(AppError::BadRequest("combate não iniciado".into()));
    }
    let c = data
        .combatants
        .iter_mut()
        .find(|c| c.uid == uid)
        .ok_or(AppError::NotFound)?;
    c.initiative = Some(value);
    data.sort();
    combat::save_data(&mut tx, campaign_id, &data).await?;
    tx.commit().await?;
    state.hub.publish(HubEvent::CombatChanged {
        campaign_id: campaign_id.to_owned(),
    });
    Ok(StatusCode::NO_CONTENT)
}

/// Início de turno de um personagem: zera a economia de ação e expira as durações por rodada.
/// Devolve os ids das mensagens de chat geradas.
async fn start_turn(
    tx: &mut SqliteConnection,
    row: &CharRow,
    actor: &str,
    comp: &rpg_rules::content::Compendium,
) -> Result<Vec<i64>, AppError> {
    let Loaded {
        build,
        state: mut char_state,
        sheet,
    } = sheet::load(row, comp)?;
    let mut log = sheet::with_rng(|rng| {
        actions::apply_action(
            &mut char_state,
            &sheet,
            comp,
            &build,
            CharacterAction::ResetTurn,
            rng,
        )
    });
    log.extend(actions::tick_turn_durations(&mut char_state));
    store::update_character_state(tx, &row.id, &sheet::to_json(&char_state)?).await?;
    let Some(campaign_id) = row.campaign_id.as_deref() else {
        return Ok(Vec::new());
    };
    let mut ids = Vec::new();
    for payload in chat_payloads(log, &row.id) {
        ids.push(post_chat(tx, campaign_id, actor, Some(&row.id), "public", &payload).await?);
    }
    Ok(ids)
}

/// Modificador de Destreza a partir do valor bruto do atributo.
fn dex_modifier(score: u8) -> i32 {
    (i32::from(score) - 10).div_euclid(2)
}

/// Localiza um NPC (criatura ou rápido) para edição de PV e condições.
fn npc_mut(data: &mut CombatData, uid: Uuid) -> Result<&mut NpcStats, AppError> {
    let combatant = data
        .combatants
        .iter_mut()
        .find(|c| c.uid == uid)
        .ok_or(AppError::NotFound)?;
    combatant
        .npc
        .as_mut()
        .ok_or_else(|| AppError::BadRequest("ação válida só para NPCs".into()))
}
