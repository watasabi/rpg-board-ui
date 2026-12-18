<script lang="ts">
	import type { RollVisibility } from '$lib/api/generated';
	import type { ChatMessage } from '$lib/api/wire';
	import { stickToBottom } from '$lib/stickToBottom';
	import RollCard from './RollCard.svelte';

	type Props = {
		messages: ChatMessage[];
		isGm: boolean;
		onSend: (text: string, visibility: RollVisibility) => Promise<void>;
	};
	let { messages, isGm, onSend }: Props = $props();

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
</script>

<div class="chat">
	<div class="log" {@attach stickToBottom}>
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
	}
	.log {
		max-height: max(8rem, 20vh);
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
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
