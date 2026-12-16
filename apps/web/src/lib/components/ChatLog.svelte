<script lang="ts">
	import type { LogEntry, RollVisibility } from '$lib/api/generated';
	import type { ChatMessage } from '$lib/api/wire';
	import { describeKeyword } from '$lib/keywords';
	import { DAMAGE_LABEL } from '$lib/labels';
	import RollCard from './RollCard.svelte';

	type Props = {
		messages: ChatMessage[];
		isGm: boolean;
		onSend: (text: string, visibility: RollVisibility) => Promise<void>;
		onConcentrationFail?: (characterId: string) => void;
	};
	let { messages, isGm, onSend, onConcentrationFail }: Props = $props();

	let text = $state('');
	let gmOnly = $state(false);
	let sending = $state(false);

	async function submit(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		const body = text.trim();
		if (!body) return;
		sending = true;
		try {
			await onSend(body, gmOnly ? 'gm' : 'public');
			text = '';
		} finally {
			sending = false;
		}
	}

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

<div class="chat">
	<div class="log">
		{#each messages as m (m.id)}
			<div class="msg" class:gm={m.visibility === 'gm'}>
				<div class="meta small muted">
					<span>{m.username}</span>
					{#if m.visibility === 'gm'}<span class="badge">Só Mestre</span>{/if}
				</div>
				{#if m.payload.type === 'roll'}
					<RollCard outcome={m.payload.outcome} />
				{:else if m.payload.type === 'text'}
					<p>{m.payload.text}</p>
				{:else if m.payload.type === 'log'}
					<ul class="entries">
						{#each m.payload.entries as e, i (i)}<li>{logLine(e)}</li>{/each}
					</ul>
				{:else if m.payload.type === 'concentration'}
					{@const payload = m.payload}
					<div class="row">
						<span>Teste de concentração (CD {payload.dc})</span>
						{#if onConcentrationFail}
							<button onclick={() => onConcentrationFail(payload.character_id)}>Perdeu concentração</button>
						{/if}
					</div>
				{/if}
			</div>
		{/each}
	</div>

	<form class="compose" onsubmit={submit}>
		<input bind:value={text} placeholder="Mensagem" aria-label="Mensagem" disabled={sending} />
		{#if isGm}
			<label class="small"><input type="checkbox" bind:checked={gmOnly} /> Só Mestre</label>
		{/if}
		<button class="primary" disabled={sending || !text.trim()}>Enviar</button>
	</form>
</div>

<style>
	.chat {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		height: 100%;
		min-height: 0;
	}
	.log {
		flex: 1;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-height: 0;
	}
	.msg {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}
	.msg.gm {
		border-left: 2px solid var(--magic);
		padding-left: 0.4rem;
	}
	.meta {
		display: flex;
		gap: 0.4rem;
		align-items: center;
	}
	.entries {
		margin: 0;
		padding-left: 1.1rem;
	}
	.compose {
		display: flex;
		gap: 0.4rem;
		align-items: center;
		flex-wrap: wrap;
	}
	.compose input[type='text'],
	.compose input:not([type]) {
		flex: 1;
		min-width: 8rem;
	}
	p {
		margin: 0;
	}
</style>
