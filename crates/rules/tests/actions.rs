mod common;

use rpg_rules::actions::{
    CharacterAction, apply_action, apply_damage, apply_death_save, apply_heal, long_rest,
    short_rest,
};
use rpg_rules::character::ActiveEffect;
use rpg_rules::content::{Change, EffectDef, Op};
use rpg_rules::derive::derive;
use rpg_rules::ids::{DamageType, Size};
use uuid::Uuid;

struct NullRng;
impl rpg_rules::expr::RngCore for NullRng {
    fn gen_die(&mut self, _sides: u32) -> u32 {
        4
    }
}

/// (g) Fúria ativa + 10 Cortante + 3 PV temporários → perde 3 temporários e 2 PV.
#[test]
fn fury_resist_halves_damage_then_consumes_temp_then_hp() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 14, 16, 10, 10, 10],
        &[("barbaro", 3)],
    );
    let mut state = common::state();
    state.hp_current = 35;
    state.hp_temp = 3;
    state.effects.push(ActiveEffect {
        uid: Uuid::new_v4(),
        effect: EffectDef {
            id: "furia".to_string(),
            name: "Fúria".to_string(),
            changes: vec![
                Change {
                    target: "resist.cortante".to_string(),
                    op: Op::Grant,
                    value: String::new(),
                    when: None,
                },
                Change {
                    target: "resist.contundente".to_string(),
                    op: Op::Grant,
                    value: String::new(),
                    when: None,
                },
                Change {
                    target: "resist.perfurante".to_string(),
                    op: Op::Grant,
                    value: String::new(),
                    when: None,
                },
            ],
            notes: None,
        },
        source_label: "Fúria".to_string(),
        source_character: None,
        concentration_of: None,
        rounds: None,
        active: true,
    });
    let sheet = derive(&build, &state, &comp);
    assert!(sheet.flags.resist.contains("cortante"));

    apply_damage(
        &mut state,
        &sheet,
        10,
        Some(DamageType::Cortante),
        false,
        None,
    );
    assert_eq!(state.hp_temp, 0, "PV temporário todo consumido");
    assert_eq!(state.hp_current, 35 - 2, "resto do dano (2) aplicado ao PV");
}

/// (h) dano 25 com concentração → CD 12; dano 70 → CD 30.
#[test]
fn concentration_check_dc() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 16, 10, 10, 10],
        &[("guerreiro", 3)],
    );
    let mut state = common::state();
    state.hp_current = 50;
    state.concentration = Some(rpg_rules::character::Concentration {
        spell_id: "bencao".to_string(),
        slot: 1,
    });
    let sheet = derive(&build, &state, &comp);

    let log = apply_damage(&mut state, &sheet, 25, None, false, None);
    let dc = log.iter().find_map(|e| match e {
        rpg_rules::actions::LogEntry::ConcentrationCheck { dc } => Some(*dc),
        _ => None,
    });
    assert_eq!(dc, Some(12));

    state.hp_current = 50;
    let log = apply_damage(&mut state, &sheet, 70, None, false, None);
    let dc = log.iter().find_map(|e| match e {
        rpg_rules::actions::LogEntry::ConcentrationCheck { dc } => Some(*dc),
        _ => None,
    });
    assert_eq!(dc, Some(30));
}

/// (i) salvaguarda contra morte com 20 natural → PV 1, contadores zerados.
#[test]
fn death_save_nat20() {
    let mut state = common::state();
    state.hp_current = 0;
    state.death_saves.successes = 1;
    state.death_saves.failures = 2;
    apply_death_save(&mut state, 20);
    assert_eq!(state.hp_current, 1);
    assert_eq!(state.death_saves.successes, 0);
    assert_eq!(state.death_saves.failures, 0);
}

