//! Formatos de resposta de personagens, campanhas e chat. Compartilhados por rotas e WebSocket.

use rpg_rules::{
    actions::{LogEntry, RollOutcome},
    derive::{CharacterSheet, CharacterSummary},
};
use serde::Serialize;

use crate::{error::AppError, store::ChatRow};

/// Ficha completa (dono ou Mestre) ou resumo (outro membro da mesa).
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum CharacterView {
    Full {
        full: Box<CharacterSheet>,
        campaign_id: Option<String>,
        version: u32,
    },
    Summary {
        summary: CharacterSummary,
    },
}

impl CharacterView {
    pub fn full(sheet: CharacterSheet) -> Self {
        let campaign_id = sheet.campaign_id.clone();
        let version = sheet.version;
        Self::Full {
            full: Box::new(sheet),
            campaign_id,
            version,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatPayload {
    Roll {
        outcome: RollOutcome,
        character_id: Option<String>,
    },
    Text {
        text: String,
    },
    Log {
        entries: Vec<LogEntry>,
        character_id: Option<String>,
    },
    Concentration {
        character_id: String,
        dc: i64,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatMessageView {
    pub id: i64,
    pub campaign_id: String,
    pub user_id: String,
    pub username: String,
    pub character_id: Option<String>,
    pub visibility: String,
    pub payload: serde_json::Value,
    pub created_at: String,
}

impl ChatMessageView {
    pub fn from_row(row: ChatRow) -> Result<Self, AppError> {
        Ok(Self {
            id: row.id,
            campaign_id: row.campaign_id,
            user_id: row.user_id,
            username: row.username,
            character_id: row.character_id,
            visibility: row.visibility,
            payload: serde_json::from_str(&row.payload_json)?,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Member {
    pub user_id: String,
    pub username: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CampaignListItem {
    pub id: String,
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CampaignDetail {
    pub id: String,
    pub name: String,
    pub role: String,
    pub invite_code: Option<String>,
    pub members: Vec<Member>,
    pub characters: Vec<CharacterView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}
