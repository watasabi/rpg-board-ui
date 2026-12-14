// Tipos do protocolo HTTP/WS que ainda não são exportados pelo ts-rs
// (o servidor `crates/server` ainda não os expõe). Substituir pelos gerados
// assim que existirem em `generated/`.
import type { CharacterSheet, CharacterSummary, Issue, LogEntry, RollOutcome, RollResult } from './generated';
import type { CharacterAction } from './generated/CharacterAction';
import type { CharacterBuild } from './generated/CharacterBuild';

export type User = { id: string; username: string };
export type AuthResponse = { token: string; user: User };

export type CharacterFull = { full: CharacterSheet; campaign_id: string | null };
export type CharacterSummaryView = { summary: CharacterSummary };
export type CharacterView = CharacterFull | CharacterSummaryView;

export type CharacterList = { owned: CharacterSummary[]; campaign: CharacterSummary[] };
export type PreviewResponse = { sheet: CharacterSheet; issues: Issue[] };

export type ActionResponse = { sheet: CharacterSheet; log: LogEntry[] };

export type RollKind =
  | { kind: 'ability'; a: string }
  | { kind: 'save'; a: string; purpose: 'none' | 'concentration' | 'death' }
  | { kind: 'skill'; s: string }
  | { kind: 'initiative' }
  | { kind: 'attack'; attack_id: string }
  | { kind: 'damage'; attack_id: string; critical: boolean }
  | { kind: 'spell_attack'; spell_id: string }
  | { kind: 'spell_damage'; spell_id: string; slot: number; critical: boolean }
  | { kind: 'heal'; spell_id: string; slot: number }
  | { kind: 'hit_die'; die: number }
  | { kind: 'custom'; formula: string };

export type RollRequest = { kind: RollKind; mode: 'normal' | 'advantage' | 'disadvantage' | null; visibility: Visibility };
export type Visibility = 'public' | 'gm';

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
  visibility: Visibility;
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

export type Combatant = {
  uid: string;
  kind: CombatantKind;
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
  | { type: 'character'; id: string; full: CharacterSheet; campaign_id?: string | null }
  | { type: 'character'; id: string; summary: CharacterSummary }
  | { type: 'character_deleted'; id: string }
  | { type: 'combat'; campaign_id: string; combat: Combat }
  | { type: 'chat'; campaign_id: string; message: ChatMessage }
  | { type: 'campaign'; campaign_id: string }
  | { type: 'resync' };

export type ApiErrorBody = { error: string; message?: string; issues?: Issue[] };

export type { CharacterAction, CharacterBuild, CharacterSheet, CharacterSummary, LogEntry, RollOutcome, RollResult };
