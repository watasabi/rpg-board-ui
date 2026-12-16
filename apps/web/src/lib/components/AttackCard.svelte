<script lang="ts">
	import type { AttackEntry } from '$lib/api/generated';
	import { DAMAGE_LABEL } from '$lib/labels';
	import { formatSigned } from '$lib/format';
	import KeywordChip from './KeywordChip.svelte';
	import { describeKeyword } from '$lib/keywords';

	type Props = {
		attack: AttackEntry;
		onAttack: () => void;
		onDamage: (critical: boolean) => void;
	};
	let { attack, onAttack, onDamage }: Props = $props();
	const mastery = $derived(attack.mastery ? describeKeyword('rule', attack.mastery) : null);
</script>

<div class="attack panel">
	<div class="head">
		<strong>{attack.name}</strong>
		<span class="small muted">{attack.range === 'melee' ? 'Corpo a corpo' : 'À distância'}</span>
		{#if !attack.proficient}<span class="badge warn">Sem proficiência</span>{/if}
	</div>
	<div class="stats">
		<span class="hit">{formatSigned(Number(attack.attack_bonus))}</span>
		<span class="dmg">{attack.damage_formula} {DAMAGE_LABEL[attack.dtype]}</span>
		{#if attack.mastery}
			<KeywordChip kind="rule" id={attack.mastery} label={mastery?.title ?? attack.mastery} />
		{/if}
	</div>
	<div class="row">
		<button class="primary" onclick={onAttack}>Atacar</button>
		<button onclick={() => onDamage(false)}>Dano</button>
		<button class="danger" onclick={() => onDamage(true)}>Dano crítico</button>
	</div>
</div>

<style>
	.attack {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
	}
	.head {
		display: flex;
		gap: 0.5rem;
		align-items: baseline;
		flex-wrap: wrap;
	}
	.stats {
		display: flex;
		gap: 0.6rem;
		align-items: center;
		flex-wrap: wrap;
	}
	.hit {
		font-family: var(--font-heading);
		font-size: 1.3rem;
		color: var(--gold);
	}
</style>
