//! Validação de um `CharacterBuild` contra o `Compendium`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::character::{
    AbilityMethod, COMMON_LANGUAGE, CharacterBuild, LANGUAGES_CHOICE, LANGUAGES_COUNT,
};
use crate::content::{AbilityReq, Compendium};
use crate::ids::Ability;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Issue {
    pub severity: Severity,
    pub path: String,
    pub message: String,
}

fn err(path: impl Into<String>, message: impl Into<String>) -> Issue {
    Issue {
        severity: Severity::Error,
        path: path.into(),
        message: message.into(),
    }
}

fn warn(path: impl Into<String>, message: impl Into<String>) -> Issue {
    Issue {
        severity: Severity::Warning,
        path: path.into(),
        message: message.into(),
    }
}

const STANDARD_ARRAY: [u8; 6] = [15, 14, 13, 12, 10, 8];

fn point_buy_cost(score: u8) -> Option<i64> {
    match score {
        8 => Some(0),
        9 => Some(1),
        10 => Some(2),
        11 => Some(3),
        12 => Some(4),
        13 => Some(5),
        14 => Some(7),
        15 => Some(9),
        _ => None,
    }
}

/// Valida um build contra o compêndio. Devolve a lista de problemas (vazia = válido).
pub fn validate_build(build: &CharacterBuild, comp: &Compendium) -> Vec<Issue> {
    let mut issues = Vec::new();

    // -- método de geração de atributos --
    match build.ability_method {
        AbilityMethod::Standard => {
            let mut sorted = build.base_scores;
            sorted.sort_unstable();
            let mut expected = STANDARD_ARRAY;
            expected.sort_unstable();
            if sorted != expected {
                issues.push(err(
                    "base_scores",
                    "array padrão deve ser uma permutação de [15,14,13,12,10,8]",
                ));
            }
        }
        AbilityMethod::PointBuy => {
            let mut total = 0i64;
            let mut valid = true;
            for &s in &build.base_scores {
                match point_buy_cost(s) {
                    Some(c) => total += c,
                    None => {
                        valid = false;
                        issues.push(err(
                            "base_scores",
                            format!("valor {s} fora de 8–15 na compra por pontos"),
                        ));
                    }
                }
            }
            if valid && total != 27 {
                issues.push(err(
                    "base_scores",
                    format!("custo total {total} deveria ser 27"),
                ));
            }
        }
        AbilityMethod::Rolled => {
            for &s in &build.base_scores {
                if !(3..=18).contains(&s) {
                    issues.push(err("base_scores", format!("valor rolado {s} fora de 3–18")));
                }
            }
        }
        AbilityMethod::Manual => {
            issues.push(warn(
                "base_scores",
                "atributos definidos manualmente, sem validação de origem",
            ));
        }
    }

    // -- bônus de antecedente --
    let bonuses: Vec<i8> = build.background.bonuses.values().copied().collect();
    let mut sorted_bonuses = bonuses.clone();
    sorted_bonuses.sort_unstable();
    let is_2_1 = sorted_bonuses == vec![1, 2] && bonuses.len() == 2;
    let is_1_1_1 = sorted_bonuses == vec![1, 1, 1] && bonuses.len() == 3;
    if !bonuses.is_empty() && !is_2_1 && !is_1_1_1 {
        issues.push(err(
            "background.bonuses",
            "bônus de antecedente deve ser {+2,+1} em atributos distintos ou {+1,+1,+1}",
        ));
    }

    // -- atributo final > máximo (20 por padrão) --
    for ab in Ability::ALL {
        let base = build.base_score(ab) as i64;
        let bonus = *build.background.bonuses.get(&ab).unwrap_or(&0) as i64;
        if base + bonus > 20 {
            issues.push(err(
                format!("abilities.{}", ab.code()),
                "atributo final excede o máximo de 20",
            ));
        }
    }

    // -- nível total --
    if build.total_level() > 20 {
        issues.push(err("classes", "nível total não pode exceder 20"));
    }

    // -- subclasse exigida --
    for entry in &build.classes {
        if let Some(class) = comp.classes.get(&entry.class_id) {
            if entry.level >= class.subclass_level && entry.subclass_id.is_none() {
                issues.push(err(
                    format!("classes.{}", entry.class_id),
                    format!(
                        "subclasse obrigatória a partir do nível {}",
                        class.subclass_level
                    ),
                ));
            }
        } else {
            issues.push(err(
                format!("classes.{}", entry.class_id),
                "classe inexistente no compêndio",
            ));
        }
    }

    // -- pré-requisito de multiclasse --
    if build.classes.len() > 1 {
        for entry in &build.classes {
            if let Some(class) = comp.classes.get(&entry.class_id)
                && !meets_ability_req(&class.primary, build)
            {
                issues.push(err(
                    format!("classes.{}", entry.class_id),
                    format!(
                        "pré-requisito de multiclasse não atendido para {}",
                        class.name
                    ),
                ));
            }
        }
    }

    // -- escolhas: contagem exata e sem duplicatas de perícia --
    for entry in &build.classes {
        if let Some(class) = comp.classes.get(&entry.class_id) {
            let choice = &class.skill_choice;
            if let Some(picked) = build.choices.get(&choice.id) {
                let expected = choice.count.eval_int(&NoopCtx).unwrap_or(0) as usize;
                if picked.len() != expected {
                    issues.push(err(
                        format!("choices.{}", choice.id),
                        format!("esperado {expected} escolha(s), recebido {}", picked.len()),
                    ));
                }
                let mut seen = std::collections::BTreeSet::new();
                for p in picked {
                    if !seen.insert(p) {
                        issues.push(err(
                            format!("choices.{}", choice.id),
                            format!("perícia duplicada: {p}"),
                        ));
                    }
                }
            }
        }
    }

    // -- idiomas: fichas anteriores a esta escolha continuam válidas, só com aviso --
    let picked = build.choices.get(LANGUAGES_CHOICE);
    let path = format!("choices.{LANGUAGES_CHOICE}");
    let mut seen = std::collections::BTreeSet::new();
    for id in picked.into_iter().flatten() {
        let standard = comp.languages.get(id).is_some_and(|l| !l.rare);
        if !standard || id == COMMON_LANGUAGE || !seen.insert(id) {
            issues.push(err(
                &path,
                format!("idioma inválido ou repetido na criação: {id}"),
            ));
        }
    }
    let count = picked.map_or(0, Vec::len);
    if count > LANGUAGES_COUNT {
        issues.push(err(
            &path,
            format!("escolha no máximo {LANGUAGES_COUNT} idiomas além do Comum"),
        ));
    } else if count < LANGUAGES_COUNT {
        issues.push(warn(
            &path,
            format!(
                "faltam {} idioma(s) para escolher na etapa Origem",
                LANGUAGES_COUNT - count
            ),
        ));
    }

    issues
}

struct NoopCtx;
impl crate::expr::ExprCtx for NoopCtx {
    fn get(&self, path: &str) -> Result<crate::expr::RefValue, crate::expr::ExprError> {
        Err(crate::expr::ExprError::UnknownRef(path.to_string()))
    }
}

fn meets_ability_req(req: &AbilityReq, build: &CharacterBuild) -> bool {
    let score = |a: Ability| -> i64 {
        let base = build.base_score(a) as i64;
        let bonus = *build.background.bonuses.get(&a).unwrap_or(&0) as i64;
        base + bonus
    };
    match req {
        AbilityReq::AllOf(abs) => abs.iter().all(|&a| score(a) >= 13),
        AbilityReq::AnyOf(abs) => abs.iter().any(|&a| score(a) >= 13),
    }
}
