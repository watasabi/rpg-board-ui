//! Testes de integração do compêndio real em `content/`: validação de
//! referências e contagens/amostras conferidas contra `docs/regras/**`.

use std::path::Path;

use rpg_rules::character::{
    AbilityMethod, BackgroundChoice, CharacterBuild, CharacterState, ClassEntry, FeatPick,
    HpChoice, SpeciesChoice,
};
use rpg_rules::derive::derive;
use rpg_rules::ids::{Ability, Size, Skill};

fn load() -> rpg_rules::content::Compendium {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    rpg_content::from_dir(&path).expect("content/ deve carregar")
}

/// Build mínimo com uma única classe (e subclasse opcional), atributos manuais.
fn build(species: &str, classes: &[(&str, u8, Option<&str>)]) -> CharacterBuild {
    CharacterBuild {
        schema_version: 1,
        name: "Personagem de Teste".to_string(),
        alignment: None,
        appearance: String::new(),
        notes: String::new(),
        species: SpeciesChoice {
            id: species.to_string(),
            lineage: None,
            size: Size::Medio,
        },
        background: BackgroundChoice::default(),
        ability_method: AbilityMethod::Manual,
        base_scores: [14, 14, 14, 10, 10, 10],
        classes: classes
            .iter()
            .map(|(id, level, subclass_id)| ClassEntry {
                class_id: id.to_string(),
                level: *level,
                subclass_id: subclass_id.map(|s| s.to_string()),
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

#[test]
fn validate_sem_erros() {
    let comp = load();
    let errors = comp.validate();
    assert!(errors.is_empty(), "erros de validação: {errors:#?}");
}

#[test]
fn contagens() {
    let comp = load();
    assert_eq!(
        comp.classes.len(),
        13,
        "classes (12 do PHB + Artífice, de dnd2024.wikidot.com)"
    );
    assert_eq!(
        comp.species.len(),
        37,
        "espécies (10 do PHB + 11 de D&D: World of Warcraft + 16 de Eberron/Ravenloft/Lorwyn/Exótico, \
         de dnd2024.wikidot.com: Changeling, Kalashtar, Khoravar, Shifter, Warforged, Boggart, Fada, \
         Flamekin, Changeling de Lorwyn, Rimekin, Dhampir, Hexblood, Lupin, Reborn, Bariaur, Duskling)"
    );
    assert_eq!(comp.backgrounds.len(), 16, "antecedentes");
    assert_eq!(
        comp.feats.len(),
        218,
        "talentos (75 do PHB + 3 de D&D: World of Warcraft + 140 de Eberron/Faerûn/Ravenloft/Arcana \
         Unleashed/Exótico, de dnd2024.wikidot.com: inclui as 3 categorias novas Marca Dracônica, \
         Pacto Planar e Dádiva Sombria)"
    );
    assert_eq!(comp.conditions.len(), 15, "condições");

    let subclasses: usize = comp.classes.values().map(|c| c.subclasses.len()).sum();
    assert_eq!(
        subclasses, 87,
        "subclasses (4 por classe x 12 classes do PHB + Juramento da Lâmina de Ébano do Paladino e \
         Caçador de Demônios do Guardião, de D&D: World of Warcraft + as 6 subclasses do Artífice e \
         mais ~2-5 subclasses por classe existente, extraídas de dnd2024.wikidot.com)"
    );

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
    // catálogo resumido em docs/regras/magias/catalogo.md), mais 41 magias
    // novas de D&D: World of Warcraft (Cavaleiro da Morte, Caçador de
    // Demônios, Evocador, Nightborne/Elfo do Vazio).
    assert_eq!(comp.spells.len(), 534, "magias");
    let mut by_level: std::collections::BTreeMap<u8, usize> = Default::default();
    for spell in comp.spells.values() {
        *by_level.entry(spell.level).or_insert(0) += 1;
    }
    let expected: [(u8, usize); 10] = [
        (0, 36),
        (1, 90),
        (2, 87),
        (3, 76),
        (4, 61),
        (5, 65),
        (6, 41),
        (7, 29),
        (8, 25),
        (9, 24),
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

/// Clérigo do Domínio da Vida nível 3 tem Auxílio, Bênção, Curar Ferimentos e
/// Restauração Menor sempre preparadas, sem o jogador escolher (`always_prepared`).
#[test]
fn clerigo_dominio_da_vida_magias_sempre_preparadas() {
    let comp = load();
    let b = build("humano", &[("clerigo", 3, Some("clerigo.vida"))]);
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    let ids: Vec<&str> = sheet
        .always_prepared_spells
        .iter()
        .filter(|(class_id, _)| class_id == "clerigo")
        .map(|(_, spell_id)| spell_id.as_str())
        .collect();
    for expected in ["auxilio", "bencao", "curar-ferimentos", "restauracao-menor"] {
        assert!(
            ids.contains(&expected),
            "esperava {expected} sempre preparada, tinha {ids:?}"
        );
    }
}

/// Ataque Desarmado do Monge usa o dado de Artes Marciais (1d6 no nível 1),
/// não o `1 + mod For` genérico das outras classes.
#[test]
fn monge_ataque_desarmado_usa_dado_de_artes_marciais() {
    let comp = load();
    let b = build("humano", &[("monge", 1, None)]);
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    let desarmado = sheet
        .attacks
        .iter()
        .find(|a| a.id == "desarmado")
        .expect("ataque desarmado deve existir");
    assert!(
        desarmado.damage_formula.starts_with("1d6"),
        "esperava dado de artes marciais 1d6, teve {}",
        desarmado.damage_formula
    );
}

/// Dracthyr (raça nova de D&D: World of Warcraft, ch. 2): o recurso de Voo Dracthyr (nível 5)
/// aparece na ficha com 1 uso.
#[test]
fn amostra_dracthyr() {
    let comp = load();
    let b = build("dracthyr", &[("guerreiro", 5, None)]);
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    let voo = sheet
        .resources
        .get("dracthyr.voo-dracthyr")
        .expect("recurso Voo Dracthyr deveria existir na ficha");
    assert_eq!(voo.max, 1);
}

/// `Grant::Sense` precisa aparecer em `CharacterSheet.senses` (Visão no Escuro do Draconato,
/// por exemplo) — bug corrigido: antes era descartado silenciosamente no `derive()`.
#[test]
fn grant_sense_aparece_na_ficha() {
    let comp = load();
    let b = build("draconato", &[("guerreiro", 1, None)]);
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    assert_eq!(
        sheet.senses.get("visao-no-escuro").copied(),
        Some(180),
        "Visão no Escuro do Draconato (18 m) deveria aparecer em `senses`"
    );
}

/// Característica de espécie com `level` acima do nível atual do personagem não pode conceder
/// nada ainda — bug corrigido: antes o nível da característica de espécie/linhagem nunca era
/// comparado ao nível do personagem (só characters de classe faziam essa checagem).
#[test]
fn caracteristica_de_especie_respeita_o_nivel() {
    let comp = load();

    let b1 = build("draconato", &[("guerreiro", 1, None)]);
    let sheet1 = derive(&b1, &CharacterState::new(0), &comp);
    assert!(
        !sheet1.resources.contains_key("draconato.voo-draconico"),
        "Voo Dracônico é nível 5: não deveria existir ainda no nível 1"
    );

    let b5 = build("draconato", &[("guerreiro", 5, None)]);
    let sheet5 = derive(&b5, &CharacterState::new(0), &comp);
    assert!(
        sheet5.resources.contains_key("draconato.voo-draconico"),
        "Voo Dracônico deveria existir no nível 5"
    );
}

/// A escolha de perícias da classe (`skill_choice`, guardada em `build.choices`) precisa virar
/// proficiência de verdade na ficha — não só ficar validada e ignorada no cálculo.
#[test]
fn escolha_de_pericia_da_classe_concede_proficiencia() {
    let comp = load();
    let mut b = build("humano", &[("guerreiro", 1, None)]);
    b.choices.insert(
        "guerreiro.pericias".to_string(),
        vec!["atletismo".to_string(), "percepcao".to_string()],
    );
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    assert!(
        sheet.skills[&Skill::Atletismo].proficient,
        "Atletismo deveria estar marcada como proficiente"
    );
    assert!(
        sheet.skills[&Skill::Percepcao].proficient,
        "Percepção deveria estar marcada como proficiente"
    );
    assert!(
        !sheet.skills[&Skill::Historia].proficient,
        "Perícia não escolhida não deveria virar proficiência"
    );
}

/// O talento Aumento no Valor de Atributo (escolhido na característica de nível 4) precisa
/// somar no atributo final da ficha, inclusive quando as 2 escolhas caem no mesmo atributo
/// (+2 num só, em vez de +1 em dois diferentes).
#[test]
fn aumento_no_valor_de_atributo_soma_no_atributo_final() {
    let comp = load();
    let mut b = build("humano", &[("guerreiro", 4, None)]);
    b.choices.insert(
        "guerreiro.aumento-de-atributo-4".to_string(),
        vec!["aumento-no-valor-de-atributo".to_string()],
    );
    b.feats.push(FeatPick {
        feat_id: "aumento-no-valor-de-atributo".to_string(),
        source: "guerreiro.aumento-de-atributo-4".to_string(),
        choices: [(
            "aumento-atributo".to_string(),
            vec!["for".to_string(), "for".to_string()],
        )]
        .into_iter()
        .collect(),
    });
    let s = CharacterState::new(0);
    let sheet = derive(&b, &s, &comp);

    // base_scores no helper `build()` é [14,14,14,10,10,10]: For começa em 14.
    assert_eq!(
        sheet.abilities[&Ability::For].score,
        16,
        "esperava +2 em Força (mesmo atributo escolhido duas vezes), teve {}",
        sheet.abilities[&Ability::For].score
    );
}

/// `ClassDef.weapon_profs`/`armor_profs`/`tool_grants` nunca eram lidos em `collect_grants()`
/// (só `features`/`multiclass_grants` eram) — todo ataque com arma concedida por esses campos
/// (ou seja, toda arma marcial/simples de toda classe, já que nenhuma classe real declara essa
/// proficiência numa `Feature`) aparecia como não-proficiente, perdendo o bônus de proficiência
/// na jogada de ataque. Bug corrigido: a primeira classe do build agora também contribui
/// `weapon_profs`/`armor_profs`/`tool_grants` para `collect_grants()` (classes de multiclasse
/// continuam usando só `multiclass_grants`, como já faziam).
#[test]
fn proficiencia_inicial_de_arma_da_classe_conta_no_ataque() {
    use rpg_rules::character::{InventoryItem, ItemRef};
    let comp = load();
    let b = build("humano", &[("guerreiro", 1, None)]);
    let mut s = CharacterState::new(0);
    s.inventory.push(InventoryItem {
        uid: uuid::Uuid::new_v4(),
        item: ItemRef::Compendium {
            id: "espada-longa".to_string(),
        },
        qty: 1,
        equipped: true,
        attuned: false,
        charges: None,
        notes: String::new(),
    });
    let sheet = derive(&b, &s, &comp);
    let espada = sheet
        .attacks
        .iter()
        .find(|a| a.name == "Espada Longa")
        .expect("ataque com Espada Longa deveria existir");
    assert!(
        espada.proficient,
        "Guerreiro é proficiente com armas marciais (Espada Longa é marcial)"
    );
    // For 15 (+2) + bônus de prof (+2) no nível 1, igual ao Ataque Desarmado que já funcionava.
    let desarmado = sheet
        .attacks
        .iter()
        .find(|a| a.name == "Ataque Desarmado")
        .expect("ataque desarmado deveria existir");
    assert_eq!(
        espada.attack_bonus, desarmado.attack_bonus,
        "bônus de ataque da Espada Longa (proficiente) deveria bater com o do desarmado"
    );
}

/// Regressão: a tela filtra as magias por `SpellDef.classes`; uma magia que só aparece na
/// `spell_list` da classe fica impossível de escolher (73 das 82 do Artífice estavam assim).
#[test]
fn magias_da_lista_de_cada_classe_citam_a_classe() {
    let comp = load();
    let missing: Vec<String> = comp
        .classes
        .values()
        .filter_map(|c| c.spellcasting.as_ref().map(|sc| (c, sc)))
        .flat_map(|(c, sc)| sc.spell_list.iter().map(move |spell| (c, spell)))
        .filter(|(c, spell)| !comp.spells[*spell].classes.contains(&c.id))
        .map(|(c, spell)| format!("{}: {spell}", c.id))
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn idiomas_reunem_comum_escolhidos_e_os_da_classe() {
    use rpg_rules::validate::{Severity, validate_build};
    let comp = load();
    let mut b = build("humano", &[("druida", 1, None)]);
    let idiomas = |b: &CharacterBuild| -> Vec<Severity> {
        validate_build(b, &comp)
            .into_iter()
            .filter(|i| i.path == "choices.idiomas")
            .map(|i| i.severity)
            .collect()
    };
    // Fichas criadas antes desta escolha: aviso, nunca erro.
    assert_eq!(idiomas(&b), [Severity::Warning]);

    let pick = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    b.choices.insert("idiomas".into(), pick(&["elfico", "orc"]));
    assert!(idiomas(&b).is_empty());
    let sheet = derive(&b, &CharacterState::new(1), &comp);
    let known: Vec<&str> = sheet.languages.iter().map(String::as_str).collect();
    assert_eq!(known, ["comum", "druidico", "elfico", "orc"]);

    for invalid in [
        &["elfico", "elfico"],
        &["comum", "orc"],
        &["abissal", "orc"],
    ] {
        b.choices.insert("idiomas".into(), pick(invalid));
        assert!(idiomas(&b).contains(&Severity::Error), "{invalid:?}");
    }
}
