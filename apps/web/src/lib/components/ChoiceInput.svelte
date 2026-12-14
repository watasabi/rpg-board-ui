<script lang="ts">
	import type { ChoiceDef, Compendium } from '$lib/api/generated';
	import { choiceCount, filterOptions, resolveOptions, type ChoiceContext } from '$lib/choices';

	type Props = {
		choice: ChoiceDef;
		comp: Compendium;
		ctx?: ChoiceContext;
		selected: string[];
		onChange: (next: string[]) => void;
	};
	let { choice, comp, ctx = {}, selected, onChange }: Props = $props();

	let query = $state('');
	const count = $derived(choiceCount(choice));
	const options = $derived(filterOptions(resolveOptions(choice.options, comp, ctx), query));
	const full = $derived(count > 1 && selected.length >= count);

	function toggle(value: string): void {
		if (selected.includes(value)) onChange(selected.filter((v) => v !== value));
		else if (count === 1) onChange([value]);
		else if (!full) onChange([...selected, value]);
	}
</script>

<fieldset class="choice">
	<legend>{choice.label} <span class="small muted">({selected.length}/{count})</span></legend>
	<input type="search" placeholder="Filtrar…" bind:value={query} aria-label="Filtrar opções" />
	<div class="opts">
		{#each options as o (o.value)}
			{@const on = selected.includes(o.value)}
			<label class="opt" title={o.hint}>
				<input
					type={count === 1 ? 'radio' : 'checkbox'}
					name={choice.id}
					checked={on}
					disabled={!on && full}
					onchange={() => toggle(o.value)}
				/>
				{o.label}
			</label>
		{/each}
	</div>
</fieldset>

<style>
	.choice {
		border: 1px solid var(--border);
		border-radius: 6px;
		padding: 0.5rem 0.7rem;
	}
	legend {
		color: var(--gold);
		font-family: Georgia, serif;
	}
	.opts {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
		gap: 0.2rem 0.6rem;
		margin-top: 0.4rem;
		max-height: 18rem;
		overflow-y: auto;
	}
	.opt {
		display: flex;
		gap: 0.3rem;
		align-items: center;
	}
</style>
