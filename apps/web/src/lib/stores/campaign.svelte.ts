import { SvelteMap } from 'svelte/reactivity';
import { api } from '$lib/api/client';
import type { CampaignDetail, ChatMessage, Combat, CombatAction, WsMessage } from '$lib/api/wire';

export type CampaignState = {
  detail: CampaignDetail | null;
  combat: Combat | null;
  chat: ChatMessage[];
};

class Campaigns {
  byId = new SvelteMap<string, CampaignState>();

  private slot(id: string): CampaignState {
    let s = this.byId.get(id);
    if (!s) {
      s = { detail: null, combat: null, chat: [] };
      this.byId.set(id, s);
    }
    return s;
  }

  get(id: string): CampaignState {
    return this.slot(id);
  }

  async loadDetail(id: string): Promise<void> {
    this.slot(id).detail = await api<CampaignDetail>(`/campaigns/${id}`);
  }

  async loadCombat(id: string): Promise<void> {
    const view = await api<Combat | null>(`/campaigns/${id}/combat`);
    this.slot(id).combat = view;
  }

  async loadChat(id: string): Promise<void> {
    const msgs = await api<ChatMessage[]>(`/campaigns/${id}/chat?limit=50`);
    this.slot(id).chat = msgs.reverse();
  }

  async loadOlderChat(id: string): Promise<void> {
    const s = this.slot(id);
    const first = s.chat[0];
    if (!first) return;
    const older = await api<ChatMessage[]>(`/campaigns/${id}/chat?before=${first.id}&limit=50`);
    s.chat = [...older.reverse(), ...s.chat];
  }

  /** Aplica mensagens do WS de campanha/combate/chat. */
  apply(msg: WsMessage): void {
    if (msg.type === 'combat') {
      this.slot(msg.campaign_id).combat = msg.combat;
    } else if (msg.type === 'chat') {
      const s = this.slot(msg.campaign_id);
      if (!s.chat.some((m) => m.id === msg.message.id)) s.chat = [...s.chat, msg.message];
    } else if (msg.type === 'campaign') {
      void this.loadDetail(msg.campaign_id);
    }
  }

  async reloadAll(): Promise<void> {
    await Promise.all(
      [...this.byId.keys()].map(async (id) => {
        await this.loadDetail(id);
        await this.loadCombat(id);
        await this.loadChat(id);
      })
    );
  }

  /** A resposta chega pelo WS (`combat`); o POST não atualiza o estado local. */
  async sendCombat(id: string, action: CombatAction): Promise<void> {
    await api<void>(`/campaigns/${id}/combat/actions`, { method: 'POST', body: action });
  }
}

export const campaigns = new Campaigns();
