<script lang="ts">
	import type { D20Mode } from '$lib/api/generated';

	type Props = {
		label: string;
		showMode: boolean;
		adv: string[];
		dis: string[];
		mode: D20Mode;
		bonus: number;
		onModeChange: (m: D20Mode) => void;
		onBonusChange: (b: number) => void;
		onConfirm: () => void;
		onCancel: () => void;
	};
	let { label, showMode, adv, dis, mode, bonus, onModeChange, onBonusChange, onConfirm, onCancel }: Props = $props();

	function onKey(ev: KeyboardEvent): void {
		if (ev.key === 'Escape') onCancel();
		else if (ev.key === 'Enter') onConfirm();
	}
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop-wrap">
	<button type="button" class="backdrop" aria-label="Fechar" onclick={onCancel}></button>
	<div class="prompt panel" role="dialog" aria-label={label} tabindex="-1">
		<h3>{label}</h3>
		{#if showMode}
			<div class="modes" role="radiogroup" aria-label="Modo da rolagem">
				<button type="button" class:active={mode === 'advantage'} onclick={() => onModeChange('advantage')}>Vantagem</button>
				<button type="button" class:active={mode === 'normal'} onclick={() => onModeChange('normal')}>Normal</button>
				<button type="button" class:active={mode === 'disadvantage'} onclick={() => onModeChange('disadvantage')}>Desvantagem</button>
			</div>
			{#if adv.length}<p class="small muted">Vantagem por: {adv.join(', ')}</p>{/if}
			{#if dis.length}<p class="small muted">Desvantagem por: {dis.join(', ')}</p>{/if}
		{/if}
		<label class="field">
			Bônus manual
			<input
				type="number"
				value={bonus}
				onchange={(ev) => onBonusChange(Number((ev.currentTarget as HTMLInputElement).value) || 0)}
			/>
		</label>
		<div class="row actions">
			<button type="button" onclick={onCancel}>Cancelar</button>
			<button type="button" class="primary" onclick={onConfirm}>Rolar</button>
		</div>
	</div>
</div>

<style>
	.backdrop-wrap {
		position: fixed;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 90;
	}
	.backdrop {
		position: absolute;
		inset: 0;
		background: #000a;
		border: none;
		padding: 0;
		cursor: default;
	}
	.prompt {
		position: relative;
		width: min(22rem, 90vw);
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	.prompt h3 {
		margin: 0;
	}
	.modes {
		display: flex;
		gap: 0.3rem;
	}
	.modes button {
		flex: 1;
	}
	.modes button.active {
		background: var(--gold);
		color: var(--on-accent);
		border-color: var(--gold);
	}
	.field {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		color: var(--muted);
		font-size: 0.9rem;
	}
	.field input {
		width: 100%;
	}
	.actions {
		justify-content: flex-end;
	}
</style>
