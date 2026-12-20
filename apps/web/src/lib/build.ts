import type { CharacterBuild, ChoiceDef, ClassDef, Compendium, Feature } from './api/generated';
import { choiceCount } from './choices';
import { ABILITY_LABEL } from './labels';

export const POINT_BUY_TOTAL = 27;
export const POINT_BUY_COST: Record<number, number> = { 8: 0, 9: 1, 10: 2, 11: 3, 12: 4, 13: 5, 14: 7, 15: 9 };

export function emptyBuild(): CharacterBuild {
	return {
		schema_version: 1,
		name: '',
		alignment: null,
		appearance: '',
		notes: '',
		species: { id: '', lineage: null, size: 'medio' },
		background: { id: '', bonuses: {} },
		ability_method: 'standard',
		base_scores: [15, 14, 13, 12, 10, 8],
		classes: [{ class_id: '', level: 1, subclass_id: null, hp: [] }],
		choices: {},
		feats: [],
		spells: [],
		starting_equipment: { class: 'a', background: 'a' },
		weapon_masteries: []
	};
}

/** Idiomas escolhidos na criação, além do Comum: dois da tabela de idiomas comuns (regras de 2024). */
export function languageChoice(comp: Pick<Compendium, 'languages'>): ChoiceDef {
	const ids = Object.values(comp.languages).flatMap((l) => (l && !l.rare && l.id !== 'comum' ? [l.id] : []));
	return { id: 'idiomas', label: 'Idiomas', count: '2', options: { kind: 'ids', ids_kind: 'language', ids } };
}

export function pointBuySpent(scores: number[]): number {
	return scores.reduce((sum, s) => sum + (POINT_BUY_COST[s] ?? 0), 0);
}

/** Mantém `hp` com um item por nível acima do 1º de cada entrada de classe. */
export function syncHp(build: CharacterBuild): void {
	build.classes.forEach((c, i) => {
		const need = i === 0 ? Math.max(0, c.level - 1) : c.level;
		while (c.hp.length < need) c.hp.push({ kind: 'fixed' });
		c.hp.length = need;
	});
}

export function totalLevel(build: CharacterBuild): number {
	return build.classes.reduce((sum, c) => sum + c.level, 0);
}

/** Valor textual de uma coluna de progressão no nível indicado ('—' se ausente). */
export function columnValue(cls: ClassDef, key: string | null, level: number): string {
	if (!key) return '—';
	return cls.progression.find((c) => c.key === key)?.values[level - 1] ?? '—';
}

/** Valor numérico de uma coluna de progressão (`+2` → 2, `—` → 0). */
export function columnNumber(cls: ClassDef, key: string | null, level: number): number {
	const n = parseInt(columnValue(cls, key, level).replace('+', ''), 10);
	return Number.isNaN(n) ? 0 : n;
}

/** Quantidade fixa ("2") ou que segue uma coluna da progressão ("@scale.bruxo.invocacoes"); null se for outra fórmula. */
function countAt(formula: string, cls: ClassDef, level: number): number | null {
	const col = /^@scale\.([^.]+)\.(.+)$/.exec(formula);
	if (col) return col[1] === cls.id ? columnNumber(cls, col[2], level) : null;
	return /^\d+$/.test(formula) ? Number(formula) : null;
}

/**
 * A escolha como ela é no nível `level` da classe: quantidade já calculada e, para opções da
 * classe (ex.: Invocações Místicas), só as que o nível permite.
 */
export function choiceAtLevel(choice: ChoiceDef, cls: ClassDef, level: number): ChoiceDef {
	const count = String(countAt(choice.count, cls, level) ?? choice.count);
	const source = choice.options;
	if (source.kind !== 'ids' || source.ids_kind !== 'option') return { ...choice, count };
	const ids = source.ids.filter((id) => (cls.options.find((o) => o.id === id)?.min_level ?? 0) <= level);
	return { ...choice, count, options: { ...source, ids } };
}

