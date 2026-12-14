//! Estado e ordem do combate, e a visão enviada a cada papel. Efeitos sobre fichas ficam nas rotas.

use std::collections::HashMap;

use rpg_rules::content::Compendium;
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use uuid::Uuid;

use crate::{error::AppError, sheet, store, store::CharRow};

/// Origem de um combatente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CombatantKind {
    Character { id: String },
    Creature { creature_id: String },
    Quick,
}

/// PV e condições de um NPC. Personagens não guardam PV aqui: usam a própria ficha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NpcStats {
    pub hp: i64,
    pub hp_max: i64,
    pub ac: i64,
    pub conditions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredCombatant {
    pub uid: Uuid,
    pub kind: CombatantKind,
    pub name: String,
    pub initiative: Option<i32>,
    pub init_bonus: i32,
    pub npc: Option<NpcStats>,
}

/// Estado persistido em `combats.data_json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CombatData {
    pub active: bool,
    pub round: u32,
    pub turn_index: usize,
    pub combatants: Vec<StoredCombatant>,
}

/// Comandos do Mestre (e, para iniciativa e `SetInitiative`, dos jogadores).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CombatAction {
    Start,
    End,
    AddCharacter {
        character_id: String,
    },
    AddCreature {
        creature_id: String,
        count: u32,
    },
    AddQuickNpc {
        name: String,
        ac: i64,
        hp: i64,
        init_bonus: i32,
    },
    Remove {
        uid: Uuid,
    },
    RollInitiative {
        uids: Option<Vec<Uuid>>,
        all_npcs: bool,
    },
    SetInitiative {
        uid: Uuid,
        value: i32,
    },
    Next,
    Prev,
    NpcDamage {
        uid: Uuid,
        amount: i64,
    },
    NpcHeal {
        uid: Uuid,
        amount: i64,
    },
    NpcCondition {
        uid: Uuid,
        condition_id: String,
        add: bool,
    },
}

/// Dados de um personagem usados na visão do combate.
pub struct CharSnapshot {
    pub hp: i64,
    pub hp_max: i64,
    pub ac: i64,
    pub conditions: Vec<String>,
}

/// Faixa de estado de um NPC, visível a todos.
pub fn npc_status(hp: i64, hp_max: i64) -> &'static str {
    if hp <= 0 {
        "Caído"
    } else if hp >= hp_max {
        "Ileso"
    } else if hp * 2 <= hp_max {
        "Sangrando"
    } else {
        "Ferido"
    }
}

/// Carrega o combate da campanha; sem registro, devolve o estado padrão (inativo).
pub async fn load_data(
    conn: &mut SqliteConnection,
    campaign_id: &str,
) -> Result<CombatData, AppError> {
    match store::combat_json(conn, campaign_id).await? {
        Some(json) => Ok(serde_json::from_str(&json)?),
        None => Ok(CombatData::default()),
    }
}

/// Grava o combate da campanha (upsert).
pub async fn save_data(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    data: &CombatData,
) -> Result<(), AppError> {
    let json = serde_json::to_string(data)?;
    store::save_combat(conn, campaign_id, &json).await?;
    Ok(())
}

/// Monta o snapshot de cada personagem indexado pelo id (usa a ficha derivada).
pub fn snapshots(
    rows: &[CharRow],
    comp: &Compendium,
) -> Result<HashMap<String, CharSnapshot>, AppError> {
    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        let loaded = sheet::load(row, comp)?;
        map.insert(
            row.id.clone(),
            CharSnapshot {
                hp: loaded.state.hp_current,
                hp_max: loaded.sheet.hp_max,
                ac: loaded.sheet.ac,
                conditions: loaded
                    .state
                    .conditions
                    .iter()
                    .map(|c| c.condition_id.clone())
                    .collect(),
            },
        );
    }
    Ok(map)
}

impl CombatData {
    pub fn position(&self, uid: Uuid) -> Option<usize> {
        self.combatants.iter().position(|c| c.uid == uid)
    }

