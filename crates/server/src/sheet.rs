//! Ponte entre o banco e o motor de regras: carregar, derivar e resumir fichas.

use rand::thread_rng;
use rpg_rules::{
    actions,
    character::{CharacterBuild, CharacterState, EquipmentChoice, HpChoice, ItemRef},
    content::{Compendium, ItemKind, ItemQty},
    derive::{self, CharacterSheet, CharacterSummary},
    expr::{ExprCtx, ExprError, Formula, RefValue, RngCore, RollResult},
    validate::{Issue, Severity, validate_build},
};
use serde::Serialize;

use crate::{error::AppError, store::CharRow};

/// Ficha carregada do banco: build, estado e derivados já calculados.
pub struct Loaded {
    pub build: CharacterBuild,
    pub state: CharacterState,
    pub sheet: CharacterSheet,
}

/// Executa `f` com o RNG da thread. Função síncrona: o RNG nunca cruza um `.await`.
pub fn with_rng<T>(f: impl FnOnce(&mut dyn RngCore) -> T) -> T {
    let mut rng = thread_rng();
    f(&mut rng)
}

/// Rola um dado de `sides` faces.
pub fn roll_die(sides: u32) -> u32 {
    with_rng(|rng| rng.gen_die(sides))
}

/// Fórmula sem referências a ficha (ex.: `/dice`).
struct NoRefs;

impl ExprCtx for NoRefs {
    fn get(&self, path: &str) -> Result<RefValue, ExprError> {
        Err(ExprError::UnknownRef(path.to_string()))
    }
}

pub fn roll_formula(formula: &str) -> Result<RollResult, ExprError> {
    with_rng(|rng| Formula(formula.to_string()).eval_roll(&NoRefs, rng, false))
}

pub fn issue(path: &str, message: &str) -> Issue {
    Issue {
        severity: Severity::Error,
        path: path.to_string(),
        message: message.to_string(),
    }
}

/// Erro 422 de um único campo.
pub fn invalid(path: &str, message: &str) -> AppError {
    AppError::Validation {
        message: message.to_string(),
        issues: vec![issue(path, message)],
    }
}

pub fn has_errors(issues: &[Issue]) -> bool {
    issues.iter().any(|i| matches!(i.severity, Severity::Error))
}

/// Validação do motor mais a exigência de uma classe.
pub fn check(build: &CharacterBuild, comp: &Compendium) -> Vec<Issue> {
    let mut issues = validate_build(build, comp);
    if build.classes.is_empty() {
        issues.push(issue("classes", "escolha ao menos uma classe"));
    }
    issues
}

pub fn load(row: &CharRow, comp: &Compendium) -> Result<Loaded, AppError> {
    let build: CharacterBuild = serde_json::from_str(&row.build_json)?;
    let state: CharacterState = serde_json::from_str(&row.state_json)?;
    let sheet = derive_sheet(
        &build,
        &state,
        comp,
        &row.id,
        row.version as u32,
        row.campaign_id.as_deref(),
    );
    Ok(Loaded {
        build,
        state,
        sheet,
    })
}

pub fn parse_state(row: &CharRow) -> Result<CharacterState, AppError> {
    Ok(serde_json::from_str(&row.state_json)?)
}

/// Deriva a ficha e carimba identidade, versão e campanha (o motor não os conhece).
pub fn derive_sheet(
    build: &CharacterBuild,
    state: &CharacterState,
    comp: &Compendium,
    id: &str,
    version: u32,
    campaign_id: Option<&str>,
) -> CharacterSheet {
    let mut sheet = derive::derive(build, state, comp);
    sheet.id = id.to_string();
    sheet.version = version;
    sheet.campaign_id = campaign_id.map(str::to_string);
    sheet
}

