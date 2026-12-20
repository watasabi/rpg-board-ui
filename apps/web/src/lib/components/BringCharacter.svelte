<script lang="ts">
	import { onMount } from 'svelte';
	import type { CharacterSummary } from '$lib/api/generated';
	import { links } from '$lib/stores/links.svelte';

	let { campaignId, onBrought }: { campaignId: string; onBrought: () => Promise<void> } = $props();

	let options = $state<CharacterSummary[]>([]);
	let selected = $state('');
	let busy = $state(false);
	let error = $state<string | null>(null);
	let notice = $state<string | null>(null);

	const message = (e: unknown): string => (e instanceof Error ? e.message : String(e));

	onMount(async () => {
		try {
			options = await links.localCharacters();
			selected = options[0]?.id ?? '';
		} catch (e) {
			error = `Não foi possível ler os personagens deste PC: ${message(e)}`;
		}
	});

	async function bring(): Promise<void> {
		const picked = options.find((c) => c.id === selected);
		if (!picked || busy) return;
		busy = true;
		error = null;
		notice = null;
		try {
			await links.bring(picked.id, campaignId);
			await onBrought();
			notice = `${picked.name} está na mesa.`;
		} catch (e) {
			error = message(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if options.length > 0}
	<div class="bring">
		<select bind:value={selected} aria-label="Personagem deste PC" disabled={busy}>
			{#each options as c (c.id)}
				<option value={c.id}>{c.name} (nível {c.classes.reduce((n, [, level]) => n + level, 0)})</option>
			{/each}
		</select>
		<button type="button" class="primary" disabled={busy} onclick={bring}>Levar personagem para esta mesa</button>
	</div>
	<p class="small muted">
		O que mudar na mesa é salvo no seu PC, e o que você mudar em casa vem para a mesa quando você conectar de novo.
	</p>
{/if}
{#if notice}<p class="small" role="status">{notice}</p>{/if}
{#if error}<p class="error small" role="alert">{error}</p>{/if}

<style>
	.bring {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin-top: 0.6rem;
	}
</style>
