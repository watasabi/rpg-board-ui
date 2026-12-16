<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { act, roll, saveBuild } from '$lib/actions';
	import { ApiError } from '$lib/api/client';
	import type {
		AbilityScore,
		ActionEconomyKind,
		CharacterAction,
		CharacterSheet,
		CurrencyUnit,
		Feature,
		RollKind,
		RollOutcome,
		D20Mode,
		Ability,
		Skill,
		SpellDef
	} from '$lib/api/generated';
	import AbilityTile from '$lib/components/AbilityTile.svelte';
	import ActionEconomyBar from '$lib/components/ActionEconomyBar.svelte';
	import AttackCard from '$lib/components/AttackCard.svelte';
	import ConditionBadge from '$lib/components/ConditionBadge.svelte';
	import DiceAnimation from '$lib/components/DiceAnimation.svelte';
	import HpBar from '$lib/components/HpBar.svelte';
	import ResourcePips from '$lib/components/ResourcePips.svelte';
	import RollCard from '$lib/components/RollCard.svelte';
	import RollPromptModal from '$lib/components/RollPromptModal.svelte';
	import RuleText from '$lib/components/RuleText.svelte';
	import SlotPips from '$lib/components/SlotPips.svelte';
	import SpellRow from '$lib/components/SpellRow.svelte';
	import { ABILITIES, ABILITY_LABEL, SKILL_ABILITY, SKILL_LABEL, SKILLS } from '$lib/labels';
	import { formatCoins, formatDm, formatGrams, formatSigned } from '$lib/format';
	import { characters } from '$lib/stores/characters.svelte';
	import { compendium } from '$lib/stores/compendium.svelte';

	type Tab = 'acoes' | 'magias' | 'inventario' | 'caracteristicas' | 'pericias' | 'efeitos' | 'notas';
	const TABS: { id: Tab; label: string }[] = [
		{ id: 'acoes', label: 'Ações' },
		{ id: 'magias', label: 'Magias' },
		{ id: 'inventario', label: 'Inventário' },
		{ id: 'caracteristicas', label: 'Características' },
		{ id: 'pericias', label: 'Perícias' },
		{ id: 'efeitos', label: 'Efeitos' },
		{ id: 'notas', label: 'Notas' }
	];

	const id = $derived(page.params.id ?? '');
	const entry = $derived(characters.get(id));
	const sheet = $derived<CharacterSheet | undefined>(entry?.full);
	const comp = $derived(compendium.ready ? compendium.all : null);

	let tab = $state<Tab>('acoes');
	let error = $state<string | null>(null);
	let rolls = $state<RollOutcome[]>([]);
	let restOpen = $state(false);
	let restDice = $state<Record<string, number>>({});
	let notes = $state('');
	let addQuery = $state('');
	let customName = $state('');
	let convertAmount = $state(1);
	let convertFrom = $state<CurrencyUnit>('pc');
	let convertTo = $state<CurrencyUnit>('po');

	onMount(() => {
		void characters.load(id).then(() => {
			notes = characters.get(id)?.full?.build.notes ?? '';
		});
	});

	async function run(fn: () => Promise<void>): Promise<void> {
		error = null;
		try {
			await fn();
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Falha ao aplicar a ação.';
		}
	}

	function apply(action: CharacterAction): Promise<void> {
		return run(() => act(id, action));
	}

	// -- Rolagens: prompt de vantagem/desvantagem/bônus, depois animação dos dados --
	type RollPrompt = { label: string; showMode: boolean; defaultMode: D20Mode; adv: string[]; dis: string[] };
	let pendingRoll = $state<RollPrompt | null>(null);
	let rollModeChoice = $state<D20Mode>('normal');
	let rollBonusChoice = $state(0);
	let animatingOutcome = $state<RollOutcome | null>(null);
	let resolvePending: ((v: { mode: D20Mode; bonus: number } | null) => void) | null = null;

	function askRollMode(p: RollPrompt): Promise<{ mode: D20Mode; bonus: number } | null> {
		return new Promise((resolve) => {
			resolvePending = resolve;
			rollModeChoice = p.defaultMode;
			rollBonusChoice = 0;
			pendingRoll = p;
		});
	}
	function confirmRoll(): void {
		const r = resolvePending;
		pendingRoll = null;
		resolvePending = null;
		r?.({ mode: rollModeChoice, bonus: rollBonusChoice });
	}
	function cancelRoll(): void {
		const r = resolvePending;
		pendingRoll = null;
		resolvePending = null;
		r?.(null);
	}
	function onAnimationDone(): void {
		if (animatingOutcome) {
			rolls = [animatingOutcome, ...rolls].slice(0, 6);
			animatingOutcome = null;
		}
	}

	type RollOpts = { showMode?: boolean; defaultMode?: D20Mode | null; adv?: string[]; dis?: string[] };
	async function rollKind(kind: RollKind, label: string, opts: RollOpts = {}): Promise<void> {
		await run(async () => {
			const showMode = opts.showMode ?? true;
			const defaultMode = opts.defaultMode ?? 'normal';
			const choice = await askRollMode({ label, showMode, defaultMode, adv: opts.adv ?? [], dis: opts.dis ?? [] });
			if (!choice) return;
			const mode = showMode ? choice.mode : (opts.defaultMode ?? null);
			const out = await roll(id, { kind, mode, bonus: choice.bonus ? BigInt(choice.bonus) : null, visibility: 'public' });
			animatingOutcome = out;
		});
	}

	const rollAbility = (ability: Ability) => rollKind({ kind: 'ability', ability }, `Teste de ${ABILITY_LABEL[ability]}`);
	const rollSave = (ability: Ability) =>
		rollKind({ kind: 'save', ability, purpose: 'none' }, `Salvaguarda de ${ABILITY_LABEL[ability]}`);
	const rollSkill = (skill: Skill) => rollKind({ kind: 'skill', skill }, `Teste de ${SKILL_LABEL[skill]}`);

	function spellDef(spellId: string): SpellDef | undefined {
		return comp?.spells[spellId];
	}

	/** Compêndio ids de armas com a propriedade Arremesso. */
	const thrownItemIds = $derived.by(() => {
		const out = new Set<string>();
		if (!comp) return out;
		for (const it of Object.values(comp.items)) {
			if (it?.weapon?.properties.some((p) => p.id === 'arremesso')) out.add(it.id);
		}
		return out;
	});

	function attackIsThrown(a: { id: string }): boolean {
		const inv = sheet?.state.inventory.find((i) => i.uid === a.id);
		return inv?.item.kind === 'compendium' && thrownItemIds.has(inv.item.id);
	}

	const meleeRangedAttacks = $derived((sheet?.attacks ?? []).filter((a) => !attackIsThrown(a)));
	const thrownAttacks = $derived((sheet?.attacks ?? []).filter((a) => attackIsThrown(a)));

	/** Magias conhecidas com Tempo de Conjuração = Ação Bônus. */
	const bonusActionSpells = $derived(
		(sheet?.build.spells ?? []).filter((sp) => spellDef(sp.spell_id)?.casting_time.kind === 'bonus')
	);

	/** Itens do inventário "usáveis": têm cargas rastreadas ou são itens mágicos. */
	const usableItems = $derived(
		(sheet?.state.inventory ?? []).filter((it) => {
			if (it.charges !== null) return true;
			return it.item.kind === 'compendium' && comp?.items[it.item.id]?.kind === 'magic';
		})
	);

	function useItemCharge(uid: string, charges: number | null): void {
		if (charges === null || charges <= 0) return;
		void apply({ type: 'update_item', uid, equipped: null, attuned: null, charges: charges - 1, notes: null, qty: null });
	}

	type SpellRowEntry = { spellId: string; classId: string; def: SpellDef; prepared: boolean | null };
	/**
	 * Agrupa por círculo (0 = truques) para a aba Magias: as escolhidas pelo
	 * jogador (`build.spells`) e as sempre preparadas por característica
	 * (`always_prepared_spells`, ex.: Magias do Domínio da Vida), sem duplicar.
	 */
	const spellsByLevel = $derived.by(() => {
		const groups = new Map<number, SpellRowEntry[]>();
		const seen = new Set<string>();
		for (const sp of sheet?.build.spells ?? []) {
			const def = spellDef(sp.spell_id);
			if (!def) continue;
			seen.add(sp.spell_id);
			const list = groups.get(def.level) ?? [];
			list.push({ spellId: sp.spell_id, classId: sp.class_id, def, prepared: sp.prepared });
			groups.set(def.level, list);
		}
		for (const [classId, spellId] of sheet?.always_prepared_spells ?? []) {
			if (seen.has(spellId)) continue;
			const def = spellDef(spellId);
			if (!def) continue;
			const list = groups.get(def.level) ?? [];
			list.push({ spellId, classId, def, prepared: null });
			groups.set(def.level, list);
		}
		return [...groups.entries()].sort((a, b) => a[0] - b[0]);
	});

	function circleLabel(level: number): string {
		return level === 0 ? 'Truques' : `${level}º Círculo`;
	}

	function levelsAvailable(level: number, pact: boolean): number[] {
		const s = sheet;
		if (!s) return [];
		const out: number[] = [];
		for (let lv = level; lv <= 9; lv++) {
			if (pact) {
				if (s.pact && s.pact.slot_level >= lv && s.pact.slots > s.state.pact_slots_spent) out.push(lv);
			} else {
				const max = Number(Object.values(s.spellcasting)[0]?.slots[lv - 1] ?? 0);
				if (max > s.state.slots_spent[lv - 1]) out.push(lv);
			}
		}
		return out;
	}

	const classEntries = $derived(sheet?.build.classes ?? []);
	const totalLevel = $derived(classEntries.reduce((a, c) => a + c.level, 0));

	/** Características concedidas pelas classes até o nível atual. */
	const classFeatures = $derived.by(() => {
		if (!comp || !sheet) return [] as { source: string; feature: Feature }[];
		const out: { source: string; feature: Feature }[] = [];
		for (const c of sheet.build.classes) {
			const def = comp.classes[c.class_id];
			if (!def) continue;
			for (const f of def.features) if (f.level <= c.level) out.push({ source: def.name, feature: f });
			const sub = def.subclasses.find((s) => s.id === c.subclass_id);
			if (sub) for (const f of sub.features) if (f.level <= c.level) out.push({ source: sub.name, feature: f });
		}
		return out;
	});

	const speciesFeatures = $derived.by(() => {
		if (!comp || !sheet) return [] as { source: string; feature: Feature }[];
		const sp = comp.species[sheet.build.species.id];
		if (!sp) return [];
		const lin = sp.lineages.find((l) => l.id === sheet.build.species.lineage);
		const list = [...sp.features, ...(lin?.features ?? [])];
		return list.map((f) => ({ source: sp.name, feature: f }));
	});

	/** Características ativáveis (Grant::Toggle) das classes. */
	const toggles = $derived(
		classFeatures.flatMap(({ feature }) =>
			feature.grants.flatMap((g) => (g.kind === 'toggle' ? [{ name: feature.name, effect: g.effect, cost: g.cost }] : []))
		)
	);

	function toggleActive(effectId: string): boolean {
		return sheet?.state.effects.some((e) => e.effect.id === effectId && e.active) ?? false;
	}

	const resourceEntries = $derived(Object.entries(sheet?.resources ?? {}).filter(([, r]) => r !== undefined));

	const addCandidates = $derived.by(() => {
		if (!comp) return [];
		const q = addQuery.trim();
		if (!q) return [];
		const needle = q.toLowerCase();
		return Object.values(comp.items)
			.filter((it): it is NonNullable<typeof it> => it !== undefined && it.name.toLowerCase().includes(needle))
			.slice(0, 12);
	});

	function itemName(ref: CharacterSheet['state']['inventory'][number]['item']): string {
		if (ref.kind === 'custom') return ref.name;
		return comp?.items[ref.id]?.name ?? ref.id;
	}

	function currencyTotal(): string {
		if (!sheet) return '';
		return formatCoins(sheet.state.currency);
	}

	async function saveNotes(): Promise<void> {
		const e = characters.get(id);
		if (!e?.full || e.version === undefined) return;
		await run(async () => {
			await saveBuild(id, e.version ?? 0, { ...e.full!.build, notes });
		});
	}

	function rollSpell(spell: SpellDef, slot: number): void {
		if (spell.attack) {
			void rollKind({ kind: 'spell_attack', spell_id: spell.id }, `Ataque de Magia: ${spell.name}`, attackModeOpts());
		} else if (spell.damage) {
			void rollKind(
				{ kind: 'spell_damage', spell_id: spell.id, slot, critical: false },
				`Dano de ${spell.name}`,
				{ showMode: false }
			);
		} else if (spell.heal) {
			void rollKind({ kind: 'heal', spell_id: spell.id, slot }, `Cura de ${spell.name}`, { showMode: false });
		}
	}

	/** Modo padrão e fontes de vantagem/desvantagem calculadas pelo servidor para ataques. */
	function attackModeOpts(): RollOpts {
		const rm = sheet?.roll_modes['attack'];
		return { defaultMode: rm?.mode ?? 'normal', adv: rm?.advantage_sources ?? [], dis: rm?.disadvantage_sources ?? [] };
	}

	function setTab(t: Tab): void {
		tab = t;
	}

	function abilityScore(a: Ability): AbilityScore | undefined {
		return sheet?.abilities[a];
	}

	function shortRest(): void {
		const dice: number[] = [];
		for (const c of classEntries) {
			const hd = comp?.classes[c.class_id]?.hit_die ?? 0;
			const n = Number(restDice[c.class_id] ?? 0);
			for (let i = 0; i < n; i++) dice.push(hd);
		}
		restOpen = false;
		void apply({ type: 'short_rest', hit_dice: dice });
	}

	function ability(a: Ability): string {
		return ABILITY_LABEL[a];
	}
