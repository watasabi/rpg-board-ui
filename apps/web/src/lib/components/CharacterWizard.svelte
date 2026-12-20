<script lang="ts">
	import type { Ability, AbilityMethod, CharacterBuild, ChoiceDef, ClassDef, Compendium, Feature, Skill } from '$lib/api/generated';
	import type { PreviewResponse } from '$lib/api/wire';
	import { previewCharacter, rollFormula } from '$lib/actions';
	import {
		buildChoices,
		choiceAtLevel,
		choiceSelection,
		classOf,
		classSpells,
		featuresAtLevel,
		featChoiceSelection,
		languageChoice,
		masteryChoice,
		masteryCount,
		maxCircle,
		missingPicks,
		POINT_BUY_TOTAL,
		pointBuySpent,
		setBackgroundFeat,
		setChoice,
		setFeatChoice,
		speciesFeatures,
		spellChoice,
		syncHp,
		type StepKey
	} from '$lib/build';
	import { choiceCount, languageNames, toolNames } from '$lib/choices';
	import { ABILITIES, ABILITY_LABEL, ALIGNMENTS, SKILL_LABEL } from '$lib/labels';
	import { formatDm, formatGoldPc, formatSigned } from '$lib/format';
	import ChoiceInput from './ChoiceInput.svelte';
	import RuleText from './RuleText.svelte';

	type Props = {
		comp: Compendium;
		initial: CharacterBuild;
		submitLabel: string;
		/** Ficha já existente: o equipamento inicial não muda mais nada nela. */
		editing?: boolean;
		onSubmit: (build: CharacterBuild) => Promise<void>;
	};
	let { comp, initial, submitLabel, editing = false, onSubmit }: Props = $props();

	const STANDARD = [15, 14, 13, 12, 10, 8];

	function byName<T extends { name: string }>(a: T, b: T): number {
		return a.name.localeCompare(b.name, 'pt-BR');
	}
	function sorted<T extends { name: string }>(m: { [key: string]: T | undefined }): T[] {
		return Object.values(m).filter((v): v is T => v !== undefined).sort(byName);
	}
	function errorMessage(e: unknown): string {
		return e instanceof Error ? e.message : 'Erro inesperado';
	}

	const classList = sorted(comp.classes);
	const speciesList = sorted(comp.species);
	const backgroundList = sorted(comp.backgrounds);

	let build = $state<CharacterBuild>($state.snapshot(initial));
	let step = $state(0);
	let submitting = $state(false);
	let submitError = $state<string | null>(null);

	function bonusFor(value: number): Ability | '' {
		const hit = Object.entries(build.background.bonuses).find(([, n]) => n === value);
		return hit ? (hit[0] as Ability) : '';
	}
	let bonusMode = $state<'a' | 'b'>(Object.keys(build.background.bonuses).length === 3 ? 'b' : 'a');
	let bonusA = $state<Ability | ''>(bonusFor(2));
	let bonusB = $state<Ability | ''>(bonusFor(1));
	let rolled = $state<number[]>([]);
	let rolling = $state(false);

	const cls = $derived<ClassDef | undefined>(classOf(comp, build, 0));
	const bg = $derived(comp.backgrounds[build.background.id]);
	const sp = $derived(comp.species[build.species.id]);
	const level = $derived(build.classes[0]?.level ?? 1);
	const ready = $derived(Boolean(build.classes[0]?.class_id && build.species.id && build.background.id));
	/** Classes que conjuram, com o nível de cada uma. */
	const casters = $derived(
		build.classes.flatMap((e) => {
			const c = comp.classes[e.class_id];
			return c?.spellcasting ? [{ cls: c, level: e.level }] : [];
		})
	);

	const steps = $derived.by(() => {
		const list: { key: StepKey; label: string }[] = [
			{ key: 'classe', label: 'Classe' },
			{ key: 'origem', label: 'Origem' },
			{ key: 'atributos', label: 'Atributos' }
		];
		if (!editing) list.push({ key: 'equipamento', label: 'Equipamento' });
		if (casters.length > 0) list.push({ key: 'magias', label: 'Magias' });
		list.push({ key: 'detalhes', label: 'Detalhes' }, { key: 'niveis', label: 'Níveis' });
		return list;
	});
	const current = $derived(steps[Math.min(step, steps.length - 1)]);

	let preview = $state<PreviewResponse | null>(null);
	const missing = $derived(ready ? missingPicks(comp, build) : []);
	const missingIn = (key: StepKey): number => missing.filter((m) => m.step === key).reduce((n, m) => n + m.missing, 0);

	const skillCtx = $derived({
		skills: [
			...(cls ? choiceSelection(build, cls.skill_choice.id) : []),
			...(bg?.skills ?? []),
			...build.feats.flatMap((pick) => {
				const feat = comp.feats[pick.feat_id];
				if (!feat) return [];
				return feat.choices
					.filter((c) => c.options.kind === 'skills' || c.options.kind === 'any_skill')
					.flatMap((c) => featChoiceSelection(build, pick.source, pick.feat_id, c.id));
			})
		] as Skill[],
		// Talentos já escolhidos em qualquer fonte (antecedente, espécie, ASI de classe), para não
		// oferecer de novo um talento não-repetível (ex.: pegar "Iniciado em Magia" pelo
		// antecedente e de novo pela escolha de Versátil do Humano).
		feats: build.feats.map((pick) => pick.feat_id),
		languages: preview?.sheet.languages ?? ['comum']
	});

	// Prévia: o servidor é a única fonte dos derivados. Respostas antigas são descartadas.
	let previewError = $state<string | null>(null);
	let previewing = $state(false);
	let previewSeq = 0;
	$effect(() => {
		const snapshot = JSON.stringify(build);
		if (!ready) {
			preview = null;
			previewError = null;
			return;
		}
		const seq = ++previewSeq;
		const timer = setTimeout(async () => {
			previewing = true;
			try {
				const res = await previewCharacter(JSON.parse(snapshot) as CharacterBuild);
				if (seq === previewSeq) {
					preview = res;
					previewError = null;
				}
			} catch (e) {
				if (seq === previewSeq) previewError = errorMessage(e);
			} finally {
				if (seq === previewSeq) previewing = false;
			}
		}, 300);
		return () => clearTimeout(timer);
	});

	const issues = $derived(preview?.issues ?? []);
	const hasError = $derived(issues.some((i) => i.severity === 'error'));
	const canSubmit = $derived(ready && preview !== null && !hasError && !previewing && !submitting && build.name.trim().length > 0);

	/** Remove escolhas, talentos e magias que deixaram de valer após uma mudança de classe, nível ou origem. */
	function pruneChoices(): void {
		const allowed = buildChoices(comp, build).map((p) => p.choice);
		const valid = new Set(allowed.map((c) => c.id));
		for (const k of Object.keys(build.choices)) {
			if (!valid.has(k)) delete build.choices[k];
		}
		// Ao baixar o nível, sobram opções que ele não libera mais (ex.: Invocações Místicas).
		for (const choice of allowed) {
			const picked = build.choices[choice.id];
			if (!picked || choice.options.kind !== 'ids' || choice.options.ids_kind !== 'option') continue;
			const ids = choice.options.ids;
			build.choices[choice.id] = picked.filter((id) => ids.includes(id)).slice(0, choiceCount(choice));
		}
		// Em multiclasse as maestrias se somam.
		const masteries = build.classes.reduce((n, e) => n + (comp.classes[e.class_id] ? masteryCount(comp.classes[e.class_id]!, e.level) : 0), 0);
		build.weapon_masteries = build.weapon_masteries.slice(0, masteries);
		build.feats = build.feats.filter((f) => f.source === 'background' || valid.has(f.source));
		syncHp(build);
	}

	function pickClass(id: string): void {
		const previous = build.classes[0].class_id;
		build.classes[0].class_id = id;
		build.classes[0].subclass_id = null;
		build.weapon_masteries = [];
		build.spells = build.spells.filter((p) => p.class_id !== previous);
		pruneChoices();
	}

	function setLevel(n: number): void {
		const L = Math.min(20, Math.max(1, Math.floor(n) || 1));
		build.classes[0].level = L;
		if (cls && L < cls.subclass_level) build.classes[0].subclass_id = null;
		pruneChoices();
	}

	function pickSubclass(id: string): void {
		build.classes[0].subclass_id = id || null;
		pruneChoices();
	}

	function pickBackground(id: string): void {
		build.background = { id, bonuses: {} };
		bonusA = '';
		bonusB = '';
		build.feats = build.feats.filter((f) => f.source !== 'background');
		const b = comp.backgrounds[id];
		if (b) setBackgroundFeat(build, b.feat);
		pruneChoices();
	}

	function applyBonuses(): void {
		const abilities = bg?.abilities ?? [];
		const next: { [key in Ability]?: number } = {};
		if (bonusMode === 'b') {
			for (const a of abilities) next[a] = 1;
		} else {
			if (bonusA) next[bonusA] = 2;
			if (bonusB && bonusB !== bonusA) next[bonusB] = (next[bonusB] ?? 0) + 1;
		}
		build.background.bonuses = next;
	}

	function pickSpecies(id: string): void {
		build.species.id = id;
		build.species.lineage = null;
		const s = comp.species[id];
		if (s && !s.sizes.includes(build.species.size)) build.species.size = s.sizes[0] ?? 'medio';
		pruneChoices();
	}

	function setMethod(m: AbilityMethod): void {
		build.ability_method = m;
		if (m === 'standard') build.base_scores = [15, 14, 13, 12, 10, 8];
		else if (m === 'point_buy') build.base_scores = [8, 8, 8, 8, 8, 8];
		else if (m === 'rolled') build.base_scores = [10, 10, 10, 10, 10, 10];
		rolled = [];
	}

	function pointBuyAdjust(i: number, delta: number): void {
		const next = build.base_scores[i] + delta;
		if (next < 8 || next > 15) return;
		const scores = [...build.base_scores];
		scores[i] = next;
		if (pointBuySpent(scores) > POINT_BUY_TOTAL) return;
		build.base_scores[i] = next;
	}

	async function rollSix(): Promise<void> {
		rolling = true;
		try {
			const res = await Promise.all(Array.from({ length: 6 }, () => rollFormula('4d6kh3')));
			rolled = res.map((r) => Number(r.total));
		} catch (e) {
			submitError = errorMessage(e);
		} finally {
			rolling = false;
		}
	}

	const pbRemaining = $derived(POINT_BUY_TOTAL - pointBuySpent([...build.base_scores]));

	function setStartingClass(v: 'a' | 'b'): void {
		build.starting_equipment.class = v;
	}
	function setStartingBackground(v: 'a' | 'b'): void {
		build.starting_equipment.background = v;
	}

	function equipList(qtys: { item_id: string; qty: number }[]): string {
		return qtys.map((q) => `${q.qty}× ${comp.items[q.item_id]?.name ?? q.item_id}`).join(', ');
	}

	function setSpells(classId: string, cantrip: boolean, ids: string[]): void {
		const old = new Set(classSpells(comp, build, classId, cantrip));
		build.spells = build.spells
			.filter((p) => p.class_id !== classId || !old.has(p.spell_id))
			.concat(ids.map((spell_id) => ({ spell_id, class_id: classId, prepared: !cantrip })));
	}

	const featSources = $derived([...new Set(build.feats.map((f) => f.source))].filter((s) => s !== 'background'));
