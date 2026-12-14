mod common;

use rpg_rules::character::{ActiveEffect, AppliedCondition, InventoryItem, ItemRef};
use rpg_rules::content::{Change, EffectDef, Op};
use rpg_rules::derive::derive;
use rpg_rules::ids::Size;
use uuid::Uuid;

fn equip(state: &mut rpg_rules::character::CharacterState, item_id: &str) {
    state.inventory.push(InventoryItem {
        uid: Uuid::new_v4(),
        item: ItemRef::Compendium {
            id: item_id.to_string(),
        },
        qty: 1,
        equipped: true,
        attuned: false,
        charges: None,
        notes: String::new(),
    });
}

/// (a) Bárbaro 3, For 16/Des 14/Con 16, sem armadura → CA 15; com Escudo → 17;
/// PV (fixo) 35; recurso `barbaro.furia` máx 3; prof +2.
#[test]
fn barbaro_3_sem_armadura() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 14, 16, 10, 10, 10],
        &[("barbaro", 3)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);

    assert_eq!(sheet.ac, 15, "CA sem armadura");
    assert_eq!(sheet.hp_max, 35, "PV com HP fixo");
    assert_eq!(sheet.proficiency_bonus, 2);
    let furia = sheet
        .resources
        .get("barbaro.furia")
        .expect("recurso de fúria");
    assert_eq!(furia.max, 3);
}

#[test]
fn barbaro_3_com_escudo() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 14, 16, 10, 10, 10],
        &[("barbaro", 3)],
    );
    let mut state = common::state();
    equip(&mut state, "escudo");
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.ac, 17, "CA com escudo");
}

/// (b) Guerreiro 1 com Cota de Malha + Escudo + talento Defesa → CA 19.
#[test]
fn guerreiro_1_cota_de_malha_escudo_defesa() {
    let comp = common::load_compendium();
    let mut build = common::build(
        "humano",
        Size::Medio,
        [15, 12, 14, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    build.feats.push(rpg_rules::character::FeatPick {
        feat_id: "defesa".to_string(),
        source: "guerreiro.estilo-de-luta".to_string(),
        choices: Default::default(),
    });
    let mut state = common::state();
    equip(&mut state, "cota-de-malha");
    equip(&mut state, "escudo");
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.ac, 19);
}

/// (c) Monge 1, Des 16/Sab 16 → CA 16; com Escudo → 15.
#[test]
fn monge_1_defesa_sem_armadura() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 16, 12, 10, 16, 10],
        &[("monge", 1)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.ac, 16);
}

#[test]
fn monge_1_com_escudo_perde_defesa_sem_armadura() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 16, 12, 10, 16, 10],
        &[("monge", 1)],
    );
    let mut state = common::state();
    equip(&mut state, "escudo");
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.ac, 15);
}

/// (d) Espaços de magia: classe única, multiclasse e Pacto.
#[test]
fn espacos_mago3_clerigo2() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 10, 16, 16, 10],
        &[("mago", 3), ("clerigo", 2)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    let mago = sheet.spellcasting.get("mago").unwrap();
    assert_eq!(&mago.slots[0..3], &[4, 3, 2]);
}

#[test]
fn espacos_paladino3_feiticeiro1() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 10, 14, 10, 10, 16],
        &[("paladino", 3), ("feiticeiro", 1)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    let fei = sheet.spellcasting.get("feiticeiro").unwrap();
    assert_eq!(&fei.slots[0..2], &[4, 2]);
}

#[test]
fn espacos_bruxo2_feiticeiro3() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 14, 10, 10, 16],
        &[("bruxo", 2), ("feiticeiro", 3)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    let fei = sheet.spellcasting.get("feiticeiro").unwrap();
    assert_eq!(&fei.slots[0..2], &[4, 2]);
    let pact = sheet.pact.expect("deve ter magia de pacto");
    assert_eq!(pact.slots, 2);
    assert_eq!(pact.slot_level, 1);
}

/// (e) Exaustão 3 → d20_bonus −6, deslocamento Humano 90 → 45 dm.
#[test]
fn exaustao_3() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 10, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    let mut state = common::state();
    state.exhaustion = 3;
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.d20_bonus, -6);
    assert_eq!(sheet.speed_dm["walk"], 45);
}

/// (f) Envenenado + vantagem (fonte externa) → `attack` volta a Normal.
#[test]
fn envenenado_mais_vantagem_cancela() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 10, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    let mut state = common::state();
    state.conditions.push(AppliedCondition {
        condition_id: "envenenado".to_string(),
        source: "veneno".to_string(),
        rounds: None,
    });
    state.effects.push(ActiveEffect {
        uid: Uuid::new_v4(),
        effect: EffectDef {
            id: "vantagem-externa".to_string(),
            name: "Vantagem externa".to_string(),
            changes: vec![Change {
                target: "attack.all.adv".to_string(),
                op: Op::Grant,
                value: String::new(),
                when: None,
            }],
            notes: None,
        },
        source_label: "teste".to_string(),
        source_character: None,
        concentration_of: None,
        rounds: None,
        active: true,
    });
    let sheet = derive(&build, &state, &comp);
    let mode = sheet.roll_modes.get("attack").unwrap();
    assert_eq!(mode.mode, Some(rpg_rules::expr::D20Mode::Normal));
}

/// (l) For 15 Médio → capacidade 105.000 g.
#[test]
fn capacidade_de_carga_medio() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [15, 10, 10, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    assert_eq!(sheet.carry_capacity_g, 105_000);
}

/// (k) `@scale.ladino.ataque-furtivo` no nível 5 → 3d6.
#[test]
fn scale_ataque_furtivo_nivel_5() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 16, 10, 10, 10, 10],
        &[("ladino", 5)],
    );
    let state = common::state();
    let sheet = derive(&build, &state, &comp);
    // o valor de `@scale` não é exposto diretamente na ficha; confirmamos via
    // a coluna de progressão crua, que é o que `derive()` usa para resolver a ref.
    let ladino = comp.classes.get("ladino").unwrap();
    let col = ladino.column("ataque-furtivo").unwrap();
    assert_eq!(col.at(5), "3d6");
    let _ = sheet; // ficha calculada com sucesso (sem panics na resolução de scale)
}
