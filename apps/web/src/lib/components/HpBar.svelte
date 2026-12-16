<script lang="ts">
	import type { CharacterAction, DamageType, DeathSaves } from '$lib/api/generated';
	import { DAMAGE_LABEL, DAMAGE_TYPES } from '$lib/labels';

	type Props = {
		current: number;
		max: number;
		temp: number;
		dead: boolean;
		stable: boolean;
		deathSaves: DeathSaves | null;
		onAction: (action: CharacterAction) => void;
	};
	let { current, max, temp, dead, stable, deathSaves, onAction }: Props = $props();

	let amount = $state(0);
	let dtype = $state<DamageType | ''>('');
	let critical = $state(false);
	/** Origem opcional (arma/magia/habilidade), só para o histórico de combate mostrar com o quê. */
	let source = $state('');

	const frac = (v: number) => (max > 0 ? Math.min(100, Math.max(0, (v / max) * 100)) : 0);
	const hpPct = $derived(frac(current));
	const tempPct = $derived(frac(temp));
	const atZero = $derived(current === 0 && !dead);

	function amountValue(): number {
		return Math.max(0, Math.floor(amount || 0));
	}

	function sourceValue(): string | null {
		const s = source.trim();
		return s || null;
	}

	function damage(): void {
		const n = amountValue();
		if (n === 0) return;
		onAction({ type: 'damage', amount: BigInt(n), dtype: dtype || null, critical, source: sourceValue() });
		amount = 0;
	}

	function heal(): void {
		const n = amountValue();
		if (n === 0) return;
		onAction({ type: 'heal', amount: BigInt(n), source: sourceValue() });
		amount = 0;
	}

	function setTemp(): void {
		onAction({ type: 'set_temp_hp', amount: BigInt(amountValue()) });
		amount = 0;
	}
</script>

<div class="hp">
	<div class="hp-bar" role="meter" aria-valuemin="0" aria-valuemax={max} aria-valuenow={current}>
		<div class="fill" style:width="{hpPct}%"></div>
		<div class="temp" style:width="{tempPct}%"></div>
		<span class="label">{current} / {max}{temp > 0 ? ` (+${temp} temp.)` : ''}</span>
	</div>

	<div class="row hp-controls">
		<input type="number" min="0" bind:value={amount} aria-label="Quantidade" />
		<select bind:value={dtype} aria-label="Tipo de dano">
			<option value="">Tipo…</option>
			{#each DAMAGE_TYPES as t (t)}
				<option value={t}>{DAMAGE_LABEL[t]}</option>
			{/each}
		</select>
		<input class="source" placeholder="Origem (ex.: Espada Longa)" bind:value={source} aria-label="Origem do dano/cura" />
		<label class="small"><input type="checkbox" bind:checked={critical} /> Crítico</label>
		<button class="danger" onclick={damage}>Dano</button>
		<button onclick={heal}>Cura</button>
		<button class="ghost" onclick={setTemp}>PV temp.</button>
	</div>

	{#if dead}
		<span class="badge hp-state">Morto</span>
	{:else if atZero && deathSaves}
		<div class="row death">
			<span class="badge hp-state">{stable ? 'Estável' : 'Inconsciente'}</span>
			<span class="small">Sucessos</span>
			{#each [0, 1, 2] as i (i)}
				<span class="pip" class:on={i < deathSaves.successes}></span>
			{/each}
			<span class="small">Falhas</span>
			{#each [0, 1, 2] as i (i)}
				<span class="pip bad" class:on={i < deathSaves.failures}></span>
			{/each}
			{#if !stable}
				<button onclick={() => onAction({ type: 'death_save_manual', success: true })}>+1 sucesso</button>
				<button class="danger" onclick={() => onAction({ type: 'death_save_manual', success: false })}>+1 falha</button>
			{/if}
		</div>
	{/if}
</div>

<style>
	.hp-controls {
		margin-top: 0.4rem;
		flex-wrap: wrap;
	}
	.hp-controls input[type='number'] {
		width: 5rem;
	}
	.hp-controls .source {
		width: 11rem;
	}
	.hp-state {
		margin-top: 0.4rem;
	}
	.death {
		margin-top: 0.4rem;
		flex-wrap: wrap;
	}
	.pip.bad.on {
		background: var(--hp);
		border-color: var(--hp);
	}
</style>
