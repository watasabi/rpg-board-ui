//! `rpg_rules` — domínio puro do D&D 2024: tipos de conteúdo, ficha de
//! personagem, motor de derivados, efeitos, dados e ações. Sem IO.

pub mod actions;
pub mod character;
pub mod content;
pub mod derive;
pub mod expr;
pub mod ids;
pub mod validate;

pub use character::{CharacterBuild, CharacterState};
pub use content::Compendium;
pub use derive::{CharacterSheet, CharacterSummary};
pub use ids::{Ability, DamageType, Id, Size, Skill};
