<script lang="ts">
	import type { ChoiceDef, Compendium, Skill } from '$lib/api/generated';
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
	/** Escolhas de atributo com mais de 1 ponto (ex.: Aumento no Valor de Atributo) permitem
	 * repetir o mesmo valor (+2 num único atributo), então usam um stepper em vez de caixas de
	 * marcar — `selected` pode ter ids repetidos. */
	const repeatable = $derived(choice.options.kind === 'abilities' && count > 1);
	const SKILL_SOURCES = new Set(['skills', 'any_skill']);
	const options = $derived.by(() => {
		let resolved = filterOptions(resolveOptions(choice.options, comp, ctx), query);
		if (SKILL_SOURCES.has(choice.options.kind)) {
			// Não ofereça de novo uma perícia já concedida por outra fonte (antecedente, escolha da
			// classe etc.), a menos que seja a própria seleção atual deste controle.
			resolved = resolved.filter((o) => selected.includes(o.value) || !(ctx.skills ?? []).includes(o.value as Skill));
		}
		if (choice.options.kind === 'feats') {
			// Idem para talentos: não ofereça de novo um talento já escolhido em outra fonte (o
			// talento de origem do antecedente, outro Aumento no Valor de Atributo etc.), a menos
			// que o próprio talento permita repetição ou seja a seleção atual deste controle.
			resolved = resolved.filter(
				(o) => selected.includes(o.value) || !(ctx.feats ?? []).includes(o.value) || comp.feats[o.value]?.repeatable
			);
		}
		if (choice.options.kind === 'spells') {
			// Não ofereça de novo uma magia já conhecida de nível anterior (ex.: ao subir de
			// nível, só as magias novas ficam disponíveis para escolha aqui).
			resolved = resolved.filter((o) => selected.includes(o.value) || !(ctx.spells ?? []).includes(o.value));
		}
		if (choice.options.kind === 'any_language' || (choice.options.kind === 'ids' && choice.options.ids_kind === 'language')) {
			// Nem um idioma que o personagem já sabe por outra fonte.
			resolved = resolved.filter((o) => selected.includes(o.value) || !(ctx.languages ?? []).includes(o.value));
		}
		return resolved;
	});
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

	function countOf(value: string): number {
		return selected.filter((v) => v === value).length;
	}
	function addPoint(value: string): void {
		if (selected.length < count) onChange([...selected, value]);
	}
	function removePoint(value: string): void {
		const idx = selected.lastIndexOf(value);
		if (idx === -1) return;
		onChange([...selected.slice(0, idx), ...selected.slice(idx + 1)]);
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

{#snippet stepperRow(o: ChoiceOption)}
	{@const n = countOf(o.value)}
	<div class="stepper-row">
		<button type="button" disabled={n === 0} onclick={() => removePoint(o.value)} aria-label={`Remover ponto de ${o.label}`}>−</button>
		<span class="stepper-label">{o.label}{n > 0 ? ` (+${n})` : ''}</span>
		<button type="button" disabled={full} onclick={() => addPoint(o.value)} aria-label={`Adicionar ponto em ${o.label}`}>+</button>
	</div>
{/snippet}

<fieldset class="choice">
	<legend>{choice.label} <span class="small muted">({selected.length}/{count})</span></legend>
	{#if repeatable}
		<p class="muted small">Distribua {count} pontos entre os atributos; pode colocar os dois no mesmo.</p>
		<div class="opts">
			{#each options as o (o.value)}
				{@render stepperRow(o)}
			{/each}
		</div>
	{:else}
		<input type="search" placeholder="Filtrar…" bind:value={query} aria-label="Filtrar opções" />
		{#each groups as [label, opts] (label ?? '_')}
			{#if label}<p class="group-label">{label}</p>{/if}
			<div class="opts">
				{#each opts as o (o.value)}
					{@render optionRow(o)}
				{/each}
			</div>
		{/each}
	{/if}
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
	.stepper-row {
		display: flex;
		align-items: center;
		gap: 0.4rem;
	}
	.stepper-row button {
		background: var(--panel-2);
		color: var(--text);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		width: 1.6rem;
		height: 1.6rem;
		line-height: 1;
		cursor: pointer;
	}
	.stepper-row button:disabled {
		opacity: 0.4;
		cursor: default;
	}
	.stepper-label {
		min-width: 10rem;
	}
</style>
