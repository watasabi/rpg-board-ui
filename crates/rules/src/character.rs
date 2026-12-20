//! Estado do personagem: `CharacterBuild` (estático) + `CharacterState` (dinâmico).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::content::EffectDef;
use crate::ids::{Ability, Id, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum AbilityMethod {
    Standard,
    PointBuy,
    Rolled,
    Manual,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentChoice {
    #[default]
    A,
    B,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HpChoice {
    Fixed,
    RollPending,
    Rolled { value: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClassEntry {
    pub class_id: Id,
    pub level: u8,
    #[serde(default)]
    pub subclass_id: Option<Id>,
    /// `hp[i]` vale para o nível `i+2` desta classe (o nível 1 usa `hit_die + mod Con`).
    #[serde(default)]
    pub hp: Vec<HpChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpeciesChoice {
    pub id: Id,
    #[serde(default)]
    pub lineage: Option<Id>,
    pub size: Size,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackgroundChoice {
    pub id: Id,
    #[serde(default)]
    pub bonuses: BTreeMap<Ability, i8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeatPick {
    pub feat_id: Id,
    pub source: String,
    #[serde(default)]
    pub choices: BTreeMap<Id, Vec<Id>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpellPick {
    pub spell_id: Id,
    pub class_id: Id,
    pub prepared: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StartingEquipmentChoice {
    pub class: EquipmentChoice,
    pub background: EquipmentChoice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CharacterBuild {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub alignment: Option<Id>,
    #[serde(default)]
    pub appearance: String,
    #[serde(default)]
    pub notes: String,
    pub species: SpeciesChoice,
    pub background: BackgroundChoice,
    pub ability_method: AbilityMethod,
    pub base_scores: [u8; 6],
    pub classes: Vec<ClassEntry>,
    #[serde(default)]
    pub choices: BTreeMap<Id, Vec<Id>>,
    #[serde(default)]
    pub feats: Vec<FeatPick>,
    #[serde(default)]
    pub spells: Vec<SpellPick>,
    #[serde(default)]
    pub starting_equipment: StartingEquipmentChoice,
    #[serde(default)]
    pub weapon_masteries: Vec<Id>,
}

impl CharacterBuild {
    pub fn total_level(&self) -> u32 {
        self.classes.iter().map(|c| c.level as u32).sum()
    }

    /// `base_scores` ordenados pela mesma ordem de `Ability::ALL`. Assume que
    /// o chamador já atribuiu cada valor ao atributo correto via índice.
    pub fn base_score(&self, ability: Ability) -> u8 {
        let idx = Ability::ALL.iter().position(|&a| a == ability).unwrap();
        self.base_scores[idx]
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeathSaves {
    pub successes: u8,
    pub failures: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppliedCondition {
    pub condition_id: Id,
    pub source: String,
    #[serde(default)]
    pub rounds: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActiveEffect {
    pub uid: Uuid,
    pub effect: EffectDef,
    pub source_label: String,
    #[serde(default)]
    pub source_character: Option<Uuid>,
    #[serde(default)]
    pub concentration_of: Option<(Uuid, Id)>,
    #[serde(default)]
    pub rounds: Option<u32>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Concentration {
    pub spell_id: Id,
    pub slot: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ItemRef {
    Compendium {
        id: Id,
    },
    Custom {
        name: String,
        weight_g: i64,
        cost_pc: i64,
        text: String,
        #[serde(default)]
        ac_bonus: i64,
        #[serde(default)]
        attack_bonus: i64,
        #[serde(default)]
        attunement: bool,
        #[serde(default)]
        max_charges: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InventoryItem {
    pub uid: Uuid,
    pub item: ItemRef,
    pub qty: u32,
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub attuned: bool,
    #[serde(default)]
    pub charges: Option<u32>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Currency {
    pub pc: i64,
    pub pp: i64,
    pub pe: i64,
    pub po: i64,
    pub pl: i64,
}

impl Currency {
    /// Valor total em PC (PP=10, PE=50, PO=100, PL=1000).
    pub fn total_pc(&self) -> i64 {
        self.pc + self.pp * 10 + self.pe * 50 + self.po * 100 + self.pl * 1000
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TurnState {
    #[serde(default)]
    pub action: bool,
    #[serde(default)]
    pub bonus: bool,
    #[serde(default)]
    pub reaction: bool,
    #[serde(default)]
    pub movement_used_dm: u32,
}

/// Entrada de diário do personagem: anotações datadas e separadas (sessões, eventos),
/// diferente de `CharacterBuild::notes` (um bloco de texto livre só).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JournalEntry {
    pub uid: Uuid,
    pub title: String,
    pub text: String,
    /// Data/hora em ISO 8601, preenchida pelo cliente no momento de criar a entrada.
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CharacterState {
    pub hp_current: i64,
    #[serde(default)]
    pub hp_temp: i64,
    #[serde(default)]
    pub hp_max_reduction: i64,
    #[serde(default)]
    pub hit_dice_spent: BTreeMap<u8, u8>,
    #[serde(default)]
    pub death_saves: DeathSaves,
    #[serde(default)]
    pub stable: bool,
    #[serde(default)]
    pub dead: bool,
    #[serde(default)]
    pub exhaustion: u8,
    #[serde(default)]
    pub conditions: Vec<AppliedCondition>,
    #[serde(default)]
    pub effects: Vec<ActiveEffect>,
    #[serde(default)]
    pub concentration: Option<Concentration>,
    #[serde(default)]
    pub slots_spent: [u8; 9],
    #[serde(default)]
    pub pact_slots_spent: u8,
    #[serde(default)]
    pub resources_used: BTreeMap<Id, u32>,
    #[serde(default)]
    pub inspiration: bool,
    #[serde(default)]
    pub inventory: Vec<InventoryItem>,
    #[serde(default)]
    pub currency: Currency,
    #[serde(default)]
    pub turn: TurnState,
    #[serde(default)]
    pub journal: Vec<JournalEntry>,
}

/// Idioma que todo personagem sabe.
pub const COMMON_LANGUAGE: &str = "comum";
/// Chave em `CharacterBuild::choices` dos idiomas escolhidos na criação, além do Comum.
pub const LANGUAGES_CHOICE: &str = "idiomas";
pub const LANGUAGES_COUNT: usize = 2;

impl CharacterState {
    pub fn new(hp_max: i64) -> Self {
        CharacterState {
            hp_current: hp_max,
            hp_temp: 0,
            hp_max_reduction: 0,
            hit_dice_spent: BTreeMap::new(),
            death_saves: DeathSaves::default(),
            stable: false,
            dead: false,
            exhaustion: 0,
            conditions: Vec::new(),
            effects: Vec::new(),
            concentration: None,
            slots_spent: [0; 9],
            pact_slots_spent: 0,
            resources_used: BTreeMap::new(),
            inspiration: false,
            inventory: Vec::new(),
            currency: Currency::default(),
            turn: TurnState::default(),
            journal: Vec::new(),
        }
    }
}
