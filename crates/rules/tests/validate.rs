mod common;

use rpg_rules::character::AbilityMethod;
use rpg_rules::ids::Size;
use rpg_rules::validate::{Severity, validate_build};

/// (m) compra por pontos `[15,15,15,8,8,8]` válida; `[15,15,15,15,8,8]` erro.
#[test]
fn point_buy_valid_and_invalid() {
    let comp = common::load_compendium();
    let mut build = common::build(
        "humano",
        Size::Medio,
        [15, 15, 15, 8, 8, 8],
        &[("guerreiro", 1)],
    );
    build.ability_method = AbilityMethod::PointBuy;
    let issues = validate_build(&build, &comp);
    assert!(
        issues.iter().all(|i| i.severity != Severity::Error),
        "deveria ser válido: {issues:?}"
    );

    let mut build2 = common::build(
        "humano",
        Size::Medio,
        [15, 15, 15, 15, 8, 8],
        &[("guerreiro", 1)],
    );
    build2.ability_method = AbilityMethod::PointBuy;
    let issues2 = validate_build(&build2, &comp);
    assert!(
        issues2.iter().any(|i| i.severity == Severity::Error),
        "deveria ser inválido (custo != 27)"
    );
}

/// (n) multiclasse Guerreiro→Mago com Int 12 → erro.
#[test]
fn multiclass_prereq_fails() {
    let comp = common::load_compendium();
    let mut build = common::build(
        "humano",
        Size::Medio,
        [15, 10, 10, 12, 10, 10],
        &[("guerreiro", 1), ("mago", 1)],
    );
    build.ability_method = AbilityMethod::Manual;
    let issues = validate_build(&build, &comp);
    assert!(
        issues
            .iter()
            .any(|i| i.severity == Severity::Error && i.path.contains("mago")),
        "Int 12 deveria falhar o pré-requisito de multiclasse do Mago: {issues:?}"
    );
}
