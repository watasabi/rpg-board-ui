//! Ações e rolagens: funções puras sobre `(&mut CharacterState, &CharacterSheet, rng)`
//! que devolvem `Vec<LogEntry>`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::character::{ActiveEffect, AppliedCondition, CharacterState, HpChoice, InventoryItem};
use crate::content::{Compendium, EffectDef};
use crate::derive::CharacterSheet;
use crate::expr::{D20Mode, ExprCtx, Formula, RefValue, RngCore, RollResult};
use crate::ids::{DamageType, Id, RecoverAmount};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CharacterAction {
    Damage {
        amount: i64,
        dtype: Option<DamageType>,
        critical: bool,
    },
    Heal {
        amount: i64,
    },
    SetTempHp {
        amount: i64,
    },
    SetHp {
        value: i64,
    },
    ApplyCondition {
        condition_id: Id,
        rounds: Option<u32>,
    },
    RemoveCondition {
        condition_id: Id,
    },
    SetExhaustion {
        level: u8,
    },
    AddEffect {
        effect: EffectDef,
        rounds: Option<u32>,
        concentration_of: Option<(Uuid, Id)>,
    },
    ToggleEffect {
        uid: Uuid,
        active: bool,
    },
    RemoveEffect {
        uid: Uuid,
    },
    UseResource {
        id: Id,
        amount: u32,
    },
    RestoreResource {
        id: Id,
        amount: u32,
    },
    ShortRest {
        hit_dice: Vec<u8>,
    },
    LongRest,
    SetInspiration {
        value: bool,
    },
    ResetTurn,
    EndConcentration,
    AddItem {
        item: crate::character::ItemRef,
        qty: u32,
    },
    RemoveItem {
        uid: Uuid,
        qty: u32,
    },
    SetCurrency {
        currency: crate::character::Currency,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LogEntry {
    Damage {
        amount: i64,
        dtype: Option<DamageType>,
        applied: i64,
    },
    Heal {
        amount: i64,
    },
    ConditionApplied {
        condition_id: Id,
    },
    ConditionRemoved {
        condition_id: Id,
    },
    ConcentrationCheck {
        dc: i64,
    },
    ConcentrationEnded,
    Died,
    Stabilized,
    EffectExpired {
        uid: Uuid,
        label: String,
    },
    Note {
        message: String,
    },
}

/// Aplica dano com a ordem fixa: imunidade → resistência (metade, p/ baixo) →
/// vulnerabilidade (×2); desconta PV temporário antes do PV; gera falha de
/// salvaguarda contra morte se já em 0; morte se o excedente ao chegar a 0 ≥ PV máx;
/// checagem de concentração se dano > 0.
pub fn apply_damage(
    state: &mut CharacterState,
    sheet: &CharacterSheet,
    amount: i64,
    dtype: Option<DamageType>,
    critical: bool,
) -> Vec<LogEntry> {
    let mut log = Vec::new();
    let mut dmg = amount.max(0);

    if let Some(dt) = dtype {
        let key = dt.code();
        if sheet.flags.immune.contains(key) {
            dmg = 0;
        } else if sheet.flags.resist.contains(key) {
            dmg = dmg.div_euclid(2);
        } else if sheet.flags.vuln.contains(key) {
            dmg *= 2;
        }
    }

    let was_at_zero = state.hp_current <= 0 && !state.dead;
    let mut applied = dmg;
    if applied > 0 && state.hp_temp > 0 {
        let from_temp = applied.min(state.hp_temp);
        state.hp_temp -= from_temp;
        applied -= from_temp;
    }
    state.hp_current -= applied;

    if was_at_zero && dmg > 0 {
        let fails = if critical { 2 } else { 1 };
        state.death_saves.failures = (state.death_saves.failures + fails).min(3);
        if state.death_saves.failures >= 3 {
            state.dead = true;
            log.push(LogEntry::Died);
        }
    }

    if state.hp_current <= 0 {
        let overflow = -state.hp_current;
        state.hp_current = 0;
        if overflow >= sheet.hp_max && sheet.hp_max > 0 {
            state.dead = true;
            log.push(LogEntry::Died);
        }
    }

    log.insert(
        0,
        LogEntry::Damage {
            amount,
            dtype,
            applied: dmg,
        },
    );

    if dmg > 0 && state.concentration.is_some() {
        let dc = (dmg / 2).clamp(10, 30);
        log.push(LogEntry::ConcentrationCheck { dc });
    }
    log
}

pub fn apply_heal(
    state: &mut CharacterState,
    sheet: &CharacterSheet,
    amount: i64,
) -> Vec<LogEntry> {
    let was_down = state.hp_current <= 0;
    state.hp_current = (state.hp_current + amount.max(0)).min(sheet.hp_max);
    if was_down && amount > 0 {
        state.death_saves = Default::default();
        state.stable = false;
        state.dead = false;
    }
    vec![LogEntry::Heal { amount }]
}

pub fn end_concentration(state: &mut CharacterState) -> Vec<LogEntry> {
    state.concentration = None;
    let before = state.effects.len();
    state.effects.retain(|e| e.concentration_of.is_none());
    let removed = before - state.effects.len();
    let mut log = vec![LogEntry::ConcentrationEnded];
    if removed > 0 {
        log.push(LogEntry::Note {
            message: format!("{removed} efeito(s) de concentração removido(s)"),
        });
    }
    log
}

/// `ShortRest`: rola cada Dado de Vida + mod Con (mín. 1), recupera recursos
/// com `recovery.short`, restaura espaços de Pacto.
pub fn short_rest(
    state: &mut CharacterState,
    comp: &Compendium,
    build: &crate::character::CharacterBuild,
    con_mod: i64,
    hit_dice: &[u8],
    rng: &mut dyn RngCore,
) -> Vec<LogEntry> {
    let mut log = Vec::new();
    for &die in hit_dice {
        let roll = rng.gen_die(die as u32) as i64;
        let healed = (roll + con_mod).max(1);
        state.hp_current += healed;
        *state.hit_dice_spent.entry(die).or_insert(0) += 1;
        log.push(LogEntry::Heal { amount: healed });
    }
    for (grant, _) in all_resource_grants(build, comp) {
        if let crate::content::Grant::Resource { def } = grant {
            apply_recovery(state, &def.id, def.recovery.short.as_ref());
        }
    }
    state.pact_slots_spent = 0;
    log
}

/// `LongRest`: PV ao máximo, temporário 0, todos os Dados de Vida recuperados,
/// espaços zerados, recursos `long`, Exaustão −1, `hp_max_reduction=0`,
/// salvaguardas contra morte zeradas.
pub fn long_rest(
    state: &mut CharacterState,
    sheet: &CharacterSheet,
    comp: &Compendium,
    build: &crate::character::CharacterBuild,
) -> Vec<LogEntry> {
    state.hp_current = sheet.hp_max;
    state.hp_temp = 0;
    state.hit_dice_spent.clear();
    state.slots_spent = [0; 9];
    state.pact_slots_spent = 0;
    state.exhaustion = state.exhaustion.saturating_sub(1);
    state.hp_max_reduction = 0;
    state.death_saves = Default::default();
    for (grant, _) in all_resource_grants(build, comp) {
        if let crate::content::Grant::Resource { def } = grant {
            apply_recovery(state, &def.id, def.recovery.long.as_ref());
        }
    }
    vec![LogEntry::Note {
        message: "Descanso Longo".to_string(),
    }]
}

fn apply_recovery(state: &mut CharacterState, resource_id: &Id, recovery: Option<&RecoverAmount>) {
    match recovery {
        Some(RecoverAmount::All) => {
            state.resources_used.insert(resource_id.clone(), 0);
        }
        Some(RecoverAmount::Amount(formula)) => {
            if let Ok(amount) = formula.eval_int(&EmptyCtx) {
                let used = state.resources_used.entry(resource_id.clone()).or_insert(0);
                *used = used.saturating_sub(amount.max(0) as u32);
            }
        }
        None => {}
    }
}

struct EmptyCtx;
impl ExprCtx for EmptyCtx {
    fn get(&self, path: &str) -> Result<RefValue, crate::expr::ExprError> {
        Err(crate::expr::ExprError::UnknownRef(path.to_string()))
    }
}

fn all_resource_grants(
    build: &crate::character::CharacterBuild,
    comp: &Compendium,
) -> Vec<(crate::content::Grant, String)> {
    let mut out = Vec::new();
    for entry in &build.classes {
        if let Some(class) = comp.classes.get(&entry.class_id) {
            for feature in &class.features {
                if feature.level <= entry.level {
                    for g in &feature.grants {
                        if matches!(g, crate::content::Grant::Resource { .. }) {
                            out.push((g.clone(), feature.name.clone()));
                        }
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- Rolagens

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DeathSavePurpose {
    None,
    Concentration,
    Death,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollOutcome {
    pub label: String,
    pub result: RollResult,
    pub mode: D20Mode,
    pub breakdown: Vec<(String, i64)>,
    pub nat20: bool,
    pub nat1: bool,
}

/// Rola um d20 + bônus, aplicando o modo informado.
pub fn roll_d20_check(
    label: &str,
    bonus: i64,
    mode: D20Mode,
    extra_dice: &[(Formula, String)],
    ctx: &dyn ExprCtx,
    rng: &mut dyn RngCore,
) -> RollOutcome {
    let (die, dropped) = mode.roll_d20(rng);
    let mut terms = vec![crate::expr::RollTerm::Dice {
        count: if dropped.is_some() { 2 } else { 1 },
        sides: 20,
        results: match dropped {
            Some(d) => vec![die, d],
            None => vec![die],
        },
        dropped: dropped.map(|d| vec![d]).unwrap_or_default(),
    }];
    let mut total = die as i64 + bonus;
    let mut breakdown = vec![
        ("d20".to_string(), die as i64),
        ("bônus".to_string(), bonus),
    ];
    for (formula, source) in extra_dice {
        if let Ok(r) = formula.eval_roll(ctx, rng, false) {
            total += r.total;
            terms.extend(r.terms);
            breakdown.push((source.clone(), r.total));
        }
    }
    RollOutcome {
        label: label.to_string(),
        result: RollResult {
            formula: "d20".to_string(),
            total,
            terms,
        },
        mode,
        breakdown,
        nat20: die == 20,
        nat1: die == 1,
    }
}

/// Aplica o resultado de uma salvaguarda contra morte conforme a regra.
pub fn apply_death_save(state: &mut CharacterState, die: u8) -> Vec<LogEntry> {
    let mut log = Vec::new();
    if die == 20 {
        state.hp_current = 1;
        state.death_saves = Default::default();
        state.stable = false;
        log.push(LogEntry::Note {
            message: "20 natural: recupera 1 PV".to_string(),
        });
        return log;
    }
    if die == 1 {
        state.death_saves.failures = (state.death_saves.failures + 2).min(3);
    } else if die >= 10 {
        state.death_saves.successes = (state.death_saves.successes + 1).min(3);
    } else {
        state.death_saves.failures = (state.death_saves.failures + 1).min(3);
    }
    if state.death_saves.successes >= 3 {
        state.stable = true;
        log.push(LogEntry::Stabilized);
    }
    if state.death_saves.failures >= 3 {
        state.dead = true;
        log.push(LogEntry::Died);
    }
    log
}

/// Decrementa `rounds` das condições e efeitos de um personagem ao início do turno dele.
pub fn tick_turn_durations(state: &mut CharacterState) -> Vec<LogEntry> {
    let mut log = Vec::new();
    state
        .conditions
        .retain_mut(|c: &mut AppliedCondition| match &mut c.rounds {
            Some(r) if *r > 0 => {
                *r -= 1;
                if *r == 0 {
                    log.push(LogEntry::ConditionRemoved {
                        condition_id: c.condition_id.clone(),
                    });
                    false
                } else {
                    true
                }
            }
            _ => true,
        });
    state
        .effects
        .retain_mut(|e: &mut ActiveEffect| match &mut e.rounds {
            Some(r) if *r > 0 => {
                *r -= 1;
                if *r == 0 {
                    log.push(LogEntry::EffectExpired {
                        uid: e.uid,
                        label: e.source_label.clone(),
                    });
                    false
                } else {
                    true
                }
            }
            _ => true,
        });
    log
}

/// Adiciona um item ao inventário.
pub fn add_item(state: &mut CharacterState, item: crate::character::ItemRef, qty: u32) -> Uuid {
    let uid = Uuid::new_v4();
    state.inventory.push(InventoryItem {
        uid,
        item,
        qty,
        equipped: false,
        attuned: false,
        charges: None,
        notes: String::new(),
    });
    uid
}

#[allow(dead_code)]
fn unused_hp_choice_marker(_: HpChoice) {}
