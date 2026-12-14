<script lang="ts">
	import type { ActionEconomyKind, TurnState } from '$lib/api/generated';

	type Props = {
		turn: TurnState;
		movementMaxDm: number;
		onUse: (kind: ActionEconomyKind, value: boolean) => void;
		onMove: (dm: number) => void;
	};
	let { turn, movementMaxDm, onUse, onMove }: Props = $props();

	let metres = $state(1.5);

	const slots: { kind: ActionEconomyKind; label: string; mark: string }[] = [
		{ kind: 'action', label: 'Ação', mark: '●' },
		{ kind: 'bonus', label: 'Ação Bônus', mark: '▲' },
		{ kind: 'reaction', label: 'Reação', mark: '⟲' }
	];

	const movementLeft = $derived(Math.max(0, movementMaxDm - turn.movement_used_dm));

	function spendMove(): void {
		const dm = Math.round(metres * 10);
		if (dm > 0) onMove(dm);
	}
</script>

<div class="economy">
	{#each slots as s (s.kind)}
		<button class="slot" class:used={turn[s.kind]} onclick={() => onUse(s.kind, !turn[s.kind])}>
			<span class="mark">{s.mark}</span>
			{s.label}
		</button>
	{/each}
	<div class="move">
		<span class="small">Movimento: {(movementLeft / 10).toLocaleString('pt-BR')} m restantes</span>
		<div class="row">
			<input type="number" min="0" step="0.5" bind:value={metres} aria-label="Metros a gastar" />
			<button onclick={spendMove}>Gastar</button>
		</div>
	</div>
</div>

<style>
	.economy {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		align-items: center;
	}
	.slot {
		background: var(--panel-2);
	}
	.slot.used {
		opacity: 0.4;
		text-decoration: line-through;
	}
	.mark {
		color: var(--gold);
		margin-right: 0.2rem;
	}
	.move {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}
	.move input {
		width: 5rem;
	}
</style>
