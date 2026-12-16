<script lang="ts">
	import { onMount } from 'svelte';
	import type { RollTerm } from '$lib/api/generated';
	import { polygonClipPath } from '$lib/shapes';

	type Props = { terms: RollTerm[]; onDone: () => void };
	let { terms, onDone }: Props = $props();

	type DieView = { sides: number; final: number; display: number; settled: boolean };

	let views = $state<DieView[]>(
		terms.flatMap((t) =>
			t.kind === 'dice' ? t.results.map((r) => ({ sides: t.sides, final: r, display: 1, settled: false })) : []
		)
	);

	onMount(() => {
		if (views.length === 0) {
			onDone();
			return;
		}
		const spin = setInterval(() => {
			views = views.map((v) => (v.settled ? v : { ...v, display: 1 + Math.floor(Math.random() * v.sides) }));
		}, 70);
		const settleTimers = views.map((_, i) =>
			setTimeout(
				() => {
					views = views.map((v, j) => (j === i ? { ...v, display: v.final, settled: true } : v));
				},
				420 + i * 130
			)
		);
		const doneTimer = setTimeout(
			() => {
				clearInterval(spin);
				onDone();
			},
			420 + views.length * 130 + 420
		);
		return () => {
			clearInterval(spin);
			settleTimers.forEach(clearTimeout);
			clearTimeout(doneTimer);
		};
	});
</script>

<div class="dice-overlay">
	<div class="dice-row">
		{#each views as d, i (i)}
			<div
				class="die"
				class:settled={d.settled}
				class:crit={d.settled && d.sides === 20 && d.final === 20}
				class:fumble={d.settled && d.sides === 20 && d.final === 1}
				style={`clip-path: ${polygonClipPath(d.sides)}`}
			>
				{d.display}
			</div>
		{/each}
	</div>
</div>

<style>
	.dice-overlay {
		position: fixed;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		pointer-events: none;
		z-index: 95;
	}
	.dice-row {
		display: flex;
		gap: 0.8rem;
		flex-wrap: wrap;
		justify-content: center;
		max-width: 80vw;
	}
	.die {
		width: 4rem;
		height: 4rem;
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--panel-2);
		border: 2px solid var(--gold);
		color: var(--text);
		font-family: var(--font-heading);
		font-size: 1.6rem;
		font-weight: 700;
		box-shadow: 0 0 24px -4px var(--gold);
		animation: spin 0.5s linear infinite;
	}
	.die.settled {
		animation: settle 0.35s ease-out;
	}
	.die.crit {
		border-color: var(--good);
		box-shadow: 0 0 24px 4px var(--good);
		color: var(--good);
	}
	.die.fumble {
		border-color: var(--hp);
		box-shadow: 0 0 24px 4px var(--hp);
		color: var(--hp);
	}
	@keyframes spin {
		0% {
			transform: rotate(0deg) scale(1);
		}
		50% {
			transform: rotate(180deg) scale(1.08);
		}
		100% {
			transform: rotate(360deg) scale(1);
		}
	}
	@keyframes settle {
		0% {
			transform: scale(1.4);
		}
		60% {
			transform: scale(0.9);
		}
		100% {
			transform: scale(1);
		}
	}
</style>