/** Maior círculo de magia disponível para a classe no nível indicado. */
export function maxCircle(cls: ClassDef, level: number): number {
	const sc = cls.spellcasting;
	if (!sc) return 0;
	// Magia de Pacto (Bruxo): não há colunas de espaços por círculo, e sim uma com o círculo atual.
	let max = columnNumber(cls, sc.pact_level_col, level);
	sc.slots_cols.forEach((key, i) => {
		if (columnNumber(cls, key, level) > 0) max = i + 1;
	});
	return max;
}

/** Características que entram no nível `classLevel` da classe, inclusive as da subclasse escolhida. */
export function featuresAtLevel(cls: ClassDef, classLevel: number, subclassId: string | null): Feature[] {
	const own = cls.features.filter((f) => f.level === classLevel);
	const sub = cls.subclasses.find((s) => s.id === subclassId);
	return sub ? [...own, ...sub.features.filter((f) => f.level === classLevel)] : own;
}

export function choiceSelection(build: CharacterBuild, id: string): string[] {
	return build.choices[id] ?? [];
}

/**
 * Grava a escolha. Escolhas cujo `options` são talentos também geram `FeatPick`
 * com `source` = id da escolha, que é o que o servidor lê para aplicar o talento.
 */
export function setChoice(build: CharacterBuild, choice: ChoiceDef, ids: string[]): void {
	build.choices[choice.id] = ids;
	if (choice.options.kind === 'feats') {
		build.feats = build.feats
			.filter((f) => f.source !== choice.id)
			.concat(ids.map((feat_id) => ({ feat_id, source: choice.id, choices: {} })));
	}
}

/** Talento de origem do antecedente: um `FeatPick` com `source` = 'background'. */
export function setBackgroundFeat(build: CharacterBuild, featId: string): void {
	build.feats = build.feats.filter((f) => f.source !== 'background').concat([{ feat_id: featId, source: 'background', choices: {} }]);
}

/** Escolhas internas de um talento, guardadas no `FeatPick` correspondente. */
export function setFeatChoice(build: CharacterBuild, source: string, featId: string, choiceId: string, ids: string[]): void {
	const pick = build.feats.find((f) => f.source === source && f.feat_id === featId);
	if (pick) pick.choices = { ...pick.choices, [choiceId]: ids };
}

export function featChoiceSelection(build: CharacterBuild, source: string, featId: string, choiceId: string): string[] {
	return build.feats.find((f) => f.source === source && f.feat_id === featId)?.choices[choiceId] ?? [];
}

/** Número de maestrias em arma liberadas pelo nível da classe (grant `WeaponMasteryCount`). */
export function masteryCount(cls: ClassDef, classLevel: number): number {
	for (const f of cls.features) {
		if (f.level > classLevel) continue;
		for (const g of f.grants) {
			if (g.kind === 'weapon_mastery_count') {
				const n = countAt(g.formula, cls, classLevel);
				if (n !== null) return n;
			}
		}
	}
	return 0;
}

export function masteryChoice(comp: Compendium, count: number): ChoiceDef {
	const ids = Object.values(comp.items).flatMap((i) => (i?.kind === 'weapon' ? [i.id] : []));
	return { id: 'weapon-masteries', label: 'Maestrias', count: String(count), options: { kind: 'ids', ids_kind: 'weapon', ids } };
}

export function classOf(comp: Compendium, build: CharacterBuild, index: number): ClassDef | undefined {
	const id = build.classes[index]?.class_id;
	return id ? comp.classes[id] : undefined;
}

export type StepKey = 'classe' | 'origem' | 'atributos' | 'equipamento' | 'magias' | 'detalhes' | 'niveis';

/** Uma escolha que o build dá direito a fazer e a etapa do wizard em que ela aparece. */
export type PlacedChoice = { choice: ChoiceDef; step: StepKey; required: boolean };

/** Traços da espécie e da linhagem liberados pelo nível total. */
export function speciesFeatures(comp: Compendium, build: CharacterBuild): Feature[] {
	const s = comp.species[build.species.id];
	if (!s) return [];
	const lineage = s.lineages.find((l) => l.id === build.species.lineage);
	return [...s.features, ...(lineage?.features ?? [])].filter((f) => f.level <= totalLevel(build));
}

