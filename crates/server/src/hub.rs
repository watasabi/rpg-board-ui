//! Barramento interno de eventos. Cada conexão WS filtra e formata o que o usuário pode ver.

use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum HubEvent {
    CharacterChanged {
        id: String,
    },
    CharacterDeleted {
        id: String,
    },
    CombatChanged {
        campaign_id: String,
    },
    Chat {
        campaign_id: String,
        message_id: i64,
    },
    CampaignChanged {
        campaign_id: String,
    },
    CampaignDeleted {
        campaign_id: String,
    },
}

/// Canal broadcast compartilhado pelo servidor.
pub struct Hub {
    tx: broadcast::Sender<HubEvent>,
}

impl Hub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }

    /// Publica sem bloquear; sem assinantes o evento é descartado.
    pub fn publish(&self, event: HubEvent) {
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<HubEvent> {
        self.tx.subscribe()
    }
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}