pub fn summarize(sheet: &CharacterSheet) -> CharacterSummary {
    let st = &sheet.state;
    CharacterSummary {
        id: sheet.id.clone(),
        name: sheet.build.name.clone(),
        species: sheet.build.species.id.clone(),
        classes: sheet
            .build
            .classes
            .iter()
            .map(|c| (c.class_id.clone(), c.level))
            .collect(),
        hp_current: st.hp_current,
        hp_max: sheet.hp_max,
        hp_temp: st.hp_temp,
        ac: sheet.ac,
        conditions: st
            .conditions
            .iter()
            .map(|c| c.condition_id.clone())
            .collect(),
        exhaustion: st.exhaustion,
        concentration: st.concentration.is_some(),
        death_saves_visible: st.hp_current == 0 && !st.dead,
        dead: st.dead,
    }
}

pub fn to_json<T: Serialize>(value: &T) -> Result<String, AppError> {
    Ok(serde_json::to_string(value)?)
}

/// Estado inicial: inventário dos pacotes escolhidos e ouro. PV fica para depois do cálculo.
pub fn initial_state(build: &CharacterBuild, comp: &Compendium) -> CharacterState {
    let mut state = CharacterState::new(0);
    let mut grants: Vec<ItemQty> = Vec::new();
    let mut gold: i64 = 0;

    if let Some(class) = build
        .classes
        .first()
        .and_then(|c| comp.classes.get(&c.class_id))
    {
        match build.starting_equipment.class {
            EquipmentChoice::A => {
                grants.extend(class.starting_equipment.a.iter().cloned());
                gold += class.starting_equipment.a_gold_pc;
            }
            EquipmentChoice::B => gold += class.starting_equipment.b_gold_pc,
        }
    }
    if let Some(background) = comp.backgrounds.get(&build.background.id) {
        match build.starting_equipment.background {
            EquipmentChoice::A => {
                grants.extend(background.equipment_a.iter().cloned());
                gold += background.a_gold_pc;
            }
            EquipmentChoice::B => gold += background.b_gold_pc,
        }
    }

    for grant in &grants {
        add_grant(&mut state, comp, grant);
    }
    state.currency.pc += gold;
    state
}

/// Estado trazido de outro servidor. Efeitos, Concentração e turno continuam os de `here`: os de lá
/// pertencem ao combate de lá e citam personagens que não existem aqui.
pub fn carried_state(mut state: CharacterState, here: &CharacterState) -> CharacterState {
    state.effects = here.effects.clone();
    state.concentration = here.concentration.clone();
    state.turn = here.turn.clone();
    state.hp_current = state.hp_current.max(0);
    state.hp_temp = state.hp_temp.max(0);
    state.hp_max_reduction = state.hp_max_reduction.max(0);
    state.exhaustion = state.exhaustion.min(6);
    state
}

fn add_grant(state: &mut CharacterState, comp: &Compendium, grant: &ItemQty) {
    let Some(def) = comp.items.get(&grant.item_id) else {
        return;
    };
    if matches!(def.kind, ItemKind::Pack) {
        for inner in &def.pack_contents {
            add_one(state, comp, &inner.item_id, inner.qty * grant.qty);
        }
    } else {
        add_one(state, comp, &grant.item_id, grant.qty);
    }
}

fn add_one(state: &mut CharacterState, comp: &Compendium, item_id: &str, qty: u32) {
    if comp.items.contains_key(item_id) {
        actions::add_item(
            state,
            ItemRef::Compendium {
                id: item_id.to_string(),
            },
            qty,
        );
    }
}

/// Sorteia os PV pendentes (`RollPending`) e devolve notas para o registro.
pub fn resolve_pending(build: &mut CharacterBuild, comp: &Compendium) -> Vec<String> {
    let mut notes = Vec::new();
    for entry in &mut build.classes {
        let Some((hit_die, name)) = comp
            .classes
            .get(&entry.class_id)
            .map(|c| (c.hit_die, c.name.clone()))
        else {
            continue;
        };
        for (index, hp) in entry.hp.iter_mut().enumerate() {
            if matches!(hp, HpChoice::RollPending) {
                let value = roll_die(u32::from(hit_die)) as u8;
                *hp = HpChoice::Rolled { value };
                notes.push(format!("{name}: PV do nível {} rolado: {value}", index + 2));
            }
        }
    }
    notes
}
