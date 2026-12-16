<script lang="ts">
	import type { ChoiceDef, Compendium } from '$lib/api/generated';
	import { choiceCount, filterOptions, resolveOptions, type ChoiceContext, type ChoiceOption } from '$lib/choices';
	import { tooltips } from '$lib/stores/tooltips.svelte';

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
	/** Agrupar por `hint` só ajuda quando a lista é de magias (círculo); outras escolhas ficam numa lista só. */
	const grouped = $derived(choice.options.kind === 'spells');
	const groups = $derived.by(() => {
		if (!grouped) return [[null, options] as [string | null, ChoiceOption[]]];
		const map = new Map<string, ChoiceOption[]>();
		for (const o of options) {
			const key = o.hint || '—';
			map.set(key, [...(map.get(key) ?? []), o]);
		}
		const order = (k: string) => (k === 'Truque' ? -1 : Number.parseInt(k, 10) || 0);
		return [...map.entries()].sort((a, b) => order(a[0]) - order(b[0])) as [string | null, ChoiceOption[]][];
	});

	function toggle(value: string): void {
		if (selected.includes(value)) onChange(selected.filter((v) => v !== value));
		else if (count === 1) onChange([value]);
		else if (!full) onChange([...selected, value]);
	}

	function onEnter(ev: MouseEvent, tip: ChoiceOption['tip']): void {
		if (!tip) return;
		const r = (ev.currentTarget as HTMLElement).getBoundingClientRect();
		tooltips.hoverStart(0, tip, r.left, r.bottom);
	}
</script>

{#snippet optionRow(o: ChoiceOption)}
	{@const on = selected.includes(o.value)}
	<label class="opt" class:hoverable={Boolean(o.tip)} onmouseenter={(ev) => onEnter(ev, o.tip)} onmouseleave={() => tooltips.hoverLeave()}>
		<input
			type={count === 1 ? 'radio' : 'checkbox'}
			name={choice.id}
			checked={on}
			disabled={!on && full}
			onchange={() => toggle(o.value)}
		/>
		{o.label}{#if o.hint && !grouped}<span class="hint">{o.hint}</span>{/if}
	</label>
{/snippet}

<fieldset class="choice">
	<legend>{choice.label} <span class="small muted">({selected.length}/{count})</span></legend>
	<input type="search" placeholder="Filtrar…" bind:value={query} aria-label="Filtrar opções" />
	{#each groups as [label, opts] (label ?? '_')}
		{#if label}<p class="group-label">{label}</p>{/if}
		<div class="opts">
			{#each opts as o (o.value)}
				{@render optionRow(o)}
			{/each}
		</div>
	{/each}
</fieldset>

<style>
	.choice {
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0.5rem 0.7rem;
	}
	legend {
		color: var(--gold);
		font-family: var(--font-heading);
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
		border-radius: var(--radius-sm);
		padding: 0.1rem 0.2rem;
	}
	.opt.hoverable {
		cursor: help;
		border-bottom: 1px dotted transparent;
	}
	.opt.hoverable:hover {
		background: var(--panel-2);
		border-bottom-color: var(--gold);
	}
	.hint {
		color: var(--muted);
		font-size: 0.82em;
	}
	.group-label {
		color: var(--gold);
		font-family: var(--font-heading);
		font-size: 0.88rem;
		margin: 0.5rem 0 0;
	}
</style>
