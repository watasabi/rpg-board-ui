<script lang="ts">
	import { polygonClipPath, slotShape } from '$lib/shapes';

	type Props = {
		name: string;
		/** Círculo da magia (1-9): define a forma do pip. */
		level: number;
		max: number;
		used: number;
		onSpend: () => void;
		onRestore: () => void;
	};
	let { name, level, max, used, onSpend, onRestore }: Props = $props();

	const left = $derived(Math.max(0, max - used));
	const pips = $derived(Array.from({ length: max }, (_, i) => i));
	const shape = $derived(slotShape(level));
	const clip = $derived(shape.kind === 'polygon' ? polygonClipPath(shape.sides) : null);
</script>

<div class="resource">
	<span class="name">{name}</span>
	<div class="pips">
		{#each pips as i (i)}
			<button
				class="slot {shape.kind}"
				class:on={i < left}
				style={clip ? `clip-path: ${clip};` : ''}
				aria-label={i < left ? 'Gastar' : 'Recuperar'}
				onclick={i < left ? onSpend : onRestore}
			></button>
		{/each}
	</div>
	<span class="small muted">{left}/{max}</span>
</div>

<style>
	.resource {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}
	.name {
		font-weight: 600;
	}
	.pips {
		display: flex;
		gap: 0.3rem;
	}
	.slot {
		width: 0.95rem;
		height: 0.95rem;
		padding: 0;
		border: none;
		cursor: pointer;
		transition:
			background-color 0.15s,
			border-color 0.15s,
			opacity 0.15s;
	}
	.slot.ring {
		border-radius: 50%;
		background: transparent;
		border: 2px solid var(--muted);
	}
	.slot.ring.on {
		border-color: var(--gold);
	}
	.slot.circle,
	.slot.polygon {
		border: none;
		background: var(--muted);
		opacity: 0.4;
	}
	.slot.circle {
		border-radius: 50%;
	}
	.slot.circle.on,
	.slot.polygon.on {
		background: var(--gold);
		opacity: 1;
	}
</style>
