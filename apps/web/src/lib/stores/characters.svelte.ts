import { SvelteMap } from 'svelte/reactivity';
import { api, ApiError } from '$lib/api/client';
import type { CharacterSheet, CharacterSummary } from '$lib/api/generated';
import type { CharacterList, CharacterView, WsMessage } from '$lib/api/wire';

export type CharacterEntry = { full?: CharacterSheet; summary?: CharacterSummary; campaignId?: string | null; version?: number };

class Characters {
  map = new SvelteMap<string, CharacterEntry>();
  owned = $state<CharacterSummary[]>([]);
  campaign = $state<CharacterSummary[]>([]);

  get(id: string): CharacterEntry | undefined {
    return this.map.get(id);
  }

  setView(id: string, view: CharacterView): void {
    if ('full' in view) this.map.set(id, { full: view.full, campaignId: view.campaign_id, version: view.version });
    else this.map.set(id, { summary: view.summary });
  }

  /** Troca só a ficha completa (ações de jogo), mantendo versão e campanha. */
  setSheet(id: string, sheet: CharacterSheet): void {
    const entry = this.map.get(id);
    if (entry) this.map.set(id, { ...entry, full: sheet });
  }

  async loadList(): Promise<void> {
    const list = await api<CharacterList>('/characters');
    this.owned = list.owned;
    this.campaign = list.campaign;
  }

  async load(id: string): Promise<CharacterView | null> {
    try {
      const view = await api<CharacterView>(`/characters/${id}`);
      this.setView(id, view);
      return view;
    } catch (e) {
      if (e instanceof ApiError && e.status === 404) {
        this.map.delete(id);
        return null;
      }
      throw e;
    }
  }

  /** Aplica uma mensagem do WS já filtrada pelo servidor para este usuário. */
  apply(msg: WsMessage): void {
    if (msg.type === 'character') {
      if ('full' in msg) this.map.set(msg.id, { full: msg.full, campaignId: msg.campaign_id, version: msg.version });
      else this.map.set(msg.id, { summary: msg.summary });
    } else if (msg.type === 'character_deleted') {
      this.map.delete(msg.id);
    }
  }

  /** Recarrega tudo que está em memória (após reconexão). */
  async reloadAll(): Promise<void> {
    await this.loadList();
    await Promise.all([...this.map.keys()].map((id) => this.load(id)));
  }
}


export const characters = new Characters();
