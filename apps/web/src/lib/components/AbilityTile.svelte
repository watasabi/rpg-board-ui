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
	};
	let { ability, score, modifier, saveBonus, saveProficient }: Props = $props();
</script>

<div class="ability">
	<div class="check" title="{ABILITY_LABEL[ability]}">
		<span class="short">{ABILITY_SHORT[ability]}</span>
		<span class="mod">{formatSigned(modifier)}</span>
		<span class="score">{score}</span>
	</div>
	<div class="save" class:prof={saveProficient} title="Salvaguarda de {ABILITY_LABEL[ability]}">
		Salv. {formatSigned(saveBonus)}
	</div>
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
		color: var(--text);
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