</script>

{#if !sheet}
	{#if entry?.summary}
		<section class="panel">
			<h1>{entry.summary.name}</h1>
			<p class="muted">Você só tem acesso ao resumo desta ficha.</p>
			<p>PV {Number(entry.summary.hp_current)}/{Number(entry.summary.hp_max)} · CA {Number(entry.summary.ac)}</p>
		</section>
	{:else}
		<p class="muted">Carregando ficha…</p>
	{/if}
{:else}
	{@const s = sheet}
	<div class="sheet">
		<aside class="left panel">
			<h1>{s.build.name || 'Sem nome'}</h1>
			<p class="small muted">
				{classEntries.map((c) => `${comp?.classes[c.class_id]?.name ?? c.class_id} ${c.level}`).join(' / ')}
			</p>
			<HpBar
				current={Number(s.state.hp_current)}
				max={Number(s.hp_max)}
				temp={Number(s.state.hp_temp)}
				dead={s.state.dead}
				stable={s.state.stable}
				deathSaves={s.state.death_saves}
				onAction={apply}
				onDeathRoll={() =>
					rollKind({ kind: 'save', ability: 'con', purpose: 'death' }, 'Salvaguarda contra Morte')}
			/>
			<div class="stats">
				<div><span class="muted small">CA</span><strong>{Number(s.ac)}</strong></div>
				<div><span class="muted small">Iniciativa</span><strong>{formatSigned(s.initiative)}</strong></div>
				<div><span class="muted small">Deslocamento</span><strong>{formatDm(Number(s.speed_dm.walk ?? 0))}</strong></div>
				<div><span class="muted small">Proficiência</span><strong>{formatSigned(s.proficiency_bonus)}</strong></div>
				<div><span class="muted small">Percepção passiva</span><strong>{Number(s.passive_perception)}</strong></div>
			</div>
			<label class="inline">
				<input
					type="checkbox"
					checked={s.state.inspiration}
					onchange={(ev) => apply({ type: 'set_inspiration', value: (ev.currentTarget as HTMLInputElement).checked })}
				/>
				Inspiração Heroica
			</label>
			<div class="abilities">
				{#each ABILITIES as a (a)}
					{@const sc = abilityScore(a)}
					{#if sc}
						<AbilityTile
							ability={a}
							score={Number(sc.score)}
							modifier={Number(sc.modifier)}
							saveBonus={Number(s.saves[a]?.bonus ?? 0)}
							saveProficient={s.saves[a]?.proficient ?? false}
							onCheck={() => rollAbility(a)}
							onSave={() => rollSave(a)}
						/>
					{/if}
				{/each}
			</div>
			<div class="rests">
				<button class="ghost" onclick={() => (restOpen = !restOpen)}>Descanso Curto</button>
				<button class="ghost" onclick={() => apply({ type: 'long_rest' })}>Descanso Longo</button>
			</div>
			{#if restOpen}
				<div class="rest-box panel">
					<p class="small">Dados de Vida a gastar:</p>
					{#each classEntries as c (c.class_id)}
						<label class="inline">
							d{comp?.classes[c.class_id]?.hit_die ?? '?'} {comp?.classes[c.class_id]?.name ?? c.class_id}
							<input type="number" min="0" max={c.level} bind:value={restDice[c.class_id]} />
						</label>
					{/each}
					<button class="primary" onclick={shortRest}>Confirmar</button>
				</div>
			{/if}
		</aside>

		<section class="center">
			<nav class="tabs">
				{#each TABS as t (t.id)}
					<button class:active={tab === t.id} onclick={() => setTab(t.id)}>{t.label}</button>
				{/each}
			</nav>

			{#if error}<p class="error small">{error}</p>{/if}
			{#if s.warnings.length}
				<div class="banner warn">
					{#each s.warnings as w, i (i)}<p class="small">{w}</p>{/each}
				</div>
			{/if}

			{#if tab === 'acoes'}
				<ActionEconomyBar
					turn={s.state.turn}
					movementMaxDm={Number(s.speed_dm.walk ?? 0)}
					onUse={(kind: ActionEconomyKind, value) => apply({ type: 'use_action_economy', kind, value })}
					onMove={(dm) => apply({ type: 'move_dm', dm })}
				/>
				<h3>Ações</h3>
				<div class="cards">
					{#each meleeRangedAttacks as atk (atk.id)}
						<AttackCard
							attack={atk}
							onAttack={() => rollKind({ kind: 'attack', attack_id: atk.id }, `Ataque: ${atk.name}`, attackModeOpts())}
							onDamage={(critical) =>
								rollKind({ kind: 'damage', attack_id: atk.id, critical }, `Dano: ${atk.name}`, { showMode: false })}
						/>
					{/each}
					{#if meleeRangedAttacks.length === 0}<p class="muted">Nenhum ataque equipado.</p>{/if}
				</div>
				{#if thrownAttacks.length}
					<h3>Arremessar</h3>
					<div class="cards">
						{#each thrownAttacks as atk (atk.id)}
							<AttackCard
								attack={atk}
								onAttack={() => rollKind({ kind: 'attack', attack_id: atk.id }, `Ataque: ${atk.name}`, attackModeOpts())}
								onDamage={(critical) =>
									rollKind({ kind: 'damage', attack_id: atk.id, critical }, `Dano: ${atk.name}`, { showMode: false })}
							/>
						{/each}
					</div>
				{/if}
				{#if bonusActionSpells.length}
					<h3>Ações Bônus</h3>
					{#each bonusActionSpells as sp (sp.spell_id)}
						{@const def = spellDef(sp.spell_id)}
						{#if def}
							<SpellRow
								spell={def}
								castLevels={levelsAvailable(def.level, false)}
								prepared={sp.prepared}
								onCast={(slot) => apply({ type: 'cast_spell', spell_id: def.id, slot, pact: false })}
								onRoll={(slot) => rollSpell(def, slot)}
							/>
						{/if}
					{/each}
				{/if}
				{#if usableItems.length}
					<h3>Itens Usáveis</h3>
					<ul class="list">
						{#each usableItems as it (it.uid)}
							<li>
								<span>{itemName(it.item)}{#if it.charges !== null} <span class="small muted">({it.charges} carga{it.charges === 1 ? '' : 's'})</span>{/if}</span>
								{#if it.charges !== null}
									<button class="ghost" disabled={it.charges <= 0} onclick={() => useItemCharge(it.uid, it.charges)}>Usar</button>
								{/if}
							</li>
						{/each}
					</ul>
				{/if}
				{#if toggles.length}
					<h3>Características ativáveis</h3>
					<div class="cards">
						{#each toggles as t (t.effect.id)}
							<button
								class:active={toggleActive(t.effect.id)}
								onclick={() => apply({ type: 'toggle_feature', effect_id: t.effect.id, active: !toggleActive(t.effect.id) })}
							>
								{t.name}{#if t.cost} <span class="small muted">({t.cost[1]} {t.cost[0]})</span>{/if}
							</button>
						{/each}
					</div>
				{/if}
				{#if resourceEntries.length}
					<h3>Recursos</h3>
					{#each resourceEntries as [key, r] (key)}
						{#if r}
							<ResourcePips
								name={r.name}
								max={Number(r.max)}
								used={Number(r.used)}
								onSpend={() => apply({ type: 'use_resource', id: key, amount: 1 })}
								onRestore={() => apply({ type: 'restore_resource', id: key, amount: 1 })}
							/>
						{/if}
					{/each}
				{/if}
			{:else if tab === 'magias'}
				{#if s.state.concentration}
					<div class="banner magic">
						Concentração: {spellDef(s.state.concentration.spell_id)?.name ?? s.state.concentration.spell_id}
						<button class="ghost" onclick={() => apply({ type: 'end_concentration' })}>Encerrar</button>
					</div>
				{/if}
				{#each Object.entries(s.spellcasting) as [, sc] (sc?.class_id)}
					{#if sc}
						<h3>{comp?.classes[sc.class_id]?.name ?? sc.class_id} · CD {Number(sc.dc)} · Ataque {formatSigned(sc.attack_bonus)}</h3>
						{#each sc.slots as max, i (i)}
							{#if max > 0}
								<SlotPips
									name={`Círculo ${i + 1}`}
									level={i + 1}
									max={max}
									used={s.state.slots_spent[i]}
									onSpend={() => apply({ type: 'spend_slot', level: i + 1, pact: false })}
									onRestore={() => apply({ type: 'recover_slot', level: i + 1, pact: false })}
								/>
							{/if}
						{/each}
					{/if}
				{/each}
				{#if s.pact}
					<SlotPips
						name={`Pacto (${s.pact.slots}× círculo ${s.pact.slot_level})`}
						level={s.pact.slot_level}
						max={s.pact.slots}
						used={s.state.pact_slots_spent}
						onSpend={() => apply({ type: 'spend_slot', level: s.pact!.slot_level, pact: true })}
						onRestore={() => apply({ type: 'recover_slot', level: s.pact!.slot_level, pact: true })}
					/>
				{/if}
				{#each spellsByLevel as [level, entries] (level)}
					<h3>{circleLabel(level)}</h3>
					{#each entries as e (e.spellId)}
						<SpellRow
							spell={e.def}
							castLevels={levelsAvailable(e.def.level, false)}
							prepared={e.prepared}
							onCast={(slot) => apply({ type: 'cast_spell', spell_id: e.def.id, slot, pact: false })}
							onRoll={(slot) => rollSpell(e.def, slot)}
						/>
					{/each}
				{/each}
				{#if spellsByLevel.length === 0}<p class="muted">Nenhuma magia conhecida.</p>{/if}
			{:else if tab === 'inventario'}
				<p class="small">
					Peso {formatGrams(Number(s.total_weight_g))} de {formatGrams(Number(s.carry_capacity_g))} ·
					Moedas: {currencyTotal()}
				</p>
				<table class="inv">
					<thead><tr><th>Item</th><th>Qtd</th><th>Peso</th><th>Equipado</th><th>Sintonizado</th><th></th></tr></thead>
					<tbody>
						{#each s.state.inventory as it (it.uid)}
							<tr>
								<td>{itemName(it.item)}</td>
								<td>
									<input
										type="number"
										min="1"
										value={it.qty}
										onchange={(ev) => apply({ type: 'update_item', uid: it.uid, equipped: null, attuned: null, charges: null, notes: null, qty: Number((ev.currentTarget as HTMLInputElement).value) })}
									/>
								</td>
								<td>{it.item.kind === 'compendium' ? formatGrams(Number(comp?.items[it.item.id]?.weight_g ?? 0) * it.qty) : formatGrams(Number(it.item.weight_g) * it.qty)}</td>
								<td><input type="checkbox" checked={it.equipped} onchange={() => apply({ type: 'update_item', uid: it.uid, equipped: !it.equipped, attuned: null, charges: null, notes: null, qty: null })} /></td>
								<td><input type="checkbox" checked={it.attuned} onchange={() => apply({ type: 'update_item', uid: it.uid, equipped: null, attuned: !it.attuned, charges: null, notes: null, qty: null })} /></td>
								<td><button class="ghost" onclick={() => apply({ type: 'remove_item', uid: it.uid, qty: it.qty })}>Remover</button></td>
							</tr>
						{/each}
					</tbody>
				</table>
				<h3>Adicionar do compêndio</h3>
				<input placeholder="Buscar item" bind:value={addQuery} />
				<ul class="list">
					{#each addCandidates as c (c.id)}
						<li>
							{c.name}
							<button class="ghost" onclick={() => apply({ type: 'add_item', item: { kind: 'compendium', id: c.id }, qty: 1 })}>Adicionar</button>
						</li>
					{/each}
				</ul>
				<h3>Item personalizado</h3>
				<form
					class="inline"
					onsubmit={(ev) => {
						ev.preventDefault();
						const name = customName.trim();
						if (!name) return;
						customName = '';
						void apply({
							type: 'add_item',
							item: { kind: 'custom', name, weight_g: 0n, cost_pc: 0n, text: '', ac_bonus: 0n, attack_bonus: 0n, attunement: false, max_charges: null },
							qty: 1
						});
					}}
				>
					<input placeholder="Nome" bind:value={customName} />
					<button class="ghost">Adicionar</button>
				</form>
				<h3>Moedas</h3>
				<form
					class="inline"
					onsubmit={(ev) => {
						ev.preventDefault();
						void apply({ type: 'convert_currency', from: convertFrom, to: convertTo, amount: BigInt(convertAmount) });
					}}
				>
					<input type="number" min="1" bind:value={convertAmount} />
					<select bind:value={convertFrom}>{#each ['pc', 'pp', 'pe', 'po', 'pl'] as u (u)}<option value={u}>{u}</option>{/each}</select>
					→
					<select bind:value={convertTo}>{#each ['pc', 'pp', 'pe', 'po', 'pl'] as u (u)}<option value={u}>{u}</option>{/each}</select>
					<button class="ghost">Converter</button>
				</form>
			{:else if tab === 'caracteristicas'}
				{#each [...classFeatures, ...speciesFeatures] as f, i (i)}
					<article class="feature panel">
						<header><strong>{f.feature.name}</strong> <span class="small muted">{f.source}</span></header>
						<RuleText text={f.feature.text} />
					</article>
				{/each}
				{#each s.build.feats as pick, i (i)}
					{@const feat = comp?.feats[pick.feat_id]}
					{#if feat}
						<article class="feature panel">
							<header><strong>{feat.name}</strong> <span class="small muted">Talento</span></header>
							<RuleText text={feat.text} />
						</article>
					{/if}
				{/each}
				{#if Object.keys(s.resources).length}
					<h3>Recursos</h3>
					{#each resourceEntries as [key, r] (key)}
						{#if r}
							<ResourcePips
								name={r.name}
								max={Number(r.max)}
								used={Number(r.used)}
								onSpend={() => apply({ type: 'use_resource', id: key, amount: 1 })}
								onRestore={() => apply({ type: 'restore_resource', id: key, amount: 1 })}
							/>
						{/if}
					{/each}
				{/if}
			{:else if tab === 'pericias'}
				<table class="skills">
					<thead><tr><th>Salvaguarda</th><th>Bônus</th></tr></thead>
					<tbody>
						{#each ABILITIES as a (a)}
							<tr>
								<td><button class="link" onclick={() => rollSave(a)}>{ability(a)}{s.saves[a]?.proficient ? ' ●' : ''}</button></td>
								<td>{formatSigned(s.saves[a]?.bonus ?? 0)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
				<table class="skills">
					<thead><tr><th>Perícia</th><th>Atributo</th><th>Bônus</th></tr></thead>
					<tbody>
						{#each SKILLS as sk (sk)}
							{@const e = s.skills[sk]}
							<tr>
								<td>
									<button class="link" onclick={() => rollSkill(sk)}>{SKILL_LABEL[sk]}</button>
									{#if e?.expertise}<span class="badge">Especialização</span>{:else if e?.proficient}<span class="badge">●</span>{/if}
								</td>
								<td>{ABILITY_LABEL[SKILL_ABILITY[sk]]}</td>
								<td>{formatSigned(e?.bonus ?? 0)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{:else if tab === 'efeitos'}
				<h3>Exaustão</h3>
				<div class="inline">
					<button class="ghost" onclick={() => apply({ type: 'set_exhaustion', level: Math.max(0, s.state.exhaustion - 1) })}>−</button>
					<strong>{s.state.exhaustion}</strong>
					<button class="ghost" onclick={() => apply({ type: 'set_exhaustion', level: Math.min(6, s.state.exhaustion + 1) })}>+</button>
				</div>
				<h3>Condições</h3>
				<div class="cards">
					{#each s.state.conditions as c (c.condition_id)}
						<ConditionBadge id={c.condition_id} rounds={c.rounds} onRemove={() => apply({ type: 'remove_condition', condition_id: c.condition_id })} />
					{/each}
				</div>
				{#if comp}
					<select onchange={(ev) => { const v = (ev.currentTarget as HTMLSelectElement).value; if (v) void apply({ type: 'apply_condition', condition_id: v, rounds: null }); }}>
						<option value="">+ Aplicar condição…</option>
						{#each Object.values(comp.conditions) as cd (cd?.id)}{#if cd}<option value={cd.id}>{cd.name}</option>{/if}{/each}
					</select>
				{/if}
				<h3>Efeitos ativos</h3>
				<ul class="list">
					{#each s.state.effects as e (e.uid)}
						<li>
							<label class="inline">
								<input type="checkbox" checked={e.active} onchange={() => apply({ type: 'toggle_effect', uid: e.uid, active: !e.active })} />
								{e.source_label}
							</label>
							<button class="ghost" onclick={() => apply({ type: 'remove_effect', uid: e.uid })}>Remover</button>
						</li>
					{/each}
				</ul>
			{:else if tab === 'notas'}
				<textarea class="notes-area" rows="28" bind:value={notes}></textarea>
				<button class="primary" onclick={saveNotes}>Salvar notas</button>
			{/if}
		</section>

		<aside class="right">
			{#if entry?.campaignId}
				<a href={`/campaigns/${entry.campaignId}`} class="button ghost">Abrir mesa</a>
			{/if}
			<h3>Rolagens</h3>
			{#each rolls as r, i (i)}
				<RollCard outcome={r} />
			{/each}
			{#if rolls.length === 0}<p class="muted small">Nenhuma rolagem ainda.</p>{/if}
			<a class="button ghost" href={`/characters/${id}/edit`}>Editar</a>
			<a class="button ghost" href={`/characters/${id}/level-up`}>Subir de nível</a>
		</aside>
	</div>
{/if}

{#if pendingRoll}
	<RollPromptModal
		label={pendingRoll.label}
		showMode={pendingRoll.showMode}
		adv={pendingRoll.adv}
		dis={pendingRoll.dis}
		mode={rollModeChoice}
		bonus={rollBonusChoice}
		onModeChange={(m) => (rollModeChoice = m)}
		onBonusChange={(b) => (rollBonusChoice = b)}
		onConfirm={confirmRoll}
		onCancel={cancelRoll}
	/>
{/if}
{#if animatingOutcome}
	<DiceAnimation terms={animatingOutcome.result.terms} onDone={onAnimationDone} />
{/if}

<style>
	.sheet {
		display: grid;
		grid-template-columns: 270px 1fr 260px;
		gap: 1rem;
	}
	.stats {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.4rem;
		margin: 0.6rem 0;
	}
	.stats div {
		display: flex;
		flex-direction: column;
	}
	.abilities {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.4rem;
		margin-top: 0.6rem;
	}
	.rests {
		display: flex;
		gap: 0.4rem;
		margin-top: 0.6rem;
	}
	.tabs {
		display: flex;
		flex-wrap: wrap;
		gap: 0.3rem;
		margin-bottom: 0.6rem;
	}
	.tabs button.active {
		border-color: var(--gold);
		color: var(--gold);
	}
	.notes-area {
		width: 100%;
		box-sizing: border-box;
		font-family: inherit;
		font-size: 0.95rem;
		background: var(--bg);
		color: var(--text);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0.6rem;
		resize: vertical;
	}
	.cards {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}
	.feature header {
		margin-bottom: 0.4rem;
	}
	.banner {
		padding: 0.5rem 0.8rem;
		border-radius: 6px;
		margin-bottom: 0.6rem;
	}
	.banner.warn {
		background: #3d2d14;
		color: var(--warn);
	}
	.banner.magic {
		background: #2b1f3d;
		color: var(--magic);
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		margin: 0.4rem 0 1rem;
	}
	th,
	td {
		text-align: left;
		padding: 0.25rem 0.4rem;
		border-bottom: 1px solid var(--border);
	}
	.inline {
		display: flex;
		align-items: center;
		gap: 0.4rem;
		flex-wrap: wrap;
	}
	.list {
		list-style: none;
		padding: 0;
	}
	.list li {
		display: flex;
		justify-content: space-between;
		gap: 0.5rem;
		padding: 0.25rem 0;
	}
	.link {
		background: none;
		border: none;
		color: var(--text);
		padding: 0;
		cursor: pointer;
		text-decoration: underline dotted;
	}
	.rest-box {
		margin-top: 0.6rem;
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
	}
	.right {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}
	@media (max-width: 1100px) {
		.sheet {
			grid-template-columns: 1fr;
		}
	}
</style>
