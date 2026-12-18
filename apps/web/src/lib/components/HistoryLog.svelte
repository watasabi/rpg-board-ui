<script lang="ts">
	import type { LogEntry } from '$lib/api/generated';
	import type { ChatMessage } from '$lib/api/wire';
	import { describeKeyword } from '$lib/keywords';
	import { DAMAGE_LABEL } from '$lib/labels';
	import { stickToBottom } from '$lib/stickToBottom';

	type Props = {
		/** Mensagens `log` e `concentration`; as demais ficam no chat. */
		messages: ChatMessage[];
		nameOf: (characterId: string) => string | null;
		onConcentrationFail: (characterId: string) => void;
	};
	let { messages, nameOf, onConcentrationFail }: Props = $props();

	const time = (iso: string): string => new Date(iso).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });

	function logLine(e: LogEntry): string {
		switch (e.type) {
			case 'damage': {
				const src = e.source ? ` (${e.source})` : '';
				const status = e.dead ? 'morreu' : `${Number(e.hp_after)}/${Number(e.hp_max)} PV`;
				return `Sofreu ${Number(e.applied)} de dano${e.dtype ? ` ${DAMAGE_LABEL[e.dtype].toLowerCase()}` : ''}${src} — ${status}`;
			}
			case 'heal': {
				const src = e.source ? ` (${e.source})` : '';
				return `Recuperou ${Number(e.amount)} PV${src} — ${Number(e.hp_after)}/${Number(e.hp_max)} PV`;
			}
			case 'condition_applied':
				return `Condição aplicada: ${describeKeyword('cond', e.condition_id)?.title ?? e.condition_id}`;
			case 'condition_removed':
				return `Condição removida: ${describeKeyword('cond', e.condition_id)?.title ?? e.condition_id}`;
			case 'concentration_check':
				return `Teste de concentração (CD ${Number(e.dc)})`;
			case 'concentration_ended':
				return 'Concentração encerrada';
			case 'died':
				return 'Morreu';
			case 'stabilized':
				return 'Estabilizou';
			case 'effect_expired':
				return `Efeito expirou: ${e.label}`;
			case 'note':
				return e.message;
		}
	}
</script>

<div class="log" {@attach stickToBottom}>
	{#each messages as m (m.id)}
		<div class="entry">
			<div class="meta small muted">
				<strong>{(m.character_id && nameOf(m.character_id)) ?? 'Personagem'}</strong>
				<span>{time(m.created_at)} · por {m.username}</span>
			</div>
			{#if m.payload.type === 'log'}
				{#each m.payload.entries as e, i (i)}<p>{logLine(e)}</p>{/each}
			{:else if m.payload.type === 'concentration'}
				{@const payload = m.payload}
				<div class="row">
					<span>Teste de concentração (CD {payload.dc})</span>
					<button onclick={() => onConcentrationFail(payload.character_id)}>Perdeu concentração</button>
				</div>
			{/if}
		</div>
	{:else}
		<p class="muted small">Dano, cura e condições aparecem aqui.</p>
	{/each}
</div>

<style>
	.log {
		max-height: max(8rem, 20vh);
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}
	.meta {
		display: flex;
		justify-content: space-between;
		gap: 0.4rem;
	}
	.meta strong {
		color: var(--text);
	}
	p {
		margin: 0;
	}
</style>
