<script lang="ts">
	import { rollFormula } from '$lib/actions';
	import { ApiError } from '$lib/api/client';
	import type { RollResult } from '$lib/api/generated';

	let formula = $state('1d20');
	let result = $state<RollResult | null>(null);
	let error = $state<string | null>(null);
	let busy = $state(false);

	async function roll(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		busy = true;
		error = null;
		try {
			result = await rollFormula(formula.trim());
		} catch (err) {
			result = null;
			error = err instanceof ApiError ? err.message : 'Não foi possível rolar.';
		} finally {
			busy = false;
		}
	}
</script>

<form class="tray" onsubmit={roll}>
	<input bind:value={formula} aria-label="Fórmula" placeholder="2d6+3" />
	<button class="primary" disabled={busy || !formula.trim()}>Rolar</button>
	{#if result}<span class="res">{Number(result.total)}</span>{/if}
	{#if error}<span class="error small">{error}</span>{/if}
</form>

<style>
	.tray {
		display: flex;
		gap: 0.4rem;
		align-items: center;
		flex-wrap: wrap;
	}
	.tray input {
		flex: 1;
		min-width: 6rem;
	}
	.res {
		font-family: var(--font-heading);
		font-size: 1.3rem;
		color: var(--gold);
	}
</style>
