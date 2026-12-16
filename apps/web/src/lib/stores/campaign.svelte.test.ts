import { flushSync } from 'svelte';
import { beforeEach, describe, expect, it } from 'vitest';
import type { ChatMessage, WsMessage } from '$lib/api/wire';
import { campaigns } from './campaign.svelte';

function chatMessage(id: number, campaignId: string): ChatMessage {
	return {
		id,
		campaign_id: campaignId,
		user_id: 'u1',
		username: 'jogador',
		character_id: null,
		visibility: 'public',
		payload: { type: 'text', text: 'oi' },
		created_at: '2024-01-01T00:00:00Z'
	};
}

describe('campaigns store', () => {
	beforeEach(() => {
		campaigns.byId.clear();
	});

	// Regressão: get() chamado dentro de um $derived (campaigns/[id]/+page.svelte) não pode
	// criar a entrada como efeito colateral — o Svelte 5 trata isso como state_unsafe_mutation
	// e trava a montagem do componente inteiro sem erro visível.
	it('get() não cria uma entrada no mapa como efeito colateral (seguro dentro de $derived)', () => {
		expect(campaigns.byId.size).toBe(0);

		const state = campaigns.get('nao-existe');

		expect(state).toEqual({ detail: null, combat: null, chat: [] });
		expect(campaigns.byId.size).toBe(0);
		expect(campaigns.byId.has('nao-existe')).toBe(false);
	});

	// Regressão: a entrada guardada no SvelteMap precisa ser ela mesma `$state(...)`, senão
	// escrever `slot(id).chat = [...]` depois de criada (loadChat/apply) não é observado pelo
	// Svelte — os dados chegam da API (200) mas a UI fica presa em "Carregando mesa…" para sempre.
	it('mutações feitas após a criação da entrada (apply/loadChat) são reativas', () => {
		const cleanup = $effect.root(() => {
			let seenChatLength = -1;
			$effect(() => {
				seenChatLength = campaigns.get('camp-1').chat.length;
			});
			flushSync();
			expect(seenChatLength).toBe(0);

			const msg: WsMessage = { type: 'chat', campaign_id: 'camp-1', message: chatMessage(1, 'camp-1') };
			campaigns.apply(msg);
			flushSync();

			expect(seenChatLength).toBe(1);
		});
		cleanup();
	});

	it('apply não duplica a mesma mensagem de chat (id repetido)', () => {
		const msg: WsMessage = { type: 'chat', campaign_id: 'camp-2', message: chatMessage(1, 'camp-2') };
		campaigns.apply(msg);
		campaigns.apply(msg);

		expect(campaigns.get('camp-2').chat).toHaveLength(1);
	});

	it('apply de combate atualiza a entrada existente', () => {
		const combat = { active: true, round: 1, turn_index: 0, combatants: [] };
		campaigns.apply({ type: 'combat', campaign_id: 'camp-3', combat });

		expect(campaigns.get('camp-3').combat).toEqual(combat);
	});
});
