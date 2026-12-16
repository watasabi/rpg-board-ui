<script lang="ts">
	import type { SpellDef } from '$lib/api/generated';
	import { spellDamageLabel } from '$lib/labels';
	import KeywordChip from './KeywordChip.svelte';

	type Props = {
		spell: SpellDef;
		castLevels: number[];
		prepared: boolean | null;
		onCast: (slot: number) => void;
		onRoll?: (slot: number) => void;
		onTogglePrepared?: () => void;
	};
	let { spell, castLevels, prepared, onCast, onRoll, onTogglePrepared }: Props = $props();

	let chosen = $state<number | null>(null);
	const slot = $derived(chosen ?? castLevels[0] ?? spell.level);
	const isCantrip = $derived(spell.level === 0);
	const rollable = $derived(spell.attack !== null || spell.damage !== null || spell.heal !== null);
	const dmgLabel = $derived(spellDamageLabel(spell));
</script>

<div class="spell">
	<div class="head">
		<KeywordChip kind="spell" id={spell.id} label={spell.name} />
		<span class="small muted">{isCantrip ? 'Truque' : `${spell.level}º círculo`} · {spell.school}</span>
		{#if dmgLabel}<span class="chip-flag" class:damage={!spell.heal} class:heal={Boolean(spell.heal)}>{dmgLabel}</span>{/if}
		{#if spell.ritual}<span class="chip-flag" title="Ritual">R</span>{/if}
		{#if spell.duration.concentration}<span class="chip-flag" title="Concentração">C</span>{/if}
		{#if prepared !== null && onTogglePrepared}
			<label class="small"><input type="checkbox" checked={prepared} onchange={onTogglePrepared} /> Preparada</label>
		{/if}
	</div>
	<div class="row">
		{#if isCantrip}
			<button onclick={() => onCast(0)}>Usar</button>
		{:else}
			<select bind:value={chosen} aria-label="Círculo de conjuração">
				{#each castLevels as l (l)}
					<option value={l}>{l}º círculo</option>
				{/each}
			</select>
			<button class="primary" disabled={castLevels.length === 0} onclick={() => onCast(slot)}>Conjurar</button>
		{/if}
		{#if rollable && onRoll}
			<button onclick={() => onRoll(slot)}>Rolar</button>
		{/if}
	</div>
</div>

<style>
	.spell {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		padding: 0.4rem 0;
		border-bottom: 1px solid var(--border);
	}
	.head {
		display: flex;
		gap: 0.5rem;
		align-items: center;
		flex-wrap: wrap;
	}
	.chip-flag {
		font-size: 0.7rem;
		border: 1px solid var(--border);
		border-radius: 3px;
		padding: 0 0.25rem;
		color: var(--muted);
	}
	.chip-flag.damage {
		border-color: var(--hp);
		color: var(--hp);
	}
	.chip-flag.heal {
		border-color: var(--good);
		color: var(--good);
	}
</style>