/// (j) Descanso Longo zera espaços, recupera todos os Dados de Vida, Exaustão −1;
/// Descanso Curto devolve 1 Fúria.
#[test]
fn long_rest_and_short_rest_recovery() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 14, 16, 10, 10, 10],
        &[("barbaro", 3)],
    );
    let mut state = common::state();
    state.resources_used.insert("barbaro.furia".to_string(), 3);
    state.hit_dice_spent.insert(12, 2);
    state.slots_spent[0] = 2;
    state.exhaustion = 2;
    state.hp_max_reduction = 5;

    let mut rng = NullRng;
    let sheet = derive(&build, &state, &comp);
    short_rest(&mut state, &sheet, &comp, &build, 3, &[12], &mut rng);
    assert_eq!(
        *state.resources_used.get("barbaro.furia").unwrap(),
        2,
        "1 Fúria recuperada no descanso curto"
    );

    let sheet = derive(&build, &state, &comp);
    long_rest(&mut state, &sheet, &comp, &build);
    assert!(
        state.hit_dice_spent.is_empty(),
        "todos os Dados de Vida recuperados"
    );
    assert_eq!(state.slots_spent, [0; 9], "espaços zerados");
    assert_eq!(state.exhaustion, 1, "Exaustão -1");
    assert_eq!(state.hp_max_reduction, 0);
    assert_eq!(*state.resources_used.get("barbaro.furia").unwrap(), 0);
}

/// Histórico de combate: `LogEntry::Damage`/`Heal` levam a origem (arma/magia) e o PV/status
/// resultante, para a mesa mostrar "sofreu X de Y (com Z) — W/V PV".
#[test]
fn damage_and_heal_log_source_and_resulting_hp() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [16, 14, 16, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    let mut state = common::state();
    state.hp_current = 12;
    let sheet = derive(&build, &state, &comp);

    let log = apply_damage(
        &mut state,
        &sheet,
        5,
        Some(DamageType::Cortante),
        false,
        Some("Espada Longa".to_string()),
    );
    let dmg = log
        .iter()
        .find_map(|e| match e {
            rpg_rules::actions::LogEntry::Damage {
                source,
                hp_after,
                hp_max,
                dead,
                ..
            } => Some((source.clone(), *hp_after, *hp_max, *dead)),
            _ => None,
        })
        .expect("entrada de dano no log");
    assert_eq!(dmg.0, Some("Espada Longa".to_string()));
    assert_eq!(dmg.1, 7, "12 - 5 = 7 PV restantes");
    assert!(dmg.2 > 0);
    assert!(!dmg.3);

    let log = apply_heal(&mut state, &sheet, 3, Some("Curar Ferimentos".to_string()));
    let heal = log
        .iter()
        .find_map(|e| match e {
            rpg_rules::actions::LogEntry::Heal {
                source, hp_after, ..
            } => Some((source.clone(), *hp_after)),
            _ => None,
        })
        .expect("entrada de cura no log");
    assert_eq!(heal.0, Some("Curar Ferimentos".to_string()));
    assert_eq!(heal.1, 10, "7 + 3 = 10 PV");
}

/// Entrada de diário: criar guarda título/texto/data e gera um uid novo; remover por uid
/// tira só a entrada certa, mantendo as outras.
#[test]
fn journal_add_and_remove_entry() {
    let comp = common::load_compendium();
    let build = common::build(
        "humano",
        Size::Medio,
        [10, 10, 10, 10, 10, 10],
        &[("guerreiro", 1)],
    );
    let mut state = common::state();
    let sheet = derive(&build, &state, &comp);
    let mut rng = NullRng;

    apply_action(
        &mut state,
        &sheet,
        &comp,
        &build,
        CharacterAction::AddJournalEntry {
            title: "Sessão 1".to_string(),
            text: "Chegamos à vila.".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
        },
        &mut rng,
    );
    apply_action(
        &mut state,
        &sheet,
        &comp,
        &build,
        CharacterAction::AddJournalEntry {
            title: "Sessão 2".to_string(),
            text: "Derrotamos o lobo.".to_string(),
            created_at: "2024-01-08T00:00:00Z".to_string(),
        },
        &mut rng,
    );
    assert_eq!(state.journal.len(), 2);
    assert_eq!(state.journal[0].title, "Sessão 1");
    assert_ne!(
        state.journal[0].uid, state.journal[1].uid,
        "cada entrada tem um uid próprio"
    );

    let keep = state.journal[1].uid;
    let remove = state.journal[0].uid;
    apply_action(
        &mut state,
        &sheet,
        &comp,
        &build,
        CharacterAction::RemoveJournalEntry { uid: remove },
        &mut rng,
    );
    assert_eq!(state.journal.len(), 1);
    assert_eq!(state.journal[0].uid, keep);
}
