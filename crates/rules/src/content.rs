//! Contrato de tipos do conteúdo (JSON em `content/`). Sem IO — carregar e
//! agregar é responsabilidade de `rpg_content`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::expr::Formula;
use crate::ids::{Ability, DamageType, Id, Recovery, Size, Skill};

/// Markdown restrito + links `{{kind:id}}` / `{{kind:id|rótulo}}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, type = "string")]
pub struct RichText(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Add,
    Set,
    Max,
    Grant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum When {
    Unarmored,
    UnarmoredNoShield,
    ArmorWorn,
    StrengthAttack,
    MeleeAttack,
    RangedAttack,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Change {
    pub target: String,
    pub op: Op,
    pub value: String,
    #[serde(default)]
    pub when: Option<When>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EffectDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub changes: Vec<Change>,
    #[serde(default)]
    pub notes: Option<RichText>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResourceDef {
    pub id: Id,
    pub name: String,
    pub max: Formula,
    #[serde(default)]
    pub recovery: Recovery,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Grant {
    SaveProf {
        ability: Ability,
    },
    SkillProf {
        skill: Skill,
    },
    Expertise {
        skill: Skill,
    },
    WeaponProf {
        id: Id,
    },
    ArmorProf {
        id: Id,
    },
    ToolProf {
        id: Id,
    },
    Language {
        id: Id,
    },
    Resource {
        def: ResourceDef,
    },
    Passive {
        effect: EffectDef,
    },
    Toggle {
        effect: EffectDef,
        cost: Option<(Id, u32)>,
    },
    Spell {
        spell_id: Id,
        always_prepared: bool,
    },
    Speed {
        speed_kind: String,
        dm: i64,
    },
    Sense {
        id: Id,
        dm: i64,
    },
    Feat {
        id: Id,
    },
    AttacksPerAction {
        count: u8,
    },
    WeaponMasteryCount {
        formula: Formula,
    },
    UnarmoredStrikeDie {
        column: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OptionSource {
    Skills {
        skills: Vec<Skill>,
    },
    AnySkill,
    ExpertiseFromProficient,
    Ids {
        ids_kind: String,
        ids: Vec<Id>,
    },
    Spells {
        list_class: Id,
        max_level: u8,
        cantrips: bool,
    },
    Feats {
        category: String,
        max_level_prereq: Option<u8>,
    },
    AnyLanguage,
    Tools {
        ids: Vec<Id>,
    },
    Abilities {
        abilities: Vec<Ability>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChoiceDef {
    pub id: Id,
    pub label: String,
    pub count: Formula,
    pub options: OptionSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Feature {
    pub id: Id,
    pub name: String,
    pub level: u8,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub grants: Vec<Grant>,
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Int,
    Dice,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Column {
    pub key: String,
    pub label: String,
    pub kind: ColumnKind,
    pub values: Vec<String>,
}

impl Column {
    /// Valor bruto da coluna no nível dado (1-based).
    pub fn at(&self, level: u8) -> &str {
        self.values
            .get((level.max(1) - 1) as usize)
            .map(|s| s.as_str())
            .unwrap_or("0")
    }

    /// Valor inteiro (coluna `kind=int`): remove `+`, `—`/`-` vira 0.
    pub fn int_at(&self, level: u8) -> i64 {
        let raw = self.at(level).trim();
        if raw.is_empty() || raw == "—" || raw == "-" {
            return 0;
        }
        raw.trim_start_matches('+').parse().unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AbilityReq {
    AllOf(Vec<Ability>),
    AnyOf(Vec<Ability>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ItemQty {
    pub item_id: Id,
    pub qty: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StartingEquipment {
    #[serde(default)]
    pub a: Vec<ItemQty>,
    #[serde(default)]
    pub a_gold_pc: i64,
    #[serde(default)]
    pub b_gold_pc: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SpellcastingKind {
    Full,
    Half,
    Third,
    Pact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Spellcasting {
    pub ability: Ability,
    pub kind: SpellcastingKind,
    #[serde(default)]
    pub cantrips_col: Option<String>,
    #[serde(default)]
    pub prepared_col: Option<String>,
    #[serde(default)]
    pub slots_cols: Vec<String>,
    #[serde(default)]
    pub pact_slots_col: Option<String>,
    #[serde(default)]
    pub pact_level_col: Option<String>,
    #[serde(default)]
    pub spell_list: Vec<Id>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SubclassDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OptionDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub prereq_text: Option<String>,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub grants: Vec<Grant>,
    #[serde(default)]
    pub min_level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClassDef {
    pub id: Id,
    pub name: String,
    pub hit_die: u8,
    pub hp_fixed: u8,
    pub primary: AbilityReq,
    pub saves: [Ability; 2],
    pub skill_choice: ChoiceDef,
    #[serde(default)]
    pub weapon_profs: Vec<Grant>,
    #[serde(default)]
    pub armor_profs: Vec<Grant>,
    #[serde(default)]
    pub tool_grants: Vec<Grant>,
    #[serde(default)]
    pub tool_choices: Vec<ChoiceDef>,
    #[serde(default)]
    pub starting_equipment: StartingEquipment,
    #[serde(default)]
    pub multiclass_grants: Vec<Grant>,
    #[serde(default)]
    pub progression: Vec<Column>,
    #[serde(default)]
    pub features: Vec<Feature>,
    pub subclass_level: u8,
    #[serde(default)]
    pub subclasses: Vec<SubclassDef>,
    #[serde(default)]
    pub options: Vec<OptionDef>,
    #[serde(default)]
    pub spellcasting: Option<Spellcasting>,
}

impl ClassDef {
    pub fn column(&self, key: &str) -> Option<&Column> {
        self.progression.iter().find(|c| c.key == key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LineageDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub creature_type: String,
    pub sizes: Vec<Size>,
    pub speed_dm: i64,
    #[serde(default)]
    pub features: Vec<Feature>,
    #[serde(default)]
    pub lineages: Vec<LineageDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(untagged)]
pub enum ToolGrantOrChoice {
    Grant(Grant),
    Choice(ChoiceDef),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackgroundDef {
    pub id: Id,
    pub name: String,
    pub abilities: [Ability; 3],
    pub feat: Id,
    pub skills: [Skill; 2],
    pub tool: ToolGrantOrChoice,
    #[serde(default)]
    pub equipment_a: Vec<ItemQty>,
    #[serde(default)]
    pub a_gold_pc: i64,
    #[serde(default)]
    pub b_gold_pc: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum FeatCategory {
    Origin,
    General,
    FightingStyle,
    EpicBoon,
    /// Talentos de Marca Dracônica (Eberron, dnd2024.wikidot.com).
    Dragonmark,
    /// Talentos de Pacto Planar (dnd2024.wikidot.com).
    PlanarPact,
    /// Talentos de Dádiva Sombria (dnd2024.wikidot.com).
    DarkGift,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AbilityReqMin {
    #[serde(default)]
    pub reqs: Vec<(Ability, u8)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeatPrereq {
    #[serde(default)]
    pub min_level: Option<u8>,
    #[serde(default)]
    pub abilities: AbilityReqMin,
    #[serde(default)]
    pub feature: Option<Id>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeatDef {
    pub id: Id,
    pub name: String,
    pub category: FeatCategory,
    #[serde(default)]
    pub prereq: FeatPrereq,
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub grants: Vec<Grant>,
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CastingTimeKind {
    Action,
    Bonus,
    Reaction,
    Minutes,
    Hours,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CastingTime {
    pub text: String,
    pub kind: CastingTimeKind,
    #[serde(default)]
    pub amount: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellRange {
    pub text: String,
    #[serde(default)]
    pub dm: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MaterialComponent {
    pub text: String,
    #[serde(default)]
    pub cost_pc: Option<i64>,
    #[serde(default)]
    pub consumed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Components {
    #[serde(default)]
    pub v: bool,
    #[serde(default)]
    pub s: bool,
    #[serde(default)]
    pub m: Option<MaterialComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Duration {
    pub text: String,
    #[serde(default)]
    pub concentration: bool,
    #[serde(default)]
    pub rounds: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AttackRange {
    Melee,
    Ranged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellDamage {
    pub dice: Formula,
    pub dtype: DamageType,
    #[serde(default)]
    pub per_slot: Option<Formula>,
    #[serde(default)]
    pub cantrip_scaling: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellHeal {
    pub dice: Formula,
    #[serde(default)]
    pub per_slot: Option<Formula>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellDef {
    pub id: Id,
    pub name: String,
    pub level: u8,
    pub school: String,
    pub classes: Vec<Id>,
    pub casting_time: CastingTime,
    #[serde(default)]
    pub ritual: bool,
    pub range: SpellRange,
    #[serde(default)]
    pub components: Components,
    pub duration: Duration,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub higher_levels: Option<RichText>,
    #[serde(default)]
    pub cantrip_upgrade: Option<RichText>,
    #[serde(default)]
    pub attack: Option<AttackRange>,
    #[serde(default)]
    pub save: Option<Ability>,
    #[serde(default)]
    pub damage: Option<SpellDamage>,
    #[serde(default)]
    pub heal: Option<SpellHeal>,
    #[serde(default)]
    pub effect: Option<EffectDef>,
    pub page: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Weapon,
    Armor,
    Shield,
    Gear,
    Tool,
    Pack,
    Ammo,
    Focus,
    Magic,
    Mount,
    Vehicle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WeaponCategory {
    Simple,
    Martial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeaponProperty {
    pub id: Id,
    #[serde(default)]
    pub normal_dm: Option<u32>,
    #[serde(default)]
    pub long_dm: Option<u32>,
    #[serde(default)]
    pub versatile: Option<Formula>,
    #[serde(default)]
    pub ammo: Option<Id>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeaponDef {
    pub category: WeaponCategory,
    pub range: AttackRange,
    pub damage: Formula,
    pub dtype: DamageType,
    #[serde(default)]
    pub properties: Vec<WeaponProperty>,
    #[serde(default)]
    pub mastery: Option<Id>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ArmorCategory {
    Light,
    Medium,
    Heavy,
    Shield,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArmorDef {
    pub category: ArmorCategory,
    pub base_ac: i64,
    #[serde(default)]
    pub dex_cap: Option<i8>,
    #[serde(default)]
    pub str_req: Option<u8>,
    #[serde(default)]
    pub stealth_dis: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MagicRarity {
    Common,
    Uncommon,
    Rare,
    VeryRare,
    Legendary,
    Artifact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MagicItemDef {
    pub rarity: MagicRarity,
    #[serde(default)]
    pub attunement: bool,
    #[serde(default)]
    pub charges: Option<Formula>,
    #[serde(default)]
    pub ac_bonus: i64,
    #[serde(default)]
    pub attack_bonus: i64,
    #[serde(default)]
    pub effects: Vec<EffectDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ItemDef {
    pub id: Id,
    pub name: String,
    pub kind: ItemKind,
    pub weight_g: i64,
    pub cost_pc: i64,
    #[serde(default)]
    pub text: RichText,
    #[serde(default)]
    pub weapon: Option<WeaponDef>,
    #[serde(default)]
    pub armor: Option<ArmorDef>,
    #[serde(default)]
    pub pack_contents: Vec<ItemQty>,
    #[serde(default)]
    pub magic: Option<MagicItemDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NamedText {
    pub name: String,
    pub text: RichText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreatureAction {
    pub name: String,
    pub text: RichText,
    #[serde(default)]
    pub attack_bonus: Option<i8>,
    #[serde(default)]
    pub damage: Option<Formula>,
    #[serde(default)]
    pub dtype: Option<DamageType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreatureDef {
    pub id: Id,
    pub name: String,
    pub size: Size,
    pub ctype: String,
    pub ac: i64,
    pub hp_avg: i64,
    pub hp_dice: String,
    pub speed_text: String,
    pub abilities: [u8; 6],
    pub cr: String,
    #[serde(default)]
    pub saves_text: String,
    #[serde(default)]
    pub skills_text: String,
    #[serde(default)]
    pub senses_text: String,
    #[serde(default)]
    pub languages_text: String,
    #[serde(default)]
    pub traits: Vec<NamedText>,
    #[serde(default)]
    pub actions: Vec<CreatureAction>,
    pub page: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConditionDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub text: RichText,
    pub effect: EffectDef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GlossaryEntry {
    pub id: Id,
    pub term: String,
    #[serde(default)]
    pub tag: Option<String>,
    pub text: RichText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanguageDef {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub rare: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tables {
    pub xp: [u32; 20],
    /// `multiclass_slots[nível_conjurador-1][circulo-1]`.
    pub multiclass_slots: [[u8; 9]; 20],
}

/// Alvos válidos de `Change.target` (lista fechada; `validate()` rejeita o resto).
pub fn is_valid_target(target: &str) -> bool {
    let parts: Vec<&str> = target.split('.').collect();
    matches!(
        parts.as_slice(),
        ["ac", "base"]
            | ["ac", "bonus"]
            | ["abl", _, "score"]
            | ["abl", _, "max"]
            | ["save", _, "bonus" | "adv" | "dis"]
            | ["autofail", "save", _]
            | ["check", _, "bonus" | "adv" | "dis"]
            | ["skill", _, "bonus" | "adv" | "dis" | "prof" | "expert"]
            | ["attack", _, "bonus" | "adv" | "dis"]
            | ["attacked", "adv" | "dis"]
            | ["autocrit", "melee"]
            | ["damage", _, "bonus"]
            | ["crit", "range"]
            | ["d20", "bonus"]
            | ["initiative", "bonus" | "adv" | "dis"]
            | ["speed", _]
            | ["sense", _]
            | ["resist", _]
            | ["immune", _]
            | ["vuln", _]
            | ["immune", "cond", _]
            | ["cond", _]
            | ["incapacitated"]
            | ["hp", "max", "bonus"]
            | ["spell", "dc", "bonus"]
            | ["spell", "attack", "bonus"]
            | ["prof", _, _]
    )
}

/// Compêndio agregado: todo o conteúdo do livro, indexado por id.
///
/// Esta struct é pura (sem IO); `rpg_content` só acrescenta as funções de
/// carregamento (`embedded()`, `from_dir()`, hash) como funções livres, para
/// evitar uma dependência circular entre as duas crates.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Compendium {
    pub classes: BTreeMap<Id, ClassDef>,
    pub species: BTreeMap<Id, SpeciesDef>,
    pub backgrounds: BTreeMap<Id, BackgroundDef>,
    pub feats: BTreeMap<Id, FeatDef>,
    pub spells: BTreeMap<Id, SpellDef>,
    pub items: BTreeMap<Id, ItemDef>,
    pub creatures: BTreeMap<Id, CreatureDef>,
    pub conditions: BTreeMap<Id, ConditionDef>,
    pub glossary: BTreeMap<Id, GlossaryEntry>,
    pub languages: BTreeMap<Id, LanguageDef>,
    pub tables: Option<Tables>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{path}: {message}")]
pub struct ContentError {
    pub path: String,
    pub message: String,
}

fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

fn check_id(errors: &mut Vec<ContentError>, path: String, id: &str) {
    if !is_slug(id) {
        errors.push(ContentError {
            path,
            message: format!("id inválido (não é slug ASCII): '{id}'"),
        });
    }
}

impl Compendium {
    pub fn validate(&self) -> Vec<ContentError> {
        let mut errors = Vec::new();

        for (key, class) in &self.classes {
            if key != &class.id {
                errors.push(ContentError {
                    path: format!("classes/{key}"),
                    message: format!("chave '{key}' difere de id '{}'", class.id),
                });
            }
            check_id(&mut errors, format!("classes/{key}"), &class.id);
            for col in &class.progression {
                if col.values.len() != 20 {
                    errors.push(ContentError {
                        path: format!("classes/{key}.progression.{}", col.key),
                        message: format!(
                            "progressão deve ter 20 valores, tem {}",
                            col.values.len()
                        ),
                    });
                }
            }
            if let Some(sc) = &class.spellcasting {
                for sp in &sc.spell_list {
                    if !self.spells.contains_key(sp) {
                        errors.push(ContentError {
                            path: format!("classes/{key}.spellcasting.spell_list"),
                            message: format!("magia inexistente: '{sp}'"),
                        });
                    }
                }
            }
            for eq in &class.starting_equipment.a {
                if !self.items.contains_key(&eq.item_id) {
                    errors.push(ContentError {
                        path: format!("classes/{key}.starting_equipment.a"),
                        message: format!("item inexistente: '{}'", eq.item_id),
                    });
                }
            }
        }
        for (key, bg) in &self.backgrounds {
            check_id(&mut errors, format!("backgrounds/{key}"), &bg.id);
            if !self.feats.contains_key(&bg.feat) {
                errors.push(ContentError {
                    path: format!("backgrounds/{key}.feat"),
                    message: format!("talento inexistente: '{}'", bg.feat),
                });
            }
            for eq in &bg.equipment_a {
                if !self.items.contains_key(&eq.item_id) {
                    errors.push(ContentError {
                        path: format!("backgrounds/{key}.equipment_a"),
                        message: format!("item inexistente: '{}'", eq.item_id),
                    });
                }
            }
        }
        for (key, spell) in &self.spells {
            check_id(&mut errors, format!("spells/{key}"), &spell.id);
            for c in &spell.classes {
                if !self.classes.contains_key(c) {
                    errors.push(ContentError {
                        path: format!("spells/{key}.classes"),
                        message: format!("classe inexistente: '{c}'"),
                    });
                }
            }
        }
        for (key, item) in &self.items {
            check_id(&mut errors, format!("items/{key}"), &item.id);
            for pc in &item.pack_contents {
                if !self.items.contains_key(&pc.item_id) {
                    errors.push(ContentError {
                        path: format!("items/{key}.pack_contents"),
                        message: format!("item inexistente: '{}'", pc.item_id),
                    });
                }
            }
        }
        for (key, cond) in &self.conditions {
            check_id(&mut errors, format!("conditions/{key}"), &cond.id);
        }

        let check_grants = |errors: &mut Vec<ContentError>, path: String, grants: &[Grant]| {
            for g in grants {
                if let Grant::Spell { spell_id, .. } = g
                    && !self.spells.contains_key(spell_id)
                {
                    errors.push(ContentError {
                        path: path.clone(),
                        message: format!("magia inexistente: '{spell_id}'"),
                    });
                }
            }
        };
        let check_features = |errors: &mut Vec<ContentError>, path: &str, features: &[Feature]| {
            for f in features {
                check_grants(errors, format!("{path}/{}.grants", f.id), &f.grants);
            }
        };
        for (key, class) in &self.classes {
            check_features(&mut errors, &format!("classes/{key}"), &class.features);
            for sc in &class.subclasses {
                check_features(
                    &mut errors,
                    &format!("classes/{key}.subclasses/{}", sc.id),
                    &sc.features,
                );
            }
            for opt in &class.options {
                check_grants(
                    &mut errors,
                    format!("classes/{key}.options/{}.grants", opt.id),
                    &opt.grants,
                );
            }
        }
        for (key, species) in &self.species {
            check_features(&mut errors, &format!("species/{key}"), &species.features);
            for lin in &species.lineages {
                check_features(
                    &mut errors,
                    &format!("species/{key}.lineages/{}", lin.id),
                    &lin.features,
                );
            }
        }
        for (key, feat) in &self.feats {
            check_grants(&mut errors, format!("feats/{key}.grants"), &feat.grants);
        }

        errors
    }
}
