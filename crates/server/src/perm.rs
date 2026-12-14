//! Única fonte de permissões Mestre × Jogador.

use rpg_rules::actions::CharacterAction;

/// Relação de um usuário com um personagem e com a campanha dele.
#[derive(Debug, Clone)]
pub struct Viewer {
    pub user_id: String,
    /// Dono da ficha.
    pub is_owner: bool,
    /// Mestre da campanha onde a ficha está.
    pub is_gm: bool,
    /// Membro da campanha onde a ficha está.
    pub is_member: bool,
}

impl Viewer {
    pub fn can_view_full(&self) -> bool {
        self.is_owner || self.is_gm
    }

    pub fn can_view_summary(&self) -> bool {
        self.is_member
    }

    pub fn can_view(&self) -> bool {
        self.can_view_full() || self.can_view_summary()
    }

    pub fn can_edit_build(&self) -> bool {
        self.can_view_full()
    }

    /// Dono e Mestre agem em tudo. Outro jogador da mesa só cura, aplica efeito ou condição,
    /// e precisa indicar um personagem próprio na mesma campanha como origem (`source_ok`).
    pub fn can_act(&self, action: &CharacterAction, source_ok: bool) -> bool {
        if self.can_view_full() {
            return true;
        }
        self.is_member
            && source_ok
            && matches!(
                action,
                CharacterAction::Heal { .. }
                    | CharacterAction::AddEffect { .. }
                    | CharacterAction::ApplyCondition { .. }
            )
    }
}
