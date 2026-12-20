// Tipos do protocolo HTTP/WS que o ts-rs ainda não exporta em `generated/`.
// Substituir pelos gerados assim que `crates/server` os expuser.
import type { CharacterSheet, CharacterSummary, Issue, LogEntry, RollOutcome, RollVisibility } from './generated';

export type User = { id: string; username: string };
export type AuthResponse = { token: string; user: User };

export type CharacterSummaryView = { summary: CharacterSummary };
export type CharacterFull = { full: CharacterSheet; campaign_id: string | null; version: number };
export type CharacterView = CharacterFull | CharacterSummaryView;

export type CharacterList = { owned: CharacterSummary[]; campaign: CharacterSummary[] };
export type PreviewResponse = { sheet: CharacterSheet; issues: Issue[] };

export type ActionResponse = { sheet: CharacterSheet; log: LogEntry[] };

export type ChatPayload =
  | { type: 'roll'; outcome: RollOutcome; character_id: string | null }
  | { type: 'text'; text: string }
  | { type: 'log'; entries: LogEntry[]; character_id: string | null }
  | { type: 'concentration'; character_id: string; dc: number };

export type ChatMessage = {
  id: number;
  campaign_id: string;
  user_id: string;
  username: string;
  character_id: string | null;
  visibility: RollVisibility;
  payload: ChatPayload;
  created_at: string;
};

export type Member = { user_id: string; username: string; role: 'gm' | 'player' };
export type CampaignListItem = { id: string; name: string; role: 'gm' | 'player' };
export type CampaignDetail = {
  id: string;
  name: string;
  role: 'gm' | 'player';
  invite_code: string | null;
  members: Member[];
  characters: CharacterView[];
};

export type CombatantKind =
  | { kind: 'character'; id: string }
  | { kind: 'creature'; creature_id: string }
  | { kind: 'quick' };

export type CombatantStatus = 'Ileso' | 'Ferido' | 'Sangrando' | 'Caído';

/** O servidor achata `CombatantKind` no combatente (`serde(flatten)`): `kind` e `id` ficam no mesmo nível. */
export type Combatant = CombatantKind & {
  uid: string;
  name: string;
  initiative: number | null;
  init_bonus: number;
  hp: number | null;
  hp_max: number | null;
  ac: number | null;
  conditions: string[];
  status: CombatantStatus | null;
};

export type Combat = {
  active: boolean;
  round: number;
  turn_index: number;
  combatants: Combatant[];
};

export type CombatAction =
  | { type: 'start' }
  | { type: 'end' }
  | { type: 'add_character'; character_id: string }
  | { type: 'add_creature'; creature_id: string; count: number }
  | { type: 'add_quick_npc'; name: string; ac: number; hp: number; init_bonus: number }
  | { type: 'remove'; uid: string }
  | { type: 'roll_initiative'; uids: string[] | null; all_npcs: boolean }
  | { type: 'set_initiative'; uid: string; value: number }
  | { type: 'next' }
  | { type: 'prev' }
  | { type: 'npc_damage'; uid: string; amount: number }
  | { type: 'npc_heal'; uid: string; amount: number }
  | { type: 'npc_condition'; uid: string; condition_id: string; add: boolean };

export type CombatView = { campaign_id: string; combat: Combat };

export type WsMessage =
  | { type: 'character'; id: string; full: CharacterSheet; campaign_id: string | null; version: number }
  | { type: 'character'; id: string; summary: CharacterSummary }
  | { type: 'character_deleted'; id: string }
  | { type: 'combat'; campaign_id: string; combat: Combat }
  | { type: 'chat'; campaign_id: string; message: ChatMessage }
  | { type: 'campaign'; campaign_id: string }
  | { type: 'campaign_deleted'; campaign_id: string }
  | { type: 'resync' };

export type ApiErrorBody = { error: string; message?: string; issues?: Issue[] };
