//! Ações e rolagens: funções puras sobre `(&mut CharacterState, &CharacterSheet, rng)`
//! que devolvem `Vec<LogEntry>`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::character::{
    ActiveEffect, AppliedCondition, CharacterBuild, CharacterState, Concentration, InventoryItem,
    JournalEntry,
};
use crate::content::{Compendium, EffectDef, Grant};
use crate::derive::{CharacterSheet, ability_from_code, collect_grants};
use crate::expr::{D20Mode, ExprCtx, ExprError, Formula, RefValue, RngCore, RollResult};
use crate::ids::{Ability, DamageType, Id, RecoverAmount, Skill};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CharacterAction {
    Damage {
        amount: i64,
        dtype: Option<DamageType>,
        critical: bool,
        /// Rótulo livre da fonte do dano (ex.: "Espada Longa", "Bola de Fogo"), para o
        /// histórico de combate mostrar com qual habilidade/arma foi.
        #[serde(default)]
        source: Option<String>,
    },
    Heal {
        amount: i64,
        #[serde(default)]
        source: Option<String>,
    },
    /// Salvaguarda contra morte registrada manualmente (sem rolar pelo app): sucesso ou falha
    /// simples, sem os efeitos especiais de 1/20 natural de uma rolagem de verdade.
    DeathSaveManual {
        success: bool,
    },
    AddJournalEntry {
        title: String,
        text: String,
        created_at: String,
    },
    RemoveJournalEntry {
        uid: Uuid,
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
    UpdateItem {
        uid: Uuid,
        #[serde(default)]
        equipped: Option<bool>,
        #[serde(default)]
        attuned: Option<bool>,
        #[serde(default)]
        charges: Option<u32>,
        #[serde(default)]
        notes: Option<String>,
        #[serde(default)]
        qty: Option<u32>,
    },
    SetCurrency {
        currency: crate::character::Currency,
    },
    ConvertCurrency {
        from: CurrencyUnit,
        to: CurrencyUnit,
        amount: i64,
    },
    CastSpell {
        spell_id: Id,
        #[serde(default)]
        slot: Option<u8>,
        #[serde(default)]
        pact: bool,
    },
    SpendSlot {
        level: u8,
        #[serde(default)]
        pact: bool,
    },
    RecoverSlot {
        level: u8,
        #[serde(default)]
        pact: bool,
    },
    ToggleFeature {
        effect_id: Id,
        active: bool,
    },
    UseActionEconomy {
        kind: ActionEconomyKind,
        value: bool,
    },
    MoveDm {
        dm: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyUnit {
    Pc,
    Pp,
    Pe,
    Po,
    Pl,
}

impl CurrencyUnit {
    /// Valor de 1 unidade em PC (PP=10, PE=50, PO=100, PL=1000).
    fn rate(self) -> i64 {
        match self {
            CurrencyUnit::Pc => 1,
            CurrencyUnit::Pp => 10,
            CurrencyUnit::Pe => 50,
            CurrencyUnit::Po => 100,
            CurrencyUnit::Pl => 1000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ActionEconomyKind {
    Action,
    Bonus,
    Reaction,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LogEntry {
    Damage {
        amount: i64,
        dtype: Option<DamageType>,
        applied: i64,
        source: Option<String>,
        hp_after: i64,
        hp_max: i64,
        dead: bool,
    },
    Heal {
        amount: i64,
        source: Option<String>,
        hp_after: i64,
        hp_max: i64,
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
    source: Option<String>,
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
            source,
            hp_after: state.hp_current,
            hp_max: sheet.hp_max,
            dead: state.dead,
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
    source: Option<String>,
) -> Vec<LogEntry> {
    let was_down = state.hp_current <= 0;
    state.hp_current = (state.hp_current + amount.max(0)).min(sheet.hp_max);
    if was_down && amount > 0 {
        state.death_saves = Default::default();
        state.stable = false;
        state.dead = false;
    }
    vec![LogEntry::Heal {
        amount,
        source,
        hp_after: state.hp_current,
        hp_max: sheet.hp_max,
    }]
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
    sheet: &CharacterSheet,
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
        log.push(LogEntry::Heal {
            amount: healed,
            source: Some("Dado de Vida".to_string()),
            hp_after: state.hp_current,
            hp_max: sheet.hp_max,
        });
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

fn currency_field(currency: &mut crate::character::Currency, unit: CurrencyUnit) -> &mut i64 {
    match unit {
        CurrencyUnit::Pc => &mut currency.pc,
        CurrencyUnit::Pp => &mut currency.pp,
        CurrencyUnit::Pe => &mut currency.pe,
        CurrencyUnit::Po => &mut currency.po,
        CurrencyUnit::Pl => &mut currency.pl,
    }
}

/// Despacha uma `CharacterAction` para a função pura correspondente. Única
/// porta de entrada usada pelo servidor — nenhuma regra de jogo é duplicada
/// fora de `rpg_rules`.
pub fn apply_action(
    state: &mut CharacterState,
    sheet: &CharacterSheet,
    comp: &Compendium,
    build: &CharacterBuild,
    action: CharacterAction,
    rng: &mut dyn RngCore,
) -> Vec<LogEntry> {
    match action {
        CharacterAction::Damage {
            amount,
            dtype,
            critical,
            source,
        } => apply_damage(state, sheet, amount, dtype, critical, source),
        CharacterAction::Heal { amount, source } => apply_heal(state, sheet, amount, source),
        CharacterAction::DeathSaveManual { success } => {
            apply_death_save(state, if success { 10 } else { 9 })
        }
        CharacterAction::AddJournalEntry {
            title,
            text,
            created_at,
        } => {
            state.journal.push(JournalEntry {
                uid: Uuid::new_v4(),
                title,
                text,
                created_at,
            });
            vec![LogEntry::Note {
                message: "Entrada de diário adicionada".to_string(),
            }]
        }
        CharacterAction::RemoveJournalEntry { uid } => {
            state.journal.retain(|e| e.uid != uid);
            vec![LogEntry::Note {
                message: "Entrada de diário removida".to_string(),
            }]
        }
        CharacterAction::SetTempHp { amount } => {
            state.hp_temp = state.hp_temp.max(amount.max(0));
            vec![LogEntry::Note {
                message: format!("PV temporário definido: {}", state.hp_temp),
            }]
        }
        CharacterAction::SetHp { value } => {
            state.hp_current = value.clamp(0, sheet.hp_max.max(0));
            vec![LogEntry::Note {
                message: format!("PV definido: {}", state.hp_current),
            }]
        }
        CharacterAction::ApplyCondition {
            condition_id,
            rounds,
        } => {
            state.conditions.push(AppliedCondition {
                condition_id: condition_id.clone(),
                source: "ação".to_string(),
                rounds,
            });
            vec![LogEntry::ConditionApplied { condition_id }]
        }
        CharacterAction::RemoveCondition { condition_id } => {
            state.conditions.retain(|c| c.condition_id != condition_id);
            vec![LogEntry::ConditionRemoved { condition_id }]
        }
        CharacterAction::SetExhaustion { level } => {
            state.exhaustion = level.min(6);
            vec![LogEntry::Note {
                message: format!("Exaustão definida: {}", state.exhaustion),
            }]
        }
        CharacterAction::AddEffect {
            effect,
            rounds,
            concentration_of,
        } => {
            state.effects.push(ActiveEffect {
                uid: Uuid::new_v4(),
                effect,
                source_label: "efeito adicionado".to_string(),
                source_character: None,
                concentration_of,
                rounds,
                active: true,
            });
            vec![LogEntry::Note {
                message: "Efeito adicionado".to_string(),
            }]
        }
        CharacterAction::ToggleEffect { uid, active } => {
            if let Some(e) = state.effects.iter_mut().find(|e| e.uid == uid) {
                e.active = active;
            }
            vec![LogEntry::Note {
                message: "Efeito alternado".to_string(),
            }]
        }
        CharacterAction::RemoveEffect { uid } => {
            state.effects.retain(|e| e.uid != uid);
            vec![LogEntry::Note {
                message: "Efeito removido".to_string(),
            }]
        }
        CharacterAction::UseResource { id, amount } => {
            *state.resources_used.entry(id).or_insert(0) += amount;
            vec![LogEntry::Note {
                message: "Recurso usado".to_string(),
            }]
        }
        CharacterAction::RestoreResource { id, amount } => {
            let used = state.resources_used.entry(id).or_insert(0);
            *used = used.saturating_sub(amount);
            vec![LogEntry::Note {
                message: "Recurso restaurado".to_string(),
            }]
        }
        CharacterAction::ShortRest { hit_dice } => {
            let con_mod = sheet
                .abilities
                .get(&Ability::Con)
                .map(|a| a.modifier)
                .unwrap_or(0);
            short_rest(state, sheet, comp, build, con_mod, &hit_dice, rng)
        }
        CharacterAction::LongRest => long_rest(state, sheet, comp, build),
        CharacterAction::SetInspiration { value } => {
            state.inspiration = value;
            vec![LogEntry::Note {
                message: "Inspiração Heroica atualizada".to_string(),
            }]
        }
        CharacterAction::ResetTurn => {
            state.turn = Default::default();
            vec![LogEntry::Note {
                message: "Turno reiniciado".to_string(),
            }]
        }
        CharacterAction::EndConcentration => end_concentration(state),
        CharacterAction::AddItem { item, qty } => {
            add_item(state, item, qty);
            vec![LogEntry::Note {
                message: "Item adicionado".to_string(),
            }]
        }
        CharacterAction::RemoveItem { uid, qty } => {
            if let Some(inv) = state.inventory.iter_mut().find(|i| i.uid == uid) {
                if inv.qty <= qty {
                    state.inventory.retain(|i| i.uid != uid);
                } else {
                    inv.qty -= qty;
                }
            }
            vec![LogEntry::Note {
                message: "Item removido".to_string(),
            }]
        }
        CharacterAction::UpdateItem {
            uid,
            equipped,
            attuned,
            charges,
            notes,
            qty,
        } => {
            if let Some(inv) = state.inventory.iter_mut().find(|i| i.uid == uid) {
                if let Some(v) = equipped {
                    inv.equipped = v;
                }
                if let Some(v) = attuned {
                    inv.attuned = v;
                }
                if charges.is_some() {
                    inv.charges = charges;
                }
                if let Some(v) = notes {
                    inv.notes = v;
                }
                if let Some(v) = qty {
                    inv.qty = v;
                }
            }
            vec![LogEntry::Note {
                message: "Item atualizado".to_string(),
            }]
        }
        CharacterAction::SetCurrency { currency } => {
            state.currency = currency;
            vec![LogEntry::Note {
                message: "Moedas atualizadas".to_string(),
            }]
        }
        CharacterAction::ConvertCurrency { from, to, amount } => {
            let amount = amount.max(0);
            let from_field = *currency_field(&mut state.currency, from);
            let amount = amount.min(from_field);
            *currency_field(&mut state.currency, from) -= amount;
            let converted = (amount * from.rate()) / to.rate();
            *currency_field(&mut state.currency, to) += converted;
            vec![LogEntry::Note {
                message: "Moedas convertidas".to_string(),
            }]
        }
        CharacterAction::CastSpell {
            spell_id,
            slot,
            pact,
        } => {
            let spell = comp.spells.get(&spell_id);
            let slot_level = slot.unwrap_or_else(|| spell.map(|s| s.level.max(1)).unwrap_or(1));
            if pact {
                state.pact_slots_spent += 1;
            } else if (1..=9).contains(&slot_level) {
                state.slots_spent[(slot_level - 1) as usize] += 1;
            }
            let mut log = vec![LogEntry::Note {
                message: format!("Magia conjurada: {spell_id}"),
            }];
            if let Some(spell) = spell {
                if spell.duration.concentration {
                    if state.concentration.is_some() {
                        log.extend(end_concentration(state));
                    }
                    state.concentration = Some(Concentration {
                        spell_id: spell_id.clone(),
                        slot: slot_level,
                    });
                }
                if let Some(effect) = &spell.effect {
                    state.effects.push(ActiveEffect {
                        uid: Uuid::new_v4(),
                        effect: effect.clone(),
                        source_label: spell.name.clone(),
                        source_character: None,
                        concentration_of: None,
                        rounds: None,
                        active: true,
                    });
                }
            }
            log
        }
        CharacterAction::SpendSlot { level, pact } => {
            if pact {
                state.pact_slots_spent += 1;
            } else if (1..=9).contains(&level) {
                state.slots_spent[(level - 1) as usize] += 1;
            }
            vec![LogEntry::Note {
                message: "Espaço de magia gasto".to_string(),
            }]
        }
        CharacterAction::RecoverSlot { level, pact } => {
            if pact {
                state.pact_slots_spent = state.pact_slots_spent.saturating_sub(1);
            } else if (1..=9).contains(&level) {
                let idx = (level - 1) as usize;
                state.slots_spent[idx] = state.slots_spent[idx].saturating_sub(1);
            }
            vec![LogEntry::Note {
                message: "Espaço de magia recuperado".to_string(),
            }]
        }
        CharacterAction::ToggleFeature { effect_id, active } => {
            if active {
                let toggle = collect_grants(build, comp)
                    .into_iter()
                    .find_map(|(g, _)| match g {
                        Grant::Toggle { effect, cost } if effect.id == effect_id => {
                            Some((effect, cost))
                        }
                        _ => None,
                    });
                if let Some((effect, cost)) = toggle {
                    if let Some((res_id, amount)) = cost {
                        *state.resources_used.entry(res_id).or_insert(0) += amount;
                    }
                    state.effects.push(ActiveEffect {
                        uid: Uuid::new_v4(),
                        effect,
                        source_label: "característica ativada".to_string(),
                        source_character: None,
                        concentration_of: None,
                        rounds: None,
                        active: true,
                    });
                }
            } else {
                state.effects.retain(|e| e.effect.id != effect_id);
            }
            vec![LogEntry::Note {
                message: "Característica alternada".to_string(),
            }]
        }
        CharacterAction::UseActionEconomy { kind, value } => {
            match kind {
                ActionEconomyKind::Action => state.turn.action = value,
                ActionEconomyKind::Bonus => state.turn.bonus = value,
                ActionEconomyKind::Reaction => state.turn.reaction = value,
            }
            vec![LogEntry::Note {
                message: "Economia de ação atualizada".to_string(),
            }]
        }
        CharacterAction::MoveDm { dm } => {
            state.turn.movement_used_dm += dm;
            vec![LogEntry::Note {
                message: format!("Deslocamento usado: +{dm} dm"),
            }]
        }
    }
}

// ---------------------------------------------------------------- Rolagens (requisição)

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RollKind {
    Ability {
        ability: Ability,
    },
    Save {
        ability: Ability,
        purpose: DeathSavePurpose,
    },
    Skill {
        skill: Skill,
    },
    Initiative,
    Attack {
        attack_id: String,
    },
    Damage {
        attack_id: String,
        critical: bool,
    },
    SpellAttack {
        spell_id: Id,
    },
    SpellDamage {
        spell_id: Id,
        slot: u8,
        critical: bool,
    },
    Heal {
        spell_id: Id,
        slot: u8,
    },
    HitDie {
        die: u8,
    },
    Custom {
        formula: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RollVisibility {
    Public,
    Gm,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollRequest {
    pub kind: RollKind,
    #[serde(default)]
    pub mode: Option<D20Mode>,
    /// Modificador manual (ex.: circunstância, Ajudar) somado ao total antes de arredondar.
    #[serde(default)]
    pub bonus: Option<i64>,
    pub visibility: RollVisibility,
}

/// Soma um bônus manual ao resultado de uma rolagem de dano/cura/livre, como
/// um termo constante extra visível no detalhamento.
fn apply_manual_bonus(result: &mut RollResult, bonus: Option<i64>) {
    if let Some(b) = bonus
        && b != 0
    {
        result.total += b;
        result.terms.push(crate::expr::RollTerm::Const {
            value: b,
            label: Some("Bônus manual".to_string()),
        });
    }
}

struct EmptyCtx2;
impl ExprCtx for EmptyCtx2 {
    fn get(&self, path: &str) -> Result<RefValue, ExprError> {
        Err(ExprError::UnknownRef(path.to_string()))
    }
}

/// Contexto de expressão para rolagens livres (`RollKind::Custom`), expõe os
/// atributos e a proficiência já calculados da ficha.
struct SheetCtx<'a> {
    sheet: &'a CharacterSheet,
}
impl ExprCtx for SheetCtx<'_> {
    fn get(&self, path: &str) -> Result<RefValue, ExprError> {
        let parts: Vec<&str> = path.split('.').collect();
        match parts.as_slice() {
            ["prof"] => Ok(RefValue::Int(self.sheet.proficiency_bonus)),
            ["abl", a, "mod"] => ability_from_code(a)
                .and_then(|ab| self.sheet.abilities.get(&ab))
                .map(|s| RefValue::Int(s.modifier))
                .ok_or_else(|| ExprError::UnknownRef(path.to_string())),
            ["abl", a, "score"] => ability_from_code(a)
                .and_then(|ab| self.sheet.abilities.get(&ab))
                .map(|s| RefValue::Int(s.score))
                .ok_or_else(|| ExprError::UnknownRef(path.to_string())),
            ["exhaustion"] => Ok(RefValue::Int(self.sheet.state.exhaustion as i64)),
            _ => Err(ExprError::UnknownRef(path.to_string())),
        }
    }
}

fn simple_outcome(label: &str, result: RollResult, critical: bool) -> RollOutcome {
    RollOutcome {
        label: label.to_string(),
        result,
        mode: D20Mode::Normal,
        breakdown: vec![],
        nat20: false,
        nat1: critical,
    }
}

/// Resolve um `RollRequest` contra a ficha calculada; `None` se a referência
/// (ataque/magia) não existir na ficha/compêndio.
pub fn roll(
    request: &RollRequest,
    sheet: &CharacterSheet,
    comp: &Compendium,
    rng: &mut dyn RngCore,
) -> Option<RollOutcome> {
    let empty = EmptyCtx2;
    match &request.kind {
        RollKind::Ability { ability } => {
            let bonus = sheet.abilities.get(ability)?.modifier + request.bonus.unwrap_or(0);
            let mode = request.mode.unwrap_or(D20Mode::Normal);
            Some(roll_d20_check(
                &format!("Teste de {}", ability.label()),
                bonus,
                mode,
                &[],
                &empty,
                rng,
            ))
        }
        RollKind::Save { ability, purpose } => {
            let bonus = sheet.saves.get(ability)?.bonus + request.bonus.unwrap_or(0);
            let mode = request.mode.unwrap_or(D20Mode::Normal);
            let label = match purpose {
                DeathSavePurpose::Death => "Salvaguarda contra Morte".to_string(),
                DeathSavePurpose::Concentration => "Salvaguarda de Concentração".to_string(),
                DeathSavePurpose::None => format!("Salvaguarda de {}", ability.label()),
            };
            Some(roll_d20_check(&label, bonus, mode, &[], &empty, rng))
        }
        RollKind::Skill { skill } => {
            let bonus = sheet.skills.get(skill)?.bonus + request.bonus.unwrap_or(0);
            let mode = request.mode.unwrap_or(D20Mode::Normal);
            Some(roll_d20_check(
                &format!("Teste de {}", skill.label()),
                bonus,
                mode,
                &[],
                &empty,
                rng,
            ))
        }
        RollKind::Initiative => {
            let mode = request
                .mode
                .or_else(|| sheet.roll_modes.get("initiative").and_then(|m| m.mode))
                .unwrap_or(D20Mode::Normal);
            Some(roll_d20_check(
                "Iniciativa",
                sheet.initiative + request.bonus.unwrap_or(0),
                mode,
                &[],
                &empty,
                rng,
            ))
        }
        RollKind::Attack { attack_id } => {
            let attack = sheet.attacks.iter().find(|a| &a.id == attack_id)?;
            let mode = request
                .mode
                .or_else(|| sheet.roll_modes.get("attack").and_then(|m| m.mode))
                .unwrap_or(D20Mode::Normal);
            let extra: Vec<(Formula, String)> = sheet
                .dice_bonuses
                .get("attack.all.bonus")
                .map(|v| {
                    v.iter()
                        .map(|d| (Formula::new(d.formula.clone()), d.label.clone()))
                        .collect()
                })
                .unwrap_or_default();
            Some(roll_d20_check(
                &format!("Ataque: {}", attack.name),
                attack.attack_bonus + request.bonus.unwrap_or(0),
                mode,
                &extra,
                &empty,
                rng,
            ))
        }
        RollKind::Damage {
            attack_id,
            critical,
        } => {
            let attack = sheet.attacks.iter().find(|a| &a.id == attack_id)?;
            let mut r = Formula::new(attack.damage_formula.clone())
                .eval_roll(&empty, rng, *critical)
                .ok()?;
            apply_manual_bonus(&mut r, request.bonus);
            Some(simple_outcome(
                &format!("Dano: {}", attack.name),
                r,
                *critical,
            ))
        }
        RollKind::SpellAttack { spell_id } => {
            let _ = comp.spells.get(spell_id)?;
            let sc = sheet.spellcasting.values().next()?;
            let mode = request
                .mode
                .or_else(|| sheet.roll_modes.get("attack").and_then(|m| m.mode))
                .unwrap_or(D20Mode::Normal);
            Some(roll_d20_check(
                "Ataque de Magia",
                sc.attack_bonus + request.bonus.unwrap_or(0),
                mode,
                &[],
                &empty,
                rng,
            ))
        }
        RollKind::SpellDamage {
            spell_id,
            slot,
            critical,
        } => {
            let spell = comp.spells.get(spell_id)?;
            let dmg = spell.damage.as_ref()?;
            let mut formula = dmg.dice.0.clone();
            if let Some(per_slot) = &dmg.per_slot {
                let base = spell.level.max(1);
                for _ in 0..slot.saturating_sub(base) {
                    formula = format!("{formula}+{}", per_slot.0);
                }
            }
            let mut r = Formula::new(formula)
                .eval_roll(&empty, rng, *critical)
                .ok()?;
            apply_manual_bonus(&mut r, request.bonus);
            Some(simple_outcome(
                &format!("Dano de {}", spell.name),
                r,
                *critical,
            ))
        }
        RollKind::Heal { spell_id, slot } => {
            let spell = comp.spells.get(spell_id)?;
            let heal = spell.heal.as_ref()?;
            let mut formula = heal.dice.0.clone();
            if let Some(per_slot) = &heal.per_slot {
                let base = spell.level.max(1);
                for _ in 0..slot.saturating_sub(base) {
                    formula = format!("{formula}+{}", per_slot.0);
                }
            }
            let mut r = Formula::new(formula).eval_roll(&empty, rng, false).ok()?;
            apply_manual_bonus(&mut r, request.bonus);
            Some(simple_outcome(&format!("Cura de {}", spell.name), r, false))
        }
        RollKind::HitDie { die } => {
            let con_mod = sheet.abilities.get(&Ability::Con)?.modifier;
            let mut r = Formula::new(format!("1d{die}+{con_mod}"))
                .eval_roll(&empty, rng, false)
                .ok()?;
            apply_manual_bonus(&mut r, request.bonus);
            Some(simple_outcome("Dado de Vida", r, false))
        }
        RollKind::Custom { formula } => {
            let ctx = SheetCtx { sheet };
            let mut r = Formula::new(formula.clone())
                .eval_roll(&ctx, rng, false)
                .ok()?;
            apply_manual_bonus(&mut r, request.bonus);
            Some(simple_outcome("Rolagem livre", r, false))
        }
    }
}
