//! Testes de integração do compêndio real em `content/`: validação de
//! referências e contagens/amostras conferidas contra `docs/regras/**`.

use std::path::Path;

fn load() -> rpg_rules::content::Compendium {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    rpg_content::from_dir(&path).expect("content/ deve carregar")
}

#[test]
fn validate_sem_erros() {
    let comp = load();
    let errors = comp.validate();
    assert!(errors.is_empty(), "erros de validação: {errors:#?}");
}

#[test]
fn contagens() {
    let comp = load();
    assert_eq!(comp.classes.len(), 12, "classes");
    assert_eq!(comp.species.len(), 10, "espécies");
    assert_eq!(comp.backgrounds.len(), 16, "antecedentes");
    assert_eq!(comp.feats.len(), 75, "talentos");
    assert_eq!(comp.conditions.len(), 15, "condições");

    let subclasses: usize = comp.classes.values().map(|c| c.subclasses.len()).sum();
    assert_eq!(subclasses, 48, "subclasses (4 por classe x 12 classes)");

    let weapons = comp
        .items
        .values()
        .filter(|i| matches!(i.kind, rpg_rules::content::ItemKind::Weapon))
        .count();
    assert_eq!(weapons, 38, "armas");

    let armors = comp
        .items
        .values()
        .filter(|i| {
            matches!(
                i.kind,
                rpg_rules::content::ItemKind::Armor | rpg_rules::content::ItemKind::Shield
            )
        })
        .count();
    // `docs/regras/equipamento.md` lista 12 armaduras + 1 escudo = 13 (o plano
    // original estimava 15 antes do conteúdo real ser extraído).
    assert_eq!(armors, 13, "armaduras + escudo");

    // Magias: o PHB 2024 pt-BR tem 391 magias (390 do catálogo verificado +
    // Animar Mortos, confirmada no texto e no índice do livro mas ausente do
    // catálogo resumido em docs/regras/magias/catalogo.md).
    assert_eq!(comp.spells.len(), 391, "magias");
    let mut by_level: std::collections::BTreeMap<u8, usize> = Default::default();
    for spell in comp.spells.values() {
        *by_level.entry(spell.level).or_insert(0) += 1;
    }
    let expected: [(u8, usize); 10] = [
        (0, 34),
        (1, 64),
        (2, 63),
        (3, 52),
        (4, 41),
        (5, 48),
        (6, 34),
        (7, 21),
        (8, 18),
        (9, 16),
    ];
    for (level, count) in expected {
        assert_eq!(
            by_level.get(&level).copied().unwrap_or(0),
            count,
            "magias de círculo {level}"
        );
    }
}

#[test]
fn amostra_bola_de_fogo() {
    let comp = load();
    let spell = comp
        .spells
        .values()
        .find(|s| s.name == "Bola de Fogo")
        .expect("Bola de Fogo deve existir");
    assert_eq!(spell.level, 3);
    assert_eq!(spell.school, "Evocação");
    assert_eq!(spell.save, Some(rpg_rules::ids::Ability::Des));
    let dmg = spell.damage.as_ref().expect("dano");
    assert_eq!(dmg.dice.0, "8d6");
    assert_eq!(dmg.dtype, rpg_rules::ids::DamageType::Igneo);
    assert_eq!(dmg.per_slot.as_ref().map(|f| f.0.as_str()), Some("1d6"));
}

#[test]
fn amostra_acudir_os_moribundos() {
    let comp = load();
    let spell = comp
        .spells
        .values()
        .find(|s| s.name == "Acudir os Moribundos")
        .expect("Acudir os Moribundos deve existir");
    assert_eq!(spell.level, 0, "truque");
    assert_eq!(spell.school, "Necromancia");
    assert!(spell.classes.contains(&"clerigo".to_string()));
    assert!(spell.classes.contains(&"druida".to_string()));
    assert_eq!(spell.range.dm, Some(45));
}

#[test]
fn amostra_barbaro_nivel_3() {
    let comp = load();
    let barbaro = comp.classes.get("barbaro").expect("bárbaro deve existir");
    let furias = barbaro.column("furias").expect("coluna furias");
    assert_eq!(furias.at(3), "3");
    let dano = barbaro
        .column("dano-da-furia")
        .expect("coluna dano-da-furia");
    assert_eq!(dano.at(3), "+2");
}
