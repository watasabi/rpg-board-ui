<script lang="ts">
	import type { Ability } from '$lib/api/generated';
	import { ABILITY_LABEL, ABILITY_SHORT } from '$lib/labels';
	import { formatSigned } from '$lib/format';

	type Props = {
		ability: Ability;
		score: number;
		modifier: number;
		saveBonus: number;
		saveProficient: boolean;
		onCheck: () => void;
		onSave: () => void;
	};
	let { ability, score, modifier, saveBonus, saveProficient, onCheck, onSave }: Props = $props();
</script>

<div class="ability">
	<button class="check" onclick={onCheck} title="Teste de {ABILITY_LABEL[ability]}">
		<span class="short">{ABILITY_SHORT[ability]}</span>
		<span class="mod">{formatSigned(modifier)}</span>
		<span class="score">{score}</span>
	</button>
	<button class="save" class:prof={saveProficient} onclick={onSave} title="Salvaguarda de {ABILITY_LABEL[ability]}">
		Salv. {formatSigned(saveBonus)}
	</button>
</div>

<style>
	.ability {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		background: var(--panel-2);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0.4rem;
	}
	.check {
		display: grid;
		grid-template-columns: auto 1fr auto;
		align-items: center;
		gap: 0.3rem;
		background: none;
		border: none;
		padding: 0;
		color: var(--text);
		cursor: pointer;
	}
	.short {
		font-size: 0.75rem;
		color: var(--muted);
	}
	.mod {
		font-family: var(--font-heading);
		font-size: 1.4rem;
		color: var(--gold);
		text-align: center;
	}
	.score {
		font-size: 0.8rem;
		color: var(--muted);
	}
	.save {
		font-size: 0.75rem;
		padding: 0.1rem 0.3rem;
		background: none;
		border: 1px dashed var(--border);
		color: var(--muted);
	}
	.save.prof {
		color: var(--text);
		border-style: solid;
	}
</style>
