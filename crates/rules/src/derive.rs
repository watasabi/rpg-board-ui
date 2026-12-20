//! Cálculo dos derivados da ficha a partir de `CharacterBuild` + `CharacterState`
//! + `Compendium`. Única função pública: [`derive`].

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::character::{
    COMMON_LANGUAGE, CharacterBuild, CharacterState, ItemRef, LANGUAGES_CHOICE,
};
use crate::content::{
    ArmorCategory, Change, ChoiceDef, ColumnKind, Compendium, EffectDef, FeatDef, Grant, ItemDef,
    ItemKind, Op, OptionSource, ToolGrantOrChoice, When,
};
use crate::expr::{D20Mode, ExprCtx, Formula, RefValue};
use crate::ids::{Ability, Id, Skill};

/// Progressão padrão de espaços de magia para conjuradores completos
/// (1º–9º círculo, por nível 1–20). Também usada como tabela combinada de
/// multiclasse (`Tables.multiclass_slots`), que no 5e tem os mesmos valores.
pub const FULL_CASTER_SLOTS: [[u8; 9]; 20] = [
    [2, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 0, 0, 0, 0, 0, 0, 0, 0],
    [4, 2, 0, 0, 0, 0, 0, 0, 0],
    [4, 3, 0, 0, 0, 0, 0, 0, 0],
    [4, 3, 2, 0, 0, 0, 0, 0, 0],
    [4, 3, 3, 0, 0, 0, 0, 0, 0],
    [4, 3, 3, 1, 0, 0, 0, 0, 0],
    [4, 3, 3, 2, 0, 0, 0, 0, 0],
    [4, 3, 3, 3, 1, 0, 0, 0, 0],
    [4, 3, 3, 3, 2, 0, 0, 0, 0],
    [4, 3, 3, 3, 2, 1, 0, 0, 0],
    [4, 3, 3, 3, 2, 1, 0, 0, 0],
    [4, 3, 3, 3, 2, 1, 1, 0, 0],
    [4, 3, 3, 3, 2, 1, 1, 0, 0],
    [4, 3, 3, 3, 2, 1, 1, 1, 0],
    [4, 3, 3, 3, 2, 1, 1, 1, 0],
    [4, 3, 3, 3, 2, 1, 1, 1, 1],
    [4, 3, 3, 3, 3, 1, 1, 1, 1],
    [4, 3, 3, 3, 3, 2, 1, 1, 1],
    [4, 3, 3, 3, 3, 2, 2, 1, 1],
];

pub(crate) fn ability_from_code(s: &str) -> Option<Ability> {
    Ability::ALL.into_iter().find(|a| a.code() == s)
}

fn parse_simple_dice(s: &str) -> Option<(u32, u32)> {
    let s = s.trim();
    let (count, rest) = s.split_once('d')?;
    let count: u32 = count.trim().parse().ok()?;
    let sides: u32 = rest.trim().parse().ok()?;
    Some((count, sides))
}

/// Contexto de avaliação de expressões para um personagem num instante dado.
struct Ctx {
    prof: i64,
    level: i64,
    class_levels: BTreeMap<Id, i64>,
    abilities: BTreeMap<Ability, (i64, i64)>,
    scales: BTreeMap<String, RefValue>,
    exhaustion: i64,
    slot: i64,
    speed_walk_base: i64,
}

impl ExprCtx for Ctx {
    fn get(&self, path: &str) -> Result<RefValue, crate::expr::ExprError> {
        use crate::expr::ExprError;
        let parts: Vec<&str> = path.split('.').collect();
        match parts.as_slice() {
            ["prof"] => Ok(RefValue::Int(self.prof)),
            ["level"] => Ok(RefValue::Int(self.level)),
            ["class", cls, "level"] => {
                Ok(RefValue::Int(*self.class_levels.get(*cls).unwrap_or(&0)))
            }
            ["abl", a, "mod"] => ability_from_code(a)
                .and_then(|ab| self.abilities.get(&ab))
                .map(|(_, m)| RefValue::Int(*m))
                .ok_or_else(|| ExprError::UnknownRef(path.to_string())),
            ["abl", a, "score"] => ability_from_code(a)
                .and_then(|ab| self.abilities.get(&ab))
                .map(|(s, _)| RefValue::Int(*s))
                .ok_or_else(|| ExprError::UnknownRef(path.to_string())),
            ["exhaustion"] => Ok(RefValue::Int(self.exhaustion)),
            ["slot"] => Ok(RefValue::Int(self.slot)),
            ["speed", "walk", "base"] => Ok(RefValue::Int(self.speed_walk_base)),
            ["scale", cls, col] => self
                .scales
                .get(&format!("{cls}.{col}"))
                .copied()
                .ok_or_else(|| ExprError::UnknownRef(path.to_string())),
            _ => Err(ExprError::UnknownRef(path.to_string())),
        }
    }
}

fn ability_mod(score: i64) -> i64 {
    (score - 10).div_euclid(2)
}