    pub fn current_uid(&self) -> Option<Uuid> {
        self.combatants.get(self.turn_index).map(|c| c.uid)
    }

    /// Iniciativa desc (sem iniciativa por último), depois bônus desc, depois nome.
    /// Mantém o turno atual no mesmo combatente.
    pub fn sort(&mut self) {
        let current = self.current_uid();
        self.combatants.sort_by(|a, b| {
            b.initiative
                .cmp(&a.initiative)
                .then(b.init_bonus.cmp(&a.init_bonus))
                .then(a.name.cmp(&b.name))
        });
        self.turn_index = current.and_then(|u| self.position(u)).unwrap_or(0);
    }

    pub fn start(&mut self) {
        self.active = true;
        self.round = 1;
        self.turn_index = 0;
    }

    /// Avança o turno; ao dar a volta, inicia a próxima rodada. Devolve o combatente que começa.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Uuid> {
        if self.combatants.is_empty() {
            return None;
        }
        if self.turn_index + 1 >= self.combatants.len() {
            self.turn_index = 0;
            self.round += 1;
        } else {
            self.turn_index += 1;
        }
        self.current_uid()
    }

    /// Volta o turno; ao voltar da primeira rodada, fica nela.
    pub fn prev(&mut self) {
        let len = self.combatants.len();
        if len == 0 {
            return;
        }
        if self.turn_index == 0 {
            if self.round > 1 {
                self.round -= 1;
            }
            self.turn_index = len - 1;
        } else {
            self.turn_index -= 1;
        }
    }

    /// Visão do papel: NPCs trazem `status` para todos; PV, PV máx. e CA de NPCs só para o Mestre.
    pub fn view(&self, chars: &HashMap<String, CharSnapshot>, gm: bool) -> Combat {
        let combatants = self
            .combatants
            .iter()
            .map(|c| match &c.kind {
                CombatantKind::Character { id } => {
                    let snap = chars.get(id);
                    CombatantView {
                        uid: c.uid,
                        kind: c.kind.clone(),
                        name: c.name.clone(),
                        initiative: c.initiative,
                        init_bonus: c.init_bonus,
                        hp: snap.map(|s| s.hp),
                        hp_max: snap.map(|s| s.hp_max),
                        ac: snap.map(|s| s.ac),
                        conditions: snap.map(|s| s.conditions.clone()).unwrap_or_default(),
                        status: None,
                    }
                }
                CombatantKind::Creature { .. } | CombatantKind::Quick => {
                    let npc = c.npc.clone().unwrap_or(NpcStats {
                        hp: 0,
                        hp_max: 0,
                        ac: 0,
                        conditions: Vec::new(),
                    });
                    CombatantView {
                        uid: c.uid,
                        kind: c.kind.clone(),
                        name: c.name.clone(),
                        initiative: c.initiative,
                        init_bonus: c.init_bonus,
                        hp: gm.then_some(npc.hp),
                        hp_max: gm.then_some(npc.hp_max),
                        ac: gm.then_some(npc.ac),
                        conditions: npc.conditions.clone(),
                        status: Some(npc_status(npc.hp, npc.hp_max)),
                    }
                }
            })
            .collect();
        Combat {
            active: self.active,
            round: self.round,
            turn_index: self.turn_index,
            combatants,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CombatantView {
    pub uid: Uuid,
    #[serde(flatten)]
    pub kind: CombatantKind,
    pub name: String,
    pub initiative: Option<i32>,
    pub init_bonus: i32,
    pub hp: Option<i64>,
    pub hp_max: Option<i64>,
    pub ac: Option<i64>,
    pub conditions: Vec<String>,
    pub status: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Combat {
    pub active: bool,
    pub round: u32,
    pub turn_index: usize,
    pub combatants: Vec<CombatantView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CombatView {
    pub campaign_id: String,
    pub combat: Combat,
}