</script>

{#snippet choiceBlock(c: ChoiceDef, owner: ClassDef | undefined = cls, ownerLevel: number = level)}
	<ChoiceInput
		choice={owner ? choiceAtLevel(c, owner, ownerLevel) : c}
		comp={comp}
		ctx={skillCtx}
		selected={choiceSelection(build, c.id)}
		onChange={(ids) => setChoice(build, c, ids)}
	/>
{/snippet}

{#snippet featureBlock(f: Feature, owner: ClassDef | undefined = cls, ownerLevel: number = level)}
	<div class="feature-block">
		<strong>{f.name}</strong>
		<RuleText text={f.text} />
		{#each f.choices as c (c.id)}
			{@render choiceBlock(c, owner, ownerLevel)}
		{/each}
	</div>
{/snippet}

{#snippet featChoices(source: string)}
	{#each build.feats.filter((f) => f.source === source) as pick, i (i)}
		{@const feat = comp.feats[pick.feat_id]}
		{#if feat && feat.choices.length > 0}
			<div class="feat-block">
				<strong>{feat.name}</strong>
				{#each feat.choices as c (c.id)}
					<ChoiceInput
						choice={c}
						comp={comp}
						ctx={skillCtx}
						selected={featChoiceSelection(build, source, pick.feat_id, c.id)}
						onChange={(ids) => setFeatChoice(build, source, pick.feat_id, c.id, ids)}
					/>
				{/each}
			</div>
		{/if}
	{/each}
{/snippet}

<div class="wizard">
	<nav class="steps" aria-label="Etapas">
		{#each steps as s, i (s.key)}
			<button type="button" class:active={i === step} class:done={i < step} onclick={() => (step = i)}>
				{i + 1}. {s.label}{#if editing && missingIn(s.key) > 0}<span class="missing" title="Escolhas que faltam"> • faltam {missingIn(s.key)}</span>{/if}
			</button>
		{/each}
	</nav>

	<div class="layout">
		<section class="main">
			{#if current.key === 'classe'}
				<h2>Classe</h2>
				<div class="class-grid">
					{#each classList as c (c.id)}
						<button type="button" class="class-card" class:selected={build.classes[0].class_id === c.id} onclick={() => pickClass(c.id)}>
							<strong>{c.name}</strong>
							<span>Dado de Vida d{c.hit_die} · {'all_of' in c.primary ? c.primary.all_of.map((a) => ABILITY_LABEL[a]).join(' e ') : c.primary.any_of.map((a) => ABILITY_LABEL[a]).join(' ou ')}</span>
						</button>
					{/each}
				</div>

				{#if cls}
					<label class="field">
						Nível (1–20)
						<input type="number" min="1" max="20" value={level} onchange={(e) => setLevel(Number(e.currentTarget.value))} />
					</label>

					<h3>Perícias da classe</h3>
					{@render choiceBlock(cls.skill_choice)}

					{#if masteryCount(cls, level) > 0}
						<h3>Maestria em arma</h3>
						<ChoiceInput
							choice={masteryChoice(comp, masteryCount(cls, level))}
							comp={comp}
							selected={build.weapon_masteries}
							onChange={(ids) => (build.weapon_masteries = ids)}
						/>
					{/if}

					{#each cls.tool_choices as c (c.id)}
						{@render choiceBlock(c)}
					{/each}

					{#if featuresAtLevel(cls, 1, build.classes[0].subclass_id).length > 0}
						<h3>Características de nível 1</h3>
						{#each featuresAtLevel(cls, 1, build.classes[0].subclass_id) as f (f.id)}
							{@render featureBlock(f)}
						{/each}
					{/if}
				{/if}
			{:else if current.key === 'origem'}
				<h2>Origem</h2>
				<label class="field">
					Antecedente
					<select value={build.background.id} onchange={(e) => pickBackground(e.currentTarget.value)}>
						<option value="">Escolha…</option>
						{#each backgroundList as b (b.id)}
							<option value={b.id}>{b.name}</option>
						{/each}
					</select>
				</label>

				{#if bg}
					<p class="muted">Perícias: {bg.skills.map((s) => SKILL_LABEL[s]).join(' e ')}. O bônus de atributo do antecedente é escolhido na etapa Atributos.</p>

					{#if bg.feat}
						{@const originFeat = comp.feats[bg.feat]}
						<h3>Talento de origem: {originFeat?.name ?? bg.feat}</h3>
						{#if originFeat?.text}<RuleText text={originFeat.text} />{/if}
						{@render featChoices('background')}
					{/if}

					{#if 'options' in bg.tool}
						{@render choiceBlock(bg.tool)}
					{/if}
				{/if}

				<label class="field">
					Espécie
					<select value={build.species.id} onchange={(e) => pickSpecies(e.currentTarget.value)}>
						<option value="">Escolha…</option>
						{#each speciesList as s (s.id)}
							<option value={s.id}>{s.name}</option>
						{/each}
					</select>
				</label>
				{#if sp}
					{#if sp.lineages.length > 0}
						<label class="field">
							Linhagem
							<select value={build.species.lineage ?? ''} onchange={(e) => { build.species.lineage = e.currentTarget.value || null; pruneChoices(); }}>
								<option value="">Nenhuma</option>
								{#each sp.lineages as l (l.id)}
									<option value={l.id}>{l.name}</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if sp.sizes.length > 1}
						<label class="field">
							Tamanho
							<select bind:value={build.species.size}>
								{#each sp.sizes as z (z)}
									<option value={z}>{z}</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if speciesFeatures(comp, build).length > 0}
						<h3>Traços</h3>
						{#each speciesFeatures(comp, build) as f (f.id)}
							{@render featureBlock(f)}
						{/each}
					{/if}
				{/if}

				<h3>Idiomas</h3>
				<p class="muted">Você já sabe Comum. Escolha mais dois.</p>
				{@render choiceBlock(languageChoice(comp))}
			{:else if current.key === 'atributos'}
				<h2>Atributos</h2>
				<div class="method">
					<label><input type="radio" name="method" value="standard" checked={build.ability_method === 'standard'} onchange={() => setMethod('standard')} /> Padrão</label>
					<label><input type="radio" name="method" value="point_buy" checked={build.ability_method === 'point_buy'} onchange={() => setMethod('point_buy')} /> Compra por pontos</label>
					<label><input type="radio" name="method" value="rolled" checked={build.ability_method === 'rolled'} onchange={() => setMethod('rolled')} /> Rolagem</label>
					<label><input type="radio" name="method" value="manual" checked={build.ability_method === 'manual'} onchange={() => setMethod('manual')} /> Manual</label>
				</div>

				{#if build.ability_method === 'standard'}
					{#each ABILITIES as a, i (a)}
						<div class="ability-row">
							<span>{ABILITY_LABEL[a]}</span>
							<select value={build.base_scores[i]} onchange={(e) => (build.base_scores[i] = Number(e.currentTarget.value))}>
								{#each STANDARD.filter((v) => v === build.base_scores[i] || !build.base_scores.includes(v)) as v (v)}
									<option value={v}>{v}</option>
								{/each}
							</select>
						</div>
					{/each}
				{:else if build.ability_method === 'point_buy'}
					<p class="muted">Pontos restantes: {pbRemaining} de {POINT_BUY_TOTAL}</p>
					{#each ABILITIES as a, i (a)}
						<div class="ability-row">
							<span>{ABILITY_LABEL[a]}</span>
							<button type="button" onclick={() => pointBuyAdjust(i, -1)} disabled={build.base_scores[i] <= 8}>−</button>
							<strong>{build.base_scores[i]}</strong>
							<button type="button" onclick={() => pointBuyAdjust(i, 1)} disabled={build.base_scores[i] >= 15}>+</button>
						</div>
					{/each}
				{:else if build.ability_method === 'rolled'}
					<button type="button" onclick={rollSix} disabled={rolling}>{rolling ? 'Rolando…' : 'Rolar 6×'}</button>
					{#if rolled.length > 0}
						<p class="muted">Resultados: {rolled.join(', ')}</p>
						{#each ABILITIES as a, i (a)}
							<div class="ability-row">
								<span>{ABILITY_LABEL[a]}</span>
								<select value={build.base_scores[i]} onchange={(e) => (build.base_scores[i] = Number(e.currentTarget.value))}>
									{#each rolled as v, j (j)}
										<option value={v}>{v}</option>
									{/each}
								</select>
							</div>
						{/each}
					{/if}
				{:else}
					{#each ABILITIES as a, i (a)}
						<div class="ability-row">
							<span>{ABILITY_LABEL[a]}</span>
							<input type="number" min="1" max="30" bind:value={build.base_scores[i]} />
						</div>
					{/each}
				{/if}

				{#if bg}
					<h3>Bônus de antecedente ({bg.name})</h3>
					<div class="bonus-box">
						<div class="mode">
							<label><input type="radio" name="bonus-mode" value="a" bind:group={bonusMode} onchange={applyBonuses} /> +2 / +1 em dois atributos</label>
							<label><input type="radio" name="bonus-mode" value="b" bind:group={bonusMode} onchange={applyBonuses} /> +1 em cada um dos três</label>
						</div>
						{#if bonusMode === 'a'}
							<label class="field">
								+2 em
								<select bind:value={bonusA} onchange={applyBonuses}>
									<option value="">—</option>
									{#each bg.abilities as a (a)}
										<option value={a}>{ABILITY_LABEL[a]}</option>
									{/each}
								</select>
							</label>
							<label class="field">
								+1 em
								<select bind:value={bonusB} onchange={applyBonuses}>
									<option value="">—</option>
									{#each bg.abilities.filter((a) => a !== bonusA) as a (a)}
										<option value={a}>{ABILITY_LABEL[a]}</option>
									{/each}
								</select>
							</label>
						{:else}
							<p class="muted">+1 em {bg.abilities.map((a) => ABILITY_LABEL[a]).join(', ')}.</p>
						{/if}
					</div>
				{:else}
					<p class="muted">Escolha um antecedente na etapa Origem para aplicar o bônus de atributo.</p>
				{/if}
			{:else if current.key === 'equipamento'}
				<h2>Equipamento</h2>
				{#if cls}
					<h3>Classe: {cls.name}</h3>
					<label class="radio-line">
						<input type="radio" name="eq-class" value="a" checked={build.starting_equipment.class === 'a'} onchange={() => setStartingClass('a')} />
						A: {equipList(cls.starting_equipment.a)}{cls.starting_equipment.a_gold_pc > 0 ? `, ${formatGoldPc(Number(cls.starting_equipment.a_gold_pc))}` : ''}
					</label>
					<label class="radio-line">
						<input type="radio" name="eq-class" value="b" checked={build.starting_equipment.class === 'b'} onchange={() => setStartingClass('b')} />
						B: {formatGoldPc(Number(cls.starting_equipment.b_gold_pc))}
					</label>
				{/if}
				{#if bg}
					<h3>Antecedente: {bg.name}</h3>
					<label class="radio-line">
						<input type="radio" name="eq-bg" value="a" checked={build.starting_equipment.background === 'a'} onchange={() => setStartingBackground('a')} />
						A: {equipList(bg.equipment_a)}{bg.a_gold_pc > 0 ? `, ${formatGoldPc(Number(bg.a_gold_pc))}` : ''}
					</label>
					<label class="radio-line">
						<input type="radio" name="eq-bg" value="b" checked={build.starting_equipment.background === 'b'} onchange={() => setStartingBackground('b')} />
						B: {formatGoldPc(Number(bg.b_gold_pc))}
					</label>
				{/if}
			{:else if current.key === 'magias'}
				<h2>Magias</h2>
				{#each casters as caster (caster.cls.id)}
					{@const cantrips = spellChoice(caster.cls, caster.level, true)}
					{@const prepared = spellChoice(caster.cls, caster.level, false)}
					{#if casters.length > 1}<h3>{caster.cls.name}</h3>{/if}
					<p class="muted">Truques: {cantrips.count} · Magias preparadas: {prepared.count} · Círculo máximo: {maxCircle(caster.cls, caster.level)}</p>
					{#each [cantrips, prepared] as choice, i (choice.id)}
						{#if choiceCount(choice) > 0}
							<ChoiceInput
								{choice}
								comp={comp}
								selected={classSpells(comp, build, caster.cls.id, i === 0)}
								onChange={(ids) => setSpells(caster.cls.id, i === 0, ids)}
							/>
						{/if}
					{/each}
				{/each}
			{:else if current.key === 'detalhes'}
				<h2>Detalhes</h2>
				<label class="field">
					Nome
					<input type="text" bind:value={build.name} maxlength="60" />
				</label>
				<label class="field">
					Alinhamento
					<select value={build.alignment ?? ''} onchange={(e) => (build.alignment = e.currentTarget.value || null)}>
						{#each ALIGNMENTS as [v, label] (v)}
							<option value={v}>{label}</option>
						{/each}
					</select>
				</label>
				<label class="field">
					Aparência
					<textarea rows="3" bind:value={build.appearance}></textarea>
				</label>
				<label class="field">
					Notas
					<textarea rows="3" bind:value={build.notes}></textarea>
				</label>
			{:else if current.key === 'niveis'}
				<h2>Níveis</h2>
				{#if cls}
					{#if cls.subclasses.length > 0 && level >= cls.subclass_level}
						<label class="field">
							Subclasse (nível {cls.subclass_level})
							<select value={build.classes[0].subclass_id ?? ''} onchange={(e) => pickSubclass(e.currentTarget.value)}>
								<option value="">Escolha…</option>
								{#each cls.subclasses as s (s.id)}
									<option value={s.id}>{s.name}</option>
								{/each}
							</select>
						</label>
					{/if}
					{#if level < 2}
						<p class="muted">Nível 1: nada a escolher aqui.</p>
					{/if}
					{#each Array.from({ length: Math.max(0, level - 1) }, (_, k) => k + 2) as lv (lv)}
						{@const hp = build.classes[0].hp[lv - 2]}
						<div class="level-block">
							<h3>Nível {lv}</h3>
							<label class="field">
								Pontos de vida
								<select
									value={hp?.kind ?? 'fixed'}
									onchange={(e) => {
										build.classes[0].hp[lv - 2] = { kind: e.currentTarget.value === 'roll_pending' ? 'roll_pending' : 'fixed' };
									}}
								>
									<option value="fixed">Fixo ({cls.hp_fixed})</option>
									<option value="roll_pending">Rolar</option>
									{#if hp?.kind === 'rolled'}<option value="rolled">Rolado ({hp.value})</option>{/if}
								</select>
							</label>
							{#each featuresAtLevel(cls, lv, build.classes[0].subclass_id) as f (f.id)}
								{@render featureBlock(f)}
							{/each}
						</div>
					{/each}
					{#each build.classes.slice(1) as entry (entry.class_id)}
						{@const other = comp.classes[entry.class_id]}
						{#if other}
							<div class="level-block">
								<h3>{other.name} {entry.level}</h3>
								{#each Array.from({ length: entry.level }, (_, k) => k + 1) as lv (lv)}
									{#each featuresAtLevel(other, lv, entry.subclass_id).filter((f) => f.choices.length > 0) as f (f.id)}
										{@render featureBlock(f, other, entry.level)}
									{/each}
								{/each}
							</div>
						{/if}
					{/each}
					{#each featSources as src (src)}
						{@render featChoices(src)}
					{/each}
				{:else}
					<p class="muted">Escolha uma classe na etapa Classe para ver os níveis.</p>
				{/if}
			{/if}

			<div class="nav-buttons">
				<button type="button" onclick={() => (step = Math.max(0, step - 1))} disabled={step === 0}>Anterior</button>
				{#if step < steps.length - 1}
					<button type="button" onclick={() => (step = Math.min(steps.length - 1, step + 1))}>Próximo</button>
				{/if}
			</div>
		</section>

		<aside class="preview">
			<h2>Prévia</h2>
			{#if !ready}
				<p class="muted">Escolha classe, espécie e antecedente para ver a prévia.</p>
			{:else if previewError}
				<p class="error">{previewError}</p>
			{:else if preview}
				{@const sheet = preview.sheet}
				<dl class="stats">
					<dt>CA</dt><dd>{Number(sheet.ac)}</dd>
					<dt>PV máx.</dt><dd>{Number(sheet.hp_max)}</dd>
					<dt>Iniciativa</dt><dd>{formatSigned(sheet.initiative)}</dd>
					<dt>Deslocamento</dt><dd>{formatDm(Number(sheet.speed_dm.walk ?? 0))}</dd>
					<dt>Bônus de prof.</dt><dd>{formatSigned(sheet.proficiency_bonus)}</dd>
					<dt>Percepção passiva</dt><dd>{Number(sheet.passive_perception)}</dd>
				</dl>
				<h3>Atributos</h3>
				<ul class="abilities">
					{#each ABILITIES as a (a)}
						<li><span>{ABILITY_LABEL[a]}</span> {sheet.abilities[a]?.score ?? '—'} ({formatSigned(sheet.abilities[a]?.modifier ?? 0)})</li>
					{/each}
				</ul>
				<h3>Perícias</h3>
				<ul class="skills">
					{#each Object.entries(sheet.skills) as [s, entry] (s)}
						<li>{SKILL_LABEL[s as Skill]} {formatSigned(entry?.bonus ?? 0)}{entry?.expertise ? ' ◆' : entry?.proficient ? ' ●' : ''}</li>
					{/each}
				</ul>
				<h3>Idiomas</h3>
				<p class="names">{languageNames(comp, sheet)}</p>
				{#if sheet.tools.length > 0}
					<h3>Ferramentas</h3>
					<p class="names">{toolNames(comp, sheet)}</p>
				{/if}
				{#if sheet.warnings.length > 0}
					<ul class="warn">
						{#each sheet.warnings as w (w)}<li>{w}</li>{/each}
					</ul>
				{/if}
				{#if issues.length > 0}
					<ul class="issues">
						{#each issues as i, idx (idx)}
							<li class={i.severity}><code>{i.path}</code> {i.message}</li>
						{/each}
					</ul>
				{/if}
			{:else}
				<p class="muted">Calculando…</p>
			{/if}

			{#if submitError}<p class="error">{submitError}</p>{/if}
			<button type="button" class="primary" disabled={!canSubmit} onclick={async () => {
				submitting = true;
				submitError = null;
				try {
					await onSubmit($state.snapshot(build) as CharacterBuild);
				} catch (e) {
					submitError = errorMessage(e);
				} finally {
					submitting = false;
				}
			}}>{submitLabel}</button>
		</aside>
	</div>
</div>

<style>
	.wizard { display: flex; flex-direction: column; gap: 1rem; }
	.steps { display: flex; flex-wrap: wrap; gap: 0.4rem; }
	.steps button { background: var(--panel-2); color: var(--muted); border: 1px solid var(--border); padding: 0.35rem 0.7rem; border-radius: var(--radius-sm); cursor: pointer; }
	.steps button.active { color: var(--gold); border-color: var(--gold); }
	.steps button.done { color: var(--text); }
	.layout { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1rem; }
	@media (min-width: 1100px) { .layout { grid-template-columns: minmax(0, 1fr) 320px; } }
	.main, .preview { background: var(--panel); border: 1px solid var(--border); border-radius: var(--radius); padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem; }
	.names { margin: 0; }
	.missing { color: var(--gold); }
	h2 { font-family: var(--font-heading); color: var(--gold); margin: 0; }
	h3 { font-family: var(--font-heading); color: var(--text); margin: 0.5rem 0 0; font-size: 1rem; }
	.class-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 0.5rem; }
	.class-card { display: flex; flex-direction: column; text-align: left; gap: 0.25rem; background: var(--panel-2); color: var(--text); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.6rem; cursor: pointer; }
	.class-card.selected { border-color: var(--gold); }
	.class-card span { color: var(--muted); font-size: 0.85rem; }
	.field { display: flex; flex-direction: column; gap: 0.25rem; color: var(--muted); font-size: 0.9rem; }
	.field input, .field select, .field textarea, .ability-row input, .ability-row select { background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: var(--radius-sm); padding: 0.35rem; }
	.bonus-box, .level-block, .feat-block, .feature-block { display: flex; flex-direction: column; gap: 0.5rem; border: 1px dashed var(--border); border-radius: var(--radius); padding: 0.6rem; }
	.feature-block :global(.rule-text) { font-size: 0.9rem; color: var(--muted); }
	.mode, .method { display: flex; flex-wrap: wrap; gap: 0.75rem; }
	.ability-row { display: flex; align-items: center; gap: 0.5rem; }
	.ability-row span { min-width: 9rem; }
	.nav-buttons { display: flex; justify-content: space-between; margin-top: 0.5rem; }
	button { background: var(--panel-2); color: var(--text); border: 1px solid var(--border); border-radius: var(--radius-sm); padding: 0.4rem 0.8rem; cursor: pointer; }
	button:disabled { opacity: 0.5; cursor: default; }
	button.primary { background: var(--gold); color: var(--bg); font-weight: 600; }
	.muted { color: var(--muted); margin: 0; }
	.error { color: var(--hp); margin: 0; }
	.stats { display: grid; grid-template-columns: auto 1fr; gap: 0.2rem 0.75rem; margin: 0; }
	.stats dt { color: var(--muted); }
	.stats dd { margin: 0; font-weight: 600; }
	.abilities, .skills, .issues, .warn { list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.2rem; font-size: 0.9rem; }
	.issues .error { color: var(--hp); }
	.issues .warning, .warn { color: var(--warn); }
	.radio-line { display: flex; gap: 0.5rem; align-items: baseline; }
</style>