// ---------------------------------------------------------------- Output types

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AbilityScore {
    pub score: i64,
    pub modifier: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveEntry {
    pub bonus: i64,
    pub proficient: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkillEntry {
    pub bonus: i64,
    pub proficient: bool,
    pub expertise: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResourceEntry {
    pub name: String,
    pub max: i64,
    pub used: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellcastingEntry {
    pub class_id: Id,
    pub ability: Ability,
    pub dc: i64,
    pub attack_bonus: i64,
    pub slots: [u8; 9],
    pub cantrips_known: i64,
    pub prepared_max: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PactEntry {
    pub slots: u8,
    pub slot_level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttackEntry {
    /// Id estável: uid do item no inventário (armas do compêndio) ou `"desarmado"`.
    pub id: String,
    pub name: String,
    pub attack_bonus: i64,
    /// Fórmula de dano já resolvida (mod de atributo e bônus somados como constante).
    pub damage_formula: String,
    pub dtype: crate::ids::DamageType,
    pub range: crate::content::AttackRange,
    pub mastery: Option<Id>,
    pub proficient: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiceBonus {
    pub formula: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollModeEntry {
    pub advantage_sources: Vec<String>,
    pub disadvantage_sources: Vec<String>,
    pub mode: Option<D20Mode>,
}

impl RollModeEntry {
    fn resolve(&mut self) {
        self.mode = Some(D20Mode::combine(
            !self.advantage_sources.is_empty(),
            !self.disadvantage_sources.is_empty(),
        ));
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DamageFlags {
    pub resist: BTreeSet<String>,
    pub immune: BTreeSet<String>,
    pub vuln: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CharacterSheet {
    /// Preenchidos pelo servidor após `derive()` (não calculados aqui — são
    /// metadados de persistência, não derivados de regra).
    #[serde(default)]
    pub id: Id,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub campaign_id: Option<Id>,
    pub build: CharacterBuild,
    pub state: CharacterState,
    pub abilities: BTreeMap<Ability, AbilityScore>,
    pub proficiency_bonus: i64,
    pub ac: i64,
    pub ac_breakdown: Vec<(String, i64)>,
    pub hp_max: i64,
    pub saves: BTreeMap<Ability, SaveEntry>,
    pub skills: BTreeMap<Skill, SkillEntry>,
    pub passive_perception: i64,
    pub initiative: i64,
    pub speed_dm: BTreeMap<String, i64>,
    /// Sentidos concedidos por espécie/talentos (`Grant::Sense`), com o maior alcance por
    /// id quando há mais de uma fonte (ex.: Visão no Escuro concedida duas vezes, por
    /// espécie e por talento, fica com o maior dos dois alcances).
    pub senses: BTreeMap<String, i64>,
    /// Comum, os escolhidos na criação e os concedidos por classe, espécie ou talento.
    #[serde(default)]
    pub languages: BTreeSet<Id>,
    /// Ferramentas com proficiência.
    #[serde(default)]
    pub tools: BTreeSet<Id>,
    pub carry_capacity_g: i64,
    pub total_weight_g: i64,
    pub spellcasting: BTreeMap<Id, SpellcastingEntry>,
    pub pact: Option<PactEntry>,
    pub resources: BTreeMap<Id, ResourceEntry>,
    pub attacks: Vec<AttackEntry>,
    pub attacks_per_action: u8,
    /// Magias sempre preparadas por característica de classe/subclasse
    /// (`Grant::Spell{always_prepared: true}`), como pares `(class_id, spell_id)`.
    /// Não ficam em `build.spells`: o jogador não as escolhe nem pode removê-las.
    pub always_prepared_spells: Vec<(Id, Id)>,
    pub roll_modes: BTreeMap<String, RollModeEntry>,
    pub dice_bonuses: BTreeMap<String, Vec<DiceBonus>>,
    pub flags: DamageFlags,
    pub d20_bonus: i64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CharacterSummary {
    pub id: Id,
    pub name: String,
    pub species: Id,
    pub classes: Vec<(Id, u8)>,
    pub hp_current: i64,
    pub hp_max: i64,
    pub hp_temp: i64,
    pub ac: i64,
    pub conditions: Vec<Id>,
    pub exhaustion: u8,
    pub concentration: bool,
    pub death_saves_visible: bool,
    pub dead: bool,
}

// ---------------------------------------------------------------- Aggregator

#[derive(Default)]
struct Aggregator {
    adds: BTreeMap<String, i64>,
    dice_adds: BTreeMap<String, Vec<DiceBonus>>,
    maxes: BTreeMap<String, Vec<(i64, String)>>,
    sets: BTreeMap<String, Vec<i64>>,
    grants: BTreeSet<String>,
}

impl Aggregator {
    fn apply(&mut self, change: &Change, ctx: &Ctx, source: &str, gate: &GateState) {
        if let Some(when) = change.when {
            let ok = match when {
                When::Unarmored => gate.unarmored,
                When::UnarmoredNoShield => gate.unarmored_no_shield,
                When::ArmorWorn => gate.armor_worn,
                // Gates por ataque específico (StrengthAttack/MeleeAttack/RangedAttack)
                // são resolvidos no momento do ataque, não na agregação global.
                When::StrengthAttack | When::MeleeAttack | When::RangedAttack => return,
            };
            if !ok {
                return;
            }
        }
        match change.op {
            Op::Grant => {
                self.grants.insert(change.target.clone());
            }
            Op::Add => {
                let formula = Formula::new(change.value.clone());
                match formula.eval_int(ctx) {
                    Ok(v) => *self.adds.entry(change.target.clone()).or_insert(0) += v,
                    Err(_) => {
                        self.dice_adds
                            .entry(change.target.clone())
                            .or_default()
                            .push(DiceBonus {
                                formula: change.value.clone(),
                                label: source.to_string(),
                            });
                    }
                }
            }
            Op::Max => {
                if let Ok(v) = Formula::new(change.value.clone()).eval_int(ctx) {
                    self.maxes
                        .entry(change.target.clone())
                        .or_default()
                        .push((v, source.to_string()));
                }
            }
            Op::Set => {
                if let Ok(v) = Formula::new(change.value.clone()).eval_int(ctx) {
                    self.sets.entry(change.target.clone()).or_default().push(v);
                }
            }
        }
    }

    fn total(&self, target: &str) -> i64 {
        if let Some(vs) = self.sets.get(target) {
            return vs.iter().copied().min().unwrap_or(0);
        }
        let base_max = self
            .maxes
            .get(target)
            .and_then(|vs| vs.iter().map(|(v, _)| *v).max())
            .unwrap_or(0);
        base_max + self.adds.get(target).copied().unwrap_or(0)
    }

    #[allow(dead_code)]
    fn has_grant(&self, target: &str) -> bool {
        self.grants.contains(target)
    }
}

#[derive(Default, Clone, Copy)]
struct GateState {
    unarmored: bool,
    unarmored_no_shield: bool,
    armor_worn: bool,
}

/// Coleta um efeito completo (`Passive`, condição ou item mágico) no agregador.
fn apply_effect(agg: &mut Aggregator, effect: &EffectDef, ctx: &Ctx, gate: &GateState) {
    for change in &effect.changes {
        agg.apply(change, ctx, &effect.name, gate);
    }
}

/// Reúne todos os `Grant`s ativos do personagem: classes/subclasses até o
/// nível atual, espécie/linhagem, antecedente, talentos e opções escolhidas.
pub(crate) fn collect_grants(build: &CharacterBuild, comp: &Compendium) -> Vec<(Grant, String)> {
    let mut out = Vec::new();
    for (idx, entry) in build.classes.iter().enumerate() {
        if let Some(class) = comp.classes.get(&entry.class_id) {
            for feature in &class.features {
                if feature.level <= entry.level {
                    for g in &feature.grants {
                        out.push((g.clone(), format!("{}: {}", class.name, feature.name)));
                    }
                }
            }
            if let Some(sub_id) = &entry.subclass_id
                && let Some(sub) = class.subclasses.iter().find(|s| &s.id == sub_id)
            {
                for feature in &sub.features {
                    if feature.level <= entry.level {
                        for g in &feature.grants {
                            out.push((g.clone(), format!("{}: {}", sub.name, feature.name)));
                        }
                    }
                }
            }
            // Proficiências iniciais (armas/armaduras/ferramentas) só valem para a primeira
            // classe por inteiro; classes de multiclasse usam o conjunto reduzido de
            // `multiclass_grants` abaixo, igual às perícias (ver `reachable_choices`).
            if idx == 0 {
                for g in &class.weapon_profs {
                    out.push((g.clone(), format!("{}: proficiências iniciais", class.name)));
                }
                for g in &class.armor_profs {
                    out.push((g.clone(), format!("{}: proficiências iniciais", class.name)));
                }
                for g in &class.tool_grants {
                    out.push((g.clone(), format!("{}: proficiências iniciais", class.name)));
                }
            }
            // multiclasse: classes após a primeira usam multiclass_grants
            if idx > 0 {
                for g in &class.multiclass_grants {
                    out.push((g.clone(), format!("{} (multiclasse)", class.name)));
                }
            }
        }
    }
    let total_level = build.total_level();
    if let Some(species) = comp.species.get(&build.species.id) {
        for f in &species.features {
            if u32::from(f.level) <= total_level {
                for g in &f.grants {
                    out.push((g.clone(), format!("{}: {}", species.name, f.name)));
                }
            }
        }
        if let Some(lineage_id) = &build.species.lineage
            && let Some(lineage) = species.lineages.iter().find(|l| &l.id == lineage_id)
        {
            for f in &lineage.features {
                if u32::from(f.level) <= total_level {
                    for g in &f.grants {
                        out.push((g.clone(), format!("{}: {}", lineage.name, f.name)));
                    }
                }
            }
        }
    }
    if let Some(bg) = comp.backgrounds.get(&build.background.id) {
        for s in bg.skills {
            out.push((
                Grant::SkillProf { skill: s },
                format!("Antecedente: {}", bg.name),
            ));
        }
    }
    for pick in &build.feats {
        if let Some(feat) = comp.feats.get(&pick.feat_id) {
            for g in &feat.grants {
                out.push((g.clone(), format!("Talento: {}", feat.name)));
            }
        }
    }
    out
}

fn ability_from_id(id: &str) -> Option<Ability> {
    serde_json::from_value(serde_json::Value::String(id.to_string())).ok()
}

fn skill_from_id(id: &str) -> Option<Skill> {
    serde_json::from_value(serde_json::Value::String(id.to_string())).ok()
}

/// Todos os `ChoiceDef` "soltos" (fora de talentos) alcançáveis pelo build no nível atual:
/// escolha de perícias/ferramentas da classe, escolhas de características de classe/subclasse
/// até o nível, escolhas de traços de espécie/linhagem e a escolha de ferramenta do antecedente
/// (quando ele usa `ChoiceDef` em vez de um `Grant` fixo).
fn reachable_choices<'a>(
    build: &CharacterBuild,
    comp: &'a Compendium,
) -> Vec<(&'a ChoiceDef, String)> {
    let mut out = Vec::new();
    for entry in &build.classes {
        let Some(class) = comp.classes.get(&entry.class_id) else {
            continue;
        };
        out.push((&class.skill_choice, class.name.clone()));
        for c in &class.tool_choices {
            out.push((c, class.name.clone()));
        }
        for feature in &class.features {
            if feature.level <= entry.level {
                for c in &feature.choices {
                    out.push((c, format!("{}: {}", class.name, feature.name)));
                }
            }
        }
        if let Some(sub_id) = &entry.subclass_id
            && let Some(sub) = class.subclasses.iter().find(|s| &s.id == sub_id)
        {
            for feature in &sub.features {
                if feature.level <= entry.level {
                    for c in &feature.choices {
                        out.push((c, format!("{}: {}", sub.name, feature.name)));
                    }
                }
            }
        }
    }
    let total_level = build.total_level();
    if let Some(species) = comp.species.get(&build.species.id) {
        for f in &species.features {
            if u32::from(f.level) <= total_level {
                for c in &f.choices {
                    out.push((c, format!("{}: {}", species.name, f.name)));
                }
            }
        }
        if let Some(lineage_id) = &build.species.lineage
            && let Some(lineage) = species.lineages.iter().find(|l| &l.id == lineage_id)
        {
            for f in &lineage.features {
                if u32::from(f.level) <= total_level {
                    for c in &f.choices {
                        out.push((c, format!("{}: {}", lineage.name, f.name)));
                    }
                }
            }
        }
    }
    if let Some(bg) = comp.backgrounds.get(&build.background.id)
        && let ToolGrantOrChoice::Choice(c) = &bg.tool
    {
        out.push((c, format!("Antecedente: {}", bg.name)));
    }
    out
}

/// Converte uma lista de ids escolhidos numa `OptionSource` genérica em `Grant`s: perícias,
/// especialização, ferramentas, idiomas e opções de classe (invocações, metamagia, manobras
/// etc., cujos próprios `grants` ficam em `ClassDef::options`). Escolhas de atributo (`Abilities`)
/// não passam por aqui: aumento de valor é tratado em [`ability_increase_bonuses`] e proficiência
/// em salvaguarda (talento Resiliente) é tratada no chamador, por id do `ChoiceDef`.
fn push_option_grants(
    out: &mut Vec<(Grant, String)>,
    options: &OptionSource,
    picked: &[Id],
    comp: &Compendium,
    label: &str,
) {
    match options {
        OptionSource::Skills { .. } | OptionSource::AnySkill => {
            for id in picked {
                if let Some(skill) = skill_from_id(id) {
                    out.push((Grant::SkillProf { skill }, label.to_string()));
                }
            }
        }
        OptionSource::ExpertiseFromProficient => {
            for id in picked {
                if let Some(skill) = skill_from_id(id) {
                    out.push((Grant::Expertise { skill }, label.to_string()));
                }
            }
        }
        OptionSource::Tools { .. } => {
            for id in picked {
                out.push((Grant::ToolProf { id: id.clone() }, label.to_string()));
            }
        }
        OptionSource::AnyLanguage => {
            for id in picked {
                out.push((Grant::Language { id: id.clone() }, label.to_string()));
            }
        }
        OptionSource::Ids { ids_kind, .. } if ids_kind == "option" => {
            for id in picked {
                for class in comp.classes.values() {
                    if let Some(opt) = class.options.iter().find(|o| &o.id == id) {
                        for g in &opt.grants {
                            out.push((g.clone(), label.to_string()));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// `Grant`s vindos de escolhas (não de listas estáticas de característica): perícias e
/// ferramentas da classe, escolhas de traços, opções de classe e as escolhas internas de
/// talentos (exceto atributo, ver [`ability_increase_bonuses`]).
fn choice_grants(build: &CharacterBuild, comp: &Compendium) -> Vec<(Grant, String)> {
    let mut out = Vec::new();
    for (choice, label) in reachable_choices(build, comp) {
        if let Some(picked) = build.choices.get(&choice.id) {
            push_option_grants(&mut out, &choice.options, picked, comp, &label);
        }
    }
    for pick in &build.feats {
        let Some(feat) = comp.feats.get(&pick.feat_id) else {
            continue;
        };
        let label = format!("Talento: {}", feat.name);
        for choice in &feat.choices {
            let Some(picked) = pick.choices.get(&choice.id) else {
                continue;
            };
            if choice.id == "aumento-atributo" {
                continue;
            }
            if choice.id == "salvaguarda" {
                for id in picked {
                    if let Some(ability) = ability_from_id(id) {
                        out.push((Grant::SaveProf { ability }, label.clone()));
                    }
                }
                continue;
            }
            push_option_grants(&mut out, &choice.options, picked, comp, &label);
        }
    }
    out
}

/// Bônus de atributo vindos da escolha "Aumento no Valor de Atributo" (a própria característica
/// de classe nos níveis 4/8/... e os talentos gerais que a incluem como segundo benefício).
/// Precisa ser calculado antes dos atributos finais (ver uso em [`derive`]); repetir o mesmo
/// atributo duas vezes soma +2, como prevê a regra.
fn ability_increase_bonuses(build: &CharacterBuild, comp: &Compendium) -> BTreeMap<Ability, i64> {
    let mut out = BTreeMap::new();
    for pick in &build.feats {
        let Some(feat) = comp.feats.get(&pick.feat_id) else {
            continue;
        };
        for choice in &feat.choices {
            if choice.id != "aumento-atributo" {
                continue;
            }
            if let Some(picked) = pick.choices.get(&choice.id) {
                for id in picked {
                    if let Some(ability) = ability_from_id(id) {
                        *out.entry(ability).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    out
}

#[allow(dead_code)]
fn collect_feats<'a>(build: &CharacterBuild, comp: &'a Compendium) -> Vec<&'a FeatDef> {
    build
        .feats
        .iter()
        .filter_map(|p| comp.feats.get(&p.feat_id))
        .collect()
}

/// Como [`collect_grants`], mas só de características de classe/subclasse e
/// preservando o `class_id` que concedeu cada grant (necessário para magias
/// sempre preparadas e para o dado de Ataque Desarmado, que dependem de a
/// qual classe do build a característica pertence).
fn class_feature_grants(build: &CharacterBuild, comp: &Compendium) -> Vec<(Id, Grant)> {
    let mut out = Vec::new();
    for entry in &build.classes {
        let Some(class) = comp.classes.get(&entry.class_id) else {
            continue;
        };
        for feature in &class.features {
            if feature.level <= entry.level {
                for g in &feature.grants {
                    out.push((entry.class_id.clone(), g.clone()));
                }
            }
        }
        if let Some(sub_id) = &entry.subclass_id
            && let Some(sub) = class.subclasses.iter().find(|s| &s.id == sub_id)
        {
            for feature in &sub.features {
                if feature.level <= entry.level {
                    for g in &feature.grants {
                        out.push((entry.class_id.clone(), g.clone()));
                    }
                }
            }
        }
    }
    out
}

/// Calcula a ficha derivada completa.
pub fn derive(build: &CharacterBuild, state: &CharacterState, comp: &Compendium) -> CharacterSheet {
    let mut warnings = Vec::new();
    let total_level = build.total_level() as i64;
    let prof = 2 + (total_level - 1).max(0) / 4;

    // -- 1-2. Atributos --
    // Bônus de Aumento no Valor de Atributo (característica de classe nos níveis 4/8/... e
    // talentos gerais que o incluem) precisam ser somados aqui, antes do `ctx` ser montado:
    // ao contrário dos demais `Grant`s, eles afetam os próprios atributos usados por todas as
    // outras fórmulas (`@abl.*.mod`), não um alvo agregado consumido depois.
    let asi_bonuses = ability_increase_bonuses(build, comp);
    let mut abilities: BTreeMap<Ability, (i64, i64)> = BTreeMap::new();
    for ab in Ability::ALL {
        let base = build.base_score(ab) as i64;
        let bonus = *build.background.bonuses.get(&ab).unwrap_or(&0) as i64;
        let asi = *asi_bonuses.get(&ab).unwrap_or(&0);
        let score = (base + bonus + asi).min(20);
        abilities.insert(ab, (score, ability_mod(score)));
    }

    let class_levels: BTreeMap<Id, i64> = build
        .classes
        .iter()
        .map(|c| (c.class_id.clone(), c.level as i64))
        .collect();

    // scales: para cada classe do build, cada coluna da progressão no nível atual
    let mut scales: BTreeMap<String, RefValue> = BTreeMap::new();
    for entry in &build.classes {
        if let Some(class) = comp.classes.get(&entry.class_id) {
            for col in &class.progression {
                let key = format!("{}.{}", entry.class_id, col.key);
                match col.kind {
                    ColumnKind::Int => {
                        scales.insert(key, RefValue::Int(col.int_at(entry.level)));
                    }
                    ColumnKind::Dice => {
                        if let Some((c, s)) = parse_simple_dice(col.at(entry.level)) {
                            scales.insert(key, RefValue::Dice(c, s));
                        }
                    }
                    ColumnKind::Text => {}
                }
            }
        }
    }

    let species_speed = comp
        .species
        .get(&build.species.id)
        .map(|s| s.speed_dm)
        .unwrap_or(0);

    let ctx = Ctx {
        prof,
        level: total_level,
        class_levels: class_levels.clone(),
        abilities: abilities.clone(),
        scales,
        exhaustion: state.exhaustion as i64,
        slot: 0,
        speed_walk_base: species_speed,
    };

    // -- inventário: equipamento, peso, armadura/escudo --
    let mut total_weight_g: i64 = 0;
    let mut armor_item: Option<&ItemDef> = None;
    let mut shield_item: Option<&ItemDef> = None;
    let mut equipped_magic: Vec<&ItemDef> = Vec::new();
    for inv in &state.inventory {
        let (weight, item_def) = match &inv.item {
            ItemRef::Compendium { id } => {
                let def = comp.items.get(id);
                (def.map(|d| d.weight_g).unwrap_or(0), def)
            }
            ItemRef::Custom { weight_g, .. } => (*weight_g, None),
        };
        total_weight_g += weight * inv.qty as i64;
        if inv.equipped
            && let Some(def) = item_def
        {
            match def.kind {
                ItemKind::Armor => armor_item = Some(def),
                ItemKind::Shield => shield_item = Some(def),
                _ => {}
            }
            if inv.attuned && def.magic.is_some() {
                equipped_magic.push(def);
            }
        }
    }

    let gate = GateState {
        unarmored: armor_item.is_none(),
        unarmored_no_shield: armor_item.is_none() && shield_item.is_none(),
        armor_worn: armor_item.is_some(),
    };

    // -- 4-5. Efeitos ativos e agregação --
    let mut agg = Aggregator::default();
    let mut senses: BTreeMap<String, i64> = BTreeMap::new();
    let mut tools: BTreeSet<Id> = BTreeSet::new();
    let mut languages: BTreeSet<Id> = BTreeSet::from([COMMON_LANGUAGE.to_string()]);
    languages.extend(
        build
            .choices
            .get(LANGUAGES_CHOICE)
            .into_iter()
            .flatten()
            .cloned(),
    );
    for (grant, source) in collect_grants(build, comp)
        .into_iter()
        .chain(choice_grants(build, comp))
    {
        match &grant {
            Grant::Passive { effect } => apply_effect(&mut agg, effect, &ctx, &gate),
            Grant::SaveProf { ability } => {
                agg.grants.insert(format!("save-prof.{}", ability.code()));
            }
            Grant::SkillProf { skill } => {
                agg.grants.insert(format!("skill-prof.{}", skill.slug()));
            }
            Grant::Expertise { skill } => {
                agg.grants.insert(format!("skill-expert.{}", skill.slug()));
            }
            Grant::WeaponProf { id } => {
                agg.grants.insert(format!("weapon-prof.{id}"));
            }
            Grant::ArmorProf { id } => {
                agg.grants.insert(format!("armor-prof.{id}"));
            }
            Grant::ToolProf { id } => {
                agg.grants.insert(format!("tool-prof.{id}"));
                tools.insert(id.clone());
            }
            Grant::Language { id } => {
                languages.insert(id.clone());
            }
            Grant::Toggle { .. } => { /* ativado via ação; não entra por padrão */ }
            Grant::Resource { def } => {
                // registrado em `resources` abaixo
                let _ = (def, &source);
            }
            Grant::Sense { id, dm } => {
                senses
                    .entry(id.clone())
                    .and_modify(|v| *v = (*v).max(*dm))
                    .or_insert(*dm);
            }
            _ => {}
        }
    }
    // condições ativas (inclui Exaustão sintética)
    let mut active_condition_ids: Vec<Id> = state
        .conditions
        .iter()
        .map(|c| c.condition_id.clone())
        .collect();
    if state.exhaustion > 0 {
        active_condition_ids.push("exaustao".to_string());
    }
    for cond_id in &active_condition_ids {
        if let Some(cond) = comp.conditions.get(cond_id) {
            apply_effect(&mut agg, &cond.effect, &ctx, &gate);
        }
    }
    // efeitos ativos de estado (toggles ligados, magias etc.)
    for eff in &state.effects {
        if eff.active {
            apply_effect(&mut agg, &eff.effect, &ctx, &gate);
        }
    }
    // bônus mágicos de itens sintonizados/equipados
    for item in &equipped_magic {
        if let Some(magic) = &item.magic {
            if magic.ac_bonus != 0 {
                *agg.adds.entry("ac.bonus".to_string()).or_insert(0) += magic.ac_bonus;
            }
            if magic.attack_bonus != 0 {
                *agg.adds.entry("attack.all.bonus".to_string()).or_insert(0) += magic.attack_bonus;
                *agg.adds.entry("damage.all.bonus".to_string()).or_insert(0) += magic.attack_bonus;
            }
            for eff in &magic.effects {
                apply_effect(&mut agg, eff, &ctx, &gate);
            }
        }
    }

    // -- 3. Proficiência já calculada acima --

    // -- 6. CA --
    let des_mod = abilities[&Ability::Des].1;
    let con_mod = abilities[&Ability::Con].1;
    let mut ac_breakdown: Vec<(String, i64)> = Vec::new();
    let mut candidates: Vec<(i64, String)> = vec![(10 + des_mod, "sem armadura".to_string())];
    if let Some(armor) = armor_item
        && let Some(ad) = &armor.armor
    {
        let dex_part = if matches!(ad.category, ArmorCategory::Heavy) {
            0
        } else {
            match ad.dex_cap {
                Some(cap) => des_mod.min(cap as i64),
                None => des_mod,
            }
        };
        candidates.push((ad.base_ac + dex_part, format!("{} vestida", armor.name)));
    }
    if let Some(vs) = agg.maxes.get("ac.base") {
        for (v, label) in vs {
            candidates.push((*v, label.clone()));
        }
    }
    let (base_ac, base_label) = candidates
        .iter()
        .max_by_key(|(v, _)| *v)
        .cloned()
        .unwrap_or((10, "sem armadura".to_string()));
    ac_breakdown.push((base_label, base_ac));
    let mut ac = base_ac;
    if let Some(shield) = shield_item {
        let bonus = shield.armor.as_ref().map(|a| a.base_ac).unwrap_or(2);
        ac += bonus;
        ac_breakdown.push((shield.name.clone(), bonus));
    }
    let ac_bonus_flat = agg.adds.get("ac.bonus").copied().unwrap_or(0);
    if ac_bonus_flat != 0 {
        ac += ac_bonus_flat;
        ac_breakdown.push(("bônus".to_string(), ac_bonus_flat));
    }

    // -- 7. PV máximo --
    let mut hp_max = 0i64;
    for (idx, entry) in build.classes.iter().enumerate() {
        let class = comp.classes.get(&entry.class_id);
        let hit_die = class.map(|c| c.hit_die as i64).unwrap_or(8);
        let hp_fixed = class.map(|c| c.hp_fixed as i64).unwrap_or(hit_die / 2 + 1);
        if idx == 0 {
            hp_max += hit_die + con_mod.max(1 - hit_die);
            for lvl in 2..=entry.level {
                let choice_idx = (lvl - 2) as usize;
                let amount = match entry.hp.get(choice_idx) {
                    Some(crate::character::HpChoice::Rolled { value }) => *value as i64,
                    _ => hp_fixed,
                };
                if matches!(
                    entry.hp.get(choice_idx),
                    Some(crate::character::HpChoice::RollPending)
                ) {
                    warnings.push(format!(
                        "PV pendente de rolagem no nível {lvl} de {}",
                        entry.class_id
                    ));
                }
                hp_max += (amount + con_mod).max(1);
            }
        } else {
            for lvl in 1..=entry.level {
                let choice_idx = (lvl - 1) as usize;
                let amount = match entry.hp.get(choice_idx) {
                    Some(crate::character::HpChoice::Rolled { value }) => *value as i64,
                    _ => hp_fixed,
                };
                hp_max += (amount + con_mod).max(1);
            }
        }
    }
    hp_max += agg.adds.get("hp.max.bonus").copied().unwrap_or(0);
    hp_max -= state.hp_max_reduction;

    // -- 8. Salvaguardas, perícias, percepção passiva, iniciativa --
    let mut saves = BTreeMap::new();
    for ab in Ability::ALL {
        let proficient = build
            .classes
            .first()
            .and_then(|c0| comp.classes.get(&c0.class_id))
            .map(|c| c.saves.contains(&ab))
            .unwrap_or(false)
            || agg.grants.contains(&format!("save-prof.{}", ab.code()));
        let (_, m) = abilities[&ab];
        let bonus = m
            + if proficient { prof } else { 0 }
            + agg
                .adds
                .get(&format!("save.{}.bonus", ab.code()))
                .copied()
                .unwrap_or(0);
        saves.insert(ab, SaveEntry { bonus, proficient });
    }

    let mut skills = BTreeMap::new();
    for sk in Skill::ALL {
        let proficient = agg.grants.contains(&format!("skill-prof.{}", sk.slug()));
        let expertise = agg.grants.contains(&format!("skill-expert.{}", sk.slug()));
        let m = abilities[&sk.ability()].1;
        let mut bonus = m;
        if expertise {
            bonus += prof * 2;
        } else if proficient {
            bonus += prof;
        }
        bonus += agg
            .adds
            .get(&format!("skill.{}.bonus", sk.slug()))
            .copied()
            .unwrap_or(0);
        skills.insert(
            sk,
            SkillEntry {
                bonus,
                proficient,
                expertise,
            },
        );
    }
    let passive_perception = 10 + skills[&Skill::Percepcao].bonus;
    let initiative = des_mod + agg.adds.get("initiative.bonus").copied().unwrap_or(0);

    // -- 9. Deslocamento e carga --
    let carry_capacity_g = abilities[&Ability::For].0 * build.species.size.carry_factor_g();
    let mut speed_walk = species_speed + agg.total("speed.walk");
    if total_weight_g > carry_capacity_g {
        speed_walk = speed_walk.min(15);
        warnings.push("Sobrecarregado: deslocamento limitado a 1,5 m.".to_string());
    }
    speed_walk = speed_walk.max(0);
    let mut speed_dm = BTreeMap::new();
    speed_dm.insert("walk".to_string(), speed_walk);
    for kind in ["fly", "swim", "climb"] {
        let v = agg.total(&format!("speed.{kind}"));
        if v != 0 {
            speed_dm.insert(kind.to_string(), v);
        }
    }

    // -- 10. Conjuração --
    let mut spellcasting = BTreeMap::new();
    let mut pact: Option<PactEntry> = None;
    let mut caster_level_sum = 0i64;
    for entry in &build.classes {
        let Some(class) = comp.classes.get(&entry.class_id) else {
            continue;
        };
        let Some(sc) = &class.spellcasting else {
            continue;
        };
        let m = abilities[&sc.ability].1;
        let dc = 8 + m + prof + agg.adds.get("spell.dc.bonus").copied().unwrap_or(0);
        let attack_bonus = m + prof + agg.adds.get("spell.attack.bonus").copied().unwrap_or(0);
        let cantrips_known = sc
            .cantrips_col
            .as_ref()
            .and_then(|c| class.column(c))
            .map(|c| c.int_at(entry.level))
            .unwrap_or(0);
        let prepared_max = sc
            .prepared_col
            .as_ref()
            .and_then(|c| class.column(c))
            .map(|c| c.int_at(entry.level))
            .unwrap_or(0);
        match sc.kind {
            crate::content::SpellcastingKind::Pact => {
                let slots = sc
                    .pact_slots_col
                    .as_ref()
                    .and_then(|c| class.column(c))
                    .map(|c| c.int_at(entry.level) as u8)
                    .unwrap_or(0);
                let slot_level = sc
                    .pact_level_col
                    .as_ref()
                    .and_then(|c| class.column(c))
                    .map(|c| c.int_at(entry.level) as u8)
                    .unwrap_or(1);
                pact = Some(PactEntry { slots, slot_level });
            }
            crate::content::SpellcastingKind::Full => caster_level_sum += entry.level as i64,
            crate::content::SpellcastingKind::Half => {
                caster_level_sum += (entry.level as i64 + 1) / 2
            }
            crate::content::SpellcastingKind::Third => caster_level_sum += entry.level as i64 / 3,
        }
        if !matches!(sc.kind, crate::content::SpellcastingKind::Pact) {
            spellcasting.insert(
                entry.class_id.clone(),
                SpellcastingEntry {
                    class_id: entry.class_id.clone(),
                    ability: sc.ability,
                    dc,
                    attack_bonus,
                    slots: [0; 9],
                    cantrips_known,
                    prepared_max,
                },
            );
        }
    }
    let non_pact_casters: Vec<&Id> = build
        .classes
        .iter()
        .filter(|e| {
            comp.classes
                .get(&e.class_id)
                .and_then(|c| c.spellcasting.as_ref())
                .map(|sc| !matches!(sc.kind, crate::content::SpellcastingKind::Pact))
                .unwrap_or(false)
        })
        .map(|e| &e.class_id)
        .collect();
    if non_pact_casters.len() == 1 {
        let cid = non_pact_casters[0];
        let class_level = build
            .classes
            .iter()
            .find(|e| &e.class_id == cid)
            .map(|e| e.level)
            .unwrap_or(1);
        if let Some(entry) = spellcasting.get_mut(cid)
            && let Some(class) = comp.classes.get(cid)
            && let Some(sc) = &class.spellcasting
        {
            let mut slots = [0u8; 9];
            for (i, col_key) in sc.slots_cols.iter().enumerate() {
                if i >= 9 {
                    break;
                }
                if let Some(col) = class.column(col_key) {
                    slots[i] = col.int_at(class_level) as u8;
                }
            }
            entry.slots = slots;
        }
    } else if non_pact_casters.len() > 1 && caster_level_sum > 0 {
        let row = FULL_CASTER_SLOTS[(caster_level_sum.min(20) - 1) as usize];
        for cid in &non_pact_casters {
            if let Some(entry) = spellcasting.get_mut(*cid) {
                entry.slots = row;
            }
        }
    }

    // -- 11. Recursos --
    let mut resources = BTreeMap::new();
    for (grant, _source) in collect_grants(build, comp) {
        if let Grant::Resource { def } = &grant {
            let max = def.max.eval_int(&ctx).unwrap_or(0);
            let used = *state.resources_used.get(&def.id).unwrap_or(&0) as i64;
            resources.insert(
                def.id.clone(),
                ResourceEntry {
                    name: def.name.clone(),
                    max,
                    used,
                },
            );
        }
        if let Grant::Toggle {
            cost: Some((res_id, _)),
            ..
        } = &grant
        {
            resources.entry(res_id.clone()).or_default();
        }
    }

    // -- 12. Ataques --
    let for_mod = abilities[&Ability::For].1;
    let mut attacks: Vec<AttackEntry> = Vec::new();
    let damage_all_bonus = agg.adds.get("damage.all.bonus").copied().unwrap_or(0);
    let attack_all_bonus = agg.adds.get("attack.all.bonus").copied().unwrap_or(0);
    for inv in &state.inventory {
        if !inv.equipped {
            continue;
        }
        let ItemRef::Compendium { id: item_id } = &inv.item else {
            continue;
        };
        let Some(item) = comp.items.get(item_id) else {
            continue;
        };
        let Some(weapon) = &item.weapon else { continue };
        let finesse = weapon.properties.iter().any(|p| p.id == "acuidade");
        let is_ranged = matches!(weapon.range, crate::content::AttackRange::Ranged);
        let abl_mod = if is_ranged {
            des_mod
        } else if finesse {
            for_mod.max(des_mod)
        } else {
            for_mod
        };
        let category_slug = match weapon.category {
            crate::content::WeaponCategory::Simple => "simples",
            crate::content::WeaponCategory::Martial => "marciais",
        };
        let proficient = agg.grants.contains(&format!("weapon-prof.{category_slug}"))
            || agg.grants.contains(&format!("weapon-prof.{item_id}"));
        let range_key = if is_ranged { "ranged" } else { "melee" };
        let range_bonus = agg
            .adds
            .get(&format!("attack.{range_key}.bonus"))
            .copied()
            .unwrap_or(0);
        let range_dmg_bonus = agg
            .adds
            .get(&format!("damage.{range_key}.bonus"))
            .copied()
            .unwrap_or(0);
        let attack_bonus =
            abl_mod + if proficient { prof } else { 0 } + attack_all_bonus + range_bonus;
        let dmg_const = abl_mod + damage_all_bonus + range_dmg_bonus;
        let damage_formula = if dmg_const == 0 {
            weapon.damage.0.clone()
        } else if dmg_const > 0 {
            format!("{}+{}", weapon.damage.0, dmg_const)
        } else {
            format!("{}{}", weapon.damage.0, dmg_const)
        };
        let mastery = weapon
            .mastery
            .clone()
            .filter(|m| build.weapon_masteries.contains(m));
        attacks.push(AttackEntry {
            id: inv.uid.to_string(),
            name: item.name.clone(),
            attack_bonus,
            damage_formula,
            dtype: weapon.dtype,
            range: weapon.range,
            mastery,
            proficient,
        });
    }
    // Ataque Desarmado: sempre disponível. Monges e similares usam o dado de
    // `UnarmoredStrikeDie` (ex.: Artes Marciais) em vez do 1 fixo, com o maior
    // entre For e Des somado ao dano (per o M1: "`1 + mod For`, ou o dado de
    // `UnarmoredStrikeDie` + max(For, Des)").
    let unarmored_strike_die = class_feature_grants(build, comp)
        .into_iter()
        .find_map(|(class_id, g)| match g {
            Grant::UnarmoredStrikeDie { column } => Some((class_id, column)),
            _ => None,
        })
        .and_then(
            |(class_id, column)| match ctx.scales.get(&format!("{class_id}.{column}")) {
                Some(RefValue::Dice(c, s)) => Some((*c, *s)),
                _ => None,
            },
        );
    let unarmed_mod = unarmored_strike_die
        .map(|_| for_mod.max(des_mod))
        .unwrap_or(for_mod);
    let unarmed_damage = match unarmored_strike_die {
        Some((c, s)) => {
            let bonus = unarmed_mod + damage_all_bonus;
            if bonus == 0 {
                format!("{c}d{s}")
            } else if bonus > 0 {
                format!("{c}d{s}+{bonus}")
            } else {
                format!("{c}d{s}{bonus}")
            }
        }
        None => format!("{}", (1 + unarmed_mod + damage_all_bonus).max(0)),
    };
    attacks.push(AttackEntry {
        id: "desarmado".to_string(),
        name: "Ataque Desarmado".to_string(),
        attack_bonus: unarmed_mod + prof + attack_all_bonus,
        damage_formula: unarmed_damage,
        dtype: crate::ids::DamageType::Contundente,
        range: crate::content::AttackRange::Melee,
        mastery: None,
        proficient: true,
    });
    let attacks_per_action = collect_grants(build, comp)
        .into_iter()
        .filter_map(|(g, _)| match g {
            Grant::AttacksPerAction { count } => Some(count),
            _ => None,
        })
        .max()
        .unwrap_or(1);
    let always_prepared_spells: Vec<(Id, Id)> = class_feature_grants(build, comp)
        .into_iter()
        .filter_map(|(class_id, g)| match g {
            Grant::Spell {
                spell_id,
                always_prepared: true,
            } => Some((class_id, spell_id)),
            _ => None,
        })
        .collect();

    // -- 12-13. Modos de rolagem e d20 bonus --
    let mut roll_modes: BTreeMap<String, RollModeEntry> = BTreeMap::new();
    for cat in ["attack", "initiative"] {
        let mut entry = RollModeEntry::default();
        if let Some(adds) = agg.maxes.get(&format!("{cat}.all.adv")) {
            entry
                .advantage_sources
                .extend(adds.iter().map(|(_, s)| s.clone()));
        }
        entry.resolve();
        roll_modes.insert(cat.to_string(), entry);
    }
    // fontes textuais de vantagem/desvantagem vindas de Grant (ex.: attacked.adv não afeta o próprio personagem)
    for (key, _) in agg.grants.iter().map(|g| (g.clone(), ())) {
        if let Some(cat) = key
            .strip_suffix(".adv")
            .and_then(|k| k.strip_prefix("attack."))
        {
            roll_modes
                .entry("attack".to_string())
                .or_default()
                .advantage_sources
                .push(cat.to_string());
        }
        if let Some(cat) = key
            .strip_suffix(".dis")
            .and_then(|k| k.strip_prefix("attack."))
        {
            roll_modes
                .entry("attack".to_string())
                .or_default()
                .disadvantage_sources
                .push(cat.to_string());
        }
    }
    // condições que concedem adv/dis em attack.all (ex.: Envenenado) via changes já processados no agg.adds? Não:
    // alvos *.adv/*.dis usam Op::Grant, então ficam em agg.grants como string "attack.all.adv" etc.
    for g in &agg.grants {
        if g == "attack.all.dis" {
            roll_modes
                .entry("attack".to_string())
                .or_default()
                .disadvantage_sources
                .push("condição".to_string());
        }
        if g == "attack.all.adv" {
            roll_modes
                .entry("attack".to_string())
                .or_default()
                .advantage_sources
                .push("condição".to_string());
        }
    }
    for entry in roll_modes.values_mut() {
        entry.resolve();
    }

    let d20_bonus = agg.adds.get("d20.bonus").copied().unwrap_or(0);

    let mut flags = DamageFlags::default();
    for g in &agg.grants {
        if let Some(t) = g.strip_prefix("resist.") {
            flags.resist.insert(t.to_string());
        } else if let Some(t) = g.strip_prefix("immune.cond.") {
            let _ = t; // imunidade a condição, não a dano
        } else if let Some(t) = g.strip_prefix("immune.") {
            flags.immune.insert(t.to_string());
        } else if let Some(t) = g.strip_prefix("vuln.") {
            flags.vuln.insert(t.to_string());
        }
    }

    let total_weight_g_final = total_weight_g;

    CharacterSheet {
        id: String::new(),
        version: 0,
        campaign_id: None,
        build: build.clone(),
        state: state.clone(),
        abilities: abilities
            .iter()
            .map(|(k, (s, m))| {
                (
                    *k,
                    AbilityScore {
                        score: *s,
                        modifier: *m,
                    },
                )
            })
            .collect(),
        proficiency_bonus: prof,
        ac,
        ac_breakdown,
        hp_max,
        saves,
        skills,
        passive_perception,
        initiative,
        speed_dm,
        senses,
        languages,
        tools,
        carry_capacity_g,
        total_weight_g: total_weight_g_final,
        spellcasting,
        pact,
        resources,
        attacks,
        attacks_per_action,
        always_prepared_spells,
        roll_modes,
        dice_bonuses: agg.dice_adds,
        flags,
        d20_bonus,
        warnings,
    }
}
