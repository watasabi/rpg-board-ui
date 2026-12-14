//! Helpers compartilhados pelos testes de integração de `rpg_rules`.
//! Compilado separadamente por binário de teste; nem toda função é usada em todos.
#![allow(dead_code)]

use std::path::Path;

use rpg_rules::character::{
    AbilityMethod, BackgroundChoice, CharacterBuild, CharacterState, ClassEntry, HpChoice,
    SpeciesChoice,
};
use rpg_rules::content::Compendium;
use rpg_rules::ids::Size;

pub fn load_compendium() -> Compendium {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    rpg_content::from_dir(&path).expect("fixture de testes deve carregar")
}

/// `scores` segue a ordem de `Ability::ALL`: [For, Des, Con, Int, Sab, Car].
pub fn build(species: &str, size: Size, scores: [u8; 6], classes: &[(&str, u8)]) -> CharacterBuild {
    CharacterBuild {
        schema_version: 1,
        name: "Personagem de Teste".to_string(),
        alignment: None,
        appearance: String::new(),
        notes: String::new(),
        species: SpeciesChoice {
            id: species.to_string(),
            lineage: None,
            size,
        },
        background: BackgroundChoice::default(),
        ability_method: AbilityMethod::Manual,
        base_scores: scores,
        classes: classes
            .iter()
            .map(|(id, level)| ClassEntry {
                class_id: id.to_string(),
                level: *level,
                subclass_id: None,
                hp: vec![HpChoice::Fixed; level.saturating_sub(1) as usize],
            })
            .collect(),
        choices: Default::default(),
        feats: vec![],
        spells: vec![],
        starting_equipment: Default::default(),
        weapon_masteries: vec![],
    }
}

pub fn state() -> CharacterState {
    CharacterState::new(0)
}
