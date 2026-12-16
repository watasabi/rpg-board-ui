<script lang="ts">
	import type { D20Mode, RollOutcome } from '$lib/api/generated';
	import { formatSigned } from '$lib/format';

	type Props = { outcome: RollOutcome };
	let { outcome }: Props = $props();

	const MODE: Record<D20Mode, string> = {
		normal: '',
		advantage: 'Vantagem',
		disadvantage: 'Desvantagem'
	};

	const total = $derived(Number(outcome.result.total));
	const breakdown = $derived(
		outcome.breakdown.map(([label, value]) => `${label}: ${formatSigned(Number(value))}`).join('\n')
	);
</script>

<div class="roll" class:nat20={outcome.nat20} class:nat1={outcome.nat1}>
	<div class="head">
		<strong>{outcome.label}</strong>
		{#if MODE[outcome.mode]}<span class="badge">{MODE[outcome.mode]}</span>{/if}
	</div>
	<div class="terms">
		{#each outcome.result.terms as t, i (i)}
			{#if t.kind === 'dice'}
				{#each t.results as d, j (j)}<span class="die">{d}</span>{/each}
				{#each t.dropped as d, j (j)}<span class="die dropped">{d}</span>{/each}
			{:else}
				<span class="const" title={t.label ?? ''}>{formatSigned(Number(t.value))}</span>
			{/if}
		{/each}
	</div>
	<div class="total" title={breakdown}>{total}</div>
</div>

<style>
	.roll {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		background: var(--panel-2);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0.4rem 0.6rem;
	}
	.head {
		display: flex;
		gap: 0.4rem;
		align-items: baseline;
		flex-wrap: wrap;
	}
	.terms {
		display: flex;
		gap: 0.3rem;
		flex-wrap: wrap;
		align-items: center;
	}
	.die {
		display: inline-block;
		min-width: 1.6rem;
		text-align: center;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		padding: 0 0.2rem;
	}
	.dropped {
		color: var(--muted);
		text-decoration: line-through;
		opacity: 0.6;
	}
	.const {
		color: var(--muted);
	}
	.total {
		font-family: var(--font-heading);
		font-size: 1.5rem;
		color: var(--text);
		cursor: help;
	}
	.nat20 .total {
		color: var(--gold);
	}
	.nat1 .total {
		color: var(--hp);
	}
</style>
