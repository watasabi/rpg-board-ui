//! Enums base do domínio: atributos, perícias, tipos de dano, tamanho, recuperação.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um id de conteúdo: slug ASCII (minúsculas, sem acento, `-` no lugar de espaço/`/`).
pub type Id = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum Ability {
    #[serde(rename = "for")]
    For,
    #[serde(rename = "des")]
    Des,
    #[serde(rename = "con")]
    Con,
    #[serde(rename = "int")]
    Int,
    #[serde(rename = "sab")]
    Sab,
    #[serde(rename = "car")]
    Car,
}

impl Ability {
    pub const ALL: [Ability; 6] = [
        Ability::For,
        Ability::Des,
        Ability::Con,
        Ability::Int,
        Ability::Sab,
        Ability::Car,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Ability::For => "for",
            Ability::Des => "des",
            Ability::Con => "con",
            Ability::Int => "int",
            Ability::Sab => "sab",
            Ability::Car => "car",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Ability::For => "Força",
            Ability::Des => "Destreza",
            Ability::Con => "Constituição",
            Ability::Int => "Inteligência",
            Ability::Sab => "Sabedoria",
            Ability::Car => "Carisma",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "kebab-case")]
pub enum Skill {
    Acrobacia,
    Arcanismo,
    Atletismo,
    Atuacao,
    Enganacao,
    Furtividade,
    Historia,
    Intimidacao,
    Intuicao,
    Investigacao,
    #[serde(rename = "lidar-com-animais")]
    LidarComAnimais,
    Medicina,
    Natureza,
    Percepcao,
    Persuasao,
    Prestidigitacao,
    Religiao,
    Sobrevivencia,
}

impl Skill {
    pub const ALL: [Skill; 18] = [
        Skill::Acrobacia,
        Skill::Arcanismo,
        Skill::Atletismo,
        Skill::Atuacao,
        Skill::Enganacao,
        Skill::Furtividade,
        Skill::Historia,
        Skill::Intimidacao,
        Skill::Intuicao,
        Skill::Investigacao,
        Skill::LidarComAnimais,
        Skill::Medicina,
        Skill::Natureza,
        Skill::Percepcao,
        Skill::Persuasao,
        Skill::Prestidigitacao,
        Skill::Religiao,
        Skill::Sobrevivencia,
    ];

    /// Atributo associado, conforme `docs/regras/fundamentos.md`.
    pub fn ability(self) -> Ability {
        match self {
            Skill::Acrobacia => Ability::Des,
            Skill::Arcanismo => Ability::Int,
            Skill::Atletismo => Ability::For,
            Skill::Atuacao => Ability::Car,
            Skill::Enganacao => Ability::Car,
            Skill::Furtividade => Ability::Des,
            Skill::Historia => Ability::Int,
            Skill::Intimidacao => Ability::Car,
            Skill::Intuicao => Ability::Sab,
            Skill::Investigacao => Ability::Int,
            Skill::LidarComAnimais => Ability::Sab,
            Skill::Medicina => Ability::Sab,
            Skill::Natureza => Ability::Int,
            Skill::Percepcao => Ability::Sab,
            Skill::Persuasao => Ability::Car,
            Skill::Prestidigitacao => Ability::Des,
            Skill::Religiao => Ability::Int,
            Skill::Sobrevivencia => Ability::Sab,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Skill::Acrobacia => "Acrobacia",
            Skill::Arcanismo => "Arcanismo",
            Skill::Atletismo => "Atletismo",
            Skill::Atuacao => "Atuação",
            Skill::Enganacao => "Enganação",
            Skill::Furtividade => "Furtividade",
            Skill::Historia => "História",
            Skill::Intimidacao => "Intimidação",
            Skill::Intuicao => "Intuição",
            Skill::Investigacao => "Investigação",
            Skill::LidarComAnimais => "Lidar com Animais",
            Skill::Medicina => "Medicina",
            Skill::Natureza => "Natureza",
            Skill::Percepcao => "Percepção",
            Skill::Persuasao => "Persuasão",
            Skill::Prestidigitacao => "Prestidigitação",
            Skill::Religiao => "Religião",
            Skill::Sobrevivencia => "Sobrevivência",
        }
    }

    /// Slug kebab-case sem acento, como usado em `Change.target` (`skill.<s>.*`).
    pub fn slug(self) -> &'static str {
        match self {
            Skill::Acrobacia => "acrobacia",
            Skill::Arcanismo => "arcanismo",
            Skill::Atletismo => "atletismo",
            Skill::Atuacao => "atuacao",
            Skill::Enganacao => "enganacao",
            Skill::Furtividade => "furtividade",
            Skill::Historia => "historia",
            Skill::Intimidacao => "intimidacao",
            Skill::Intuicao => "intuicao",
            Skill::Investigacao => "investigacao",
            Skill::LidarComAnimais => "lidar-com-animais",
            Skill::Medicina => "medicina",
            Skill::Natureza => "natureza",
            Skill::Percepcao => "percepcao",
            Skill::Persuasao => "persuasao",
            Skill::Prestidigitacao => "prestidigitacao",
            Skill::Religiao => "religiao",
            Skill::Sobrevivencia => "sobrevivencia",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "kebab-case")]
pub enum DamageType {
    Acido,
    Contundente,
    Cortante,
    Eletrico,
    Energetico,
    Gelido,
    Igneo,
    Necrotico,
    Perfurante,
    Psiquico,
    Radiante,
    Trovejante,
    Venenoso,
}

impl DamageType {
    pub fn code(self) -> &'static str {
        match self {
            DamageType::Acido => "acido",
            DamageType::Contundente => "contundente",
            DamageType::Cortante => "cortante",
            DamageType::Eletrico => "eletrico",
            DamageType::Energetico => "energetico",
            DamageType::Gelido => "gelido",
            DamageType::Igneo => "igneo",
            DamageType::Necrotico => "necrotico",
            DamageType::Perfurante => "perfurante",
            DamageType::Psiquico => "psiquico",
            DamageType::Radiante => "radiante",
            DamageType::Trovejante => "trovejante",
            DamageType::Venenoso => "venenoso",
        }
    }
}
impl DamageType {
    pub const ALL: [DamageType; 13] = [
        DamageType::Acido,
        DamageType::Contundente,
        DamageType::Cortante,
        DamageType::Eletrico,
        DamageType::Energetico,
        DamageType::Gelido,
        DamageType::Igneo,
        DamageType::Necrotico,
        DamageType::Perfurante,
        DamageType::Psiquico,
        DamageType::Radiante,
        DamageType::Trovejante,
        DamageType::Venenoso,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "kebab-case")]
pub enum Size {
    Minusculo,
    Pequeno,
    Medio,
    Grande,
    Enorme,
    Imenso,
}

impl Size {
    /// Fator de capacidade de carga em gramas por ponto de Força
    /// (`docs/regras/fundamentos.md`, tabela Capacidade de Carga).
    pub fn carry_factor_g(self) -> i64 {
        match self {
            Size::Minusculo => 3_500,
            Size::Pequeno | Size::Medio => 7_000,
            Size::Grande => 13_500,
            Size::Enorme => 27_000,
            Size::Imenso => 54_500,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RecoverAmount {
    All,
    Amount(crate::expr::Formula),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Recovery {
    pub short: Option<RecoverAmount>,
    pub long: Option<RecoverAmount>,
}