/** Todas as escolhas do build, de todas as classes, com a quantidade do nível atual. */
export function buildChoices(comp: Compendium, build: CharacterBuild): PlacedChoice[] {
	const out: PlacedChoice[] = [];
	const add = (step: StepKey, required: boolean, choices: ChoiceDef[]): void => {
		out.push(...choices.map((choice) => ({ choice, step, required })));
	};
	build.classes.forEach((entry, i) => {
		const cls = comp.classes[entry.class_id];
		if (!cls) return;
		const at = (choices: ChoiceDef[]): ChoiceDef[] => choices.map((c) => choiceAtLevel(c, cls, entry.level));
		// Perícias e ferramentas iniciais são da primeira classe; multiclasse não as oferece.
		add('classe', i === 0, at([cls.skill_choice, ...cls.tool_choices]));
		for (let lv = 1; lv <= entry.level; lv++) {
			const features = featuresAtLevel(cls, lv, entry.subclass_id);
			add(i === 0 && lv === 1 ? 'classe' : 'niveis', true, at(features.flatMap((f) => f.choices)));
		}
	});
	add('origem', true, speciesFeatures(comp, build).flatMap((f) => f.choices));
	const tool = comp.backgrounds[build.background.id]?.tool;
	if (tool && 'options' in tool) add('origem', true, [tool]);
	add('origem', true, [languageChoice(comp)]);
	return out;
}

/** Magias escolhidas de uma classe: truques ou as demais. */
export function classSpells(comp: Compendium, build: CharacterBuild, classId: string, cantrips: boolean): string[] {
	return build.spells
		.filter((p) => p.class_id === classId && (comp.spells[p.spell_id]?.level === 0) === cantrips)
		.map((p) => p.spell_id);
}

/** Escolha de truques ou magias de uma classe no nível em que ela está. */
export function spellChoice(cls: ClassDef, level: number, cantrips: boolean): ChoiceDef {
	const sc = cls.spellcasting;
	const count = sc ? columnNumber(cls, cantrips ? sc.cantrips_col : sc.prepared_col, level) : 0;
	return {
		id: `spells-${cantrips ? 'cantrip' : 'prepared'}-${cls.id}`,
		label: cantrips ? 'Truques' : 'Magias',
		count: String(count),
		options: { kind: 'spells', list_class: cls.id, max_level: cantrips ? 0 : maxCircle(cls, level), cantrips }
	};
}

export type MissingPick = { step: StepKey; label: string; missing: number };

/** O que o personagem ainda tem direito de escolher. */
export function missingPicks(comp: Compendium, build: CharacterBuild): MissingPick[] {
	const out: MissingPick[] = [];
	const check = (step: StepKey, choice: ChoiceDef, picked: number): void => {
		const missing = choiceCount(choice) - picked;
		if (missing > 0) out.push({ step, label: choice.label, missing });
	};
	for (const { choice, step, required } of buildChoices(comp, build)) {
		if (required) check(step, choice, choiceSelection(build, choice.id).length);
	}
	for (const { class_id, level } of build.classes) {
		const cls = comp.classes[class_id];
		if (!cls?.spellcasting) continue;
		for (const cantrips of [true, false]) {
			check('magias', spellChoice(cls, level, cantrips), classSpells(comp, build, class_id, cantrips).length);
		}
	}
	const first = classOf(comp, build, 0);
	if (first) {
		const masteries = masteryChoice(comp, masteryCount(first, build.classes[0].level));
		check('classe', { ...masteries, label: 'Maestria em arma' }, build.weapon_masteries.length);
	}
	for (const pick of build.feats) {
		const feat = comp.feats[pick.feat_id];
		for (const choice of feat?.choices ?? []) {
			const step = pick.source === 'background' ? 'origem' : 'niveis';
			check(step, { ...choice, label: `${feat!.name}: ${choice.label}` }, pick.choices[choice.id]?.length ?? 0);
		}
	}
	return out;
}

export function abilityReqLabel(req: ClassDef['primary']): string {
	return 'all_of' in req ? req.all_of.map((a) => ABILITY_LABEL[a]).join(' e ') : req.any_of.map((a) => ABILITY_LABEL[a]).join(' ou ');
}
