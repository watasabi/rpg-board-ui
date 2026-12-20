import type { ChoiceDef, Compendium, OptionSource, Skill } from './api/generated';
import { SKILLS, SKILL_LABEL, ABILITY_LABEL } from './labels';
import { normalizeSearch } from './format';
import type { TipKey } from './richtext';

export type ChoiceOption = { value: string; label: string; hint: string; tip?: TipKey };

/** Kind de referência de compêndio para cada `ids_kind` usado em `OptionSource::Ids`. */
function tipForIdsKind(kind: string, id: string): TipKey | undefined {
	switch (kind) {
		case 'weapon':
		case 'armor':
		case 'item':
		case 'tool':
			return { kind: 'item', id };
		case 'feat':
			return { kind: 'feat', id };
		case 'species':
			return { kind: 'species', id };
		case 'option':
			return { kind: 'option', id };
		default:
			return undefined;
	}
}

export type ChoiceContext = { skills?: Skill[]; feats?: string[]; spells?: string[]; languages?: string[] };

export function choiceCount(choice: ChoiceDef): number {
	const n = Number.parseInt(choice.count, 10);
	return Number.isNaN(n) ? 1 : n;
}

function humanize(id: string): string {
	const s = id.replace(/[-_]/g, ' ');
	return s.charAt(0).toUpperCase() + s.slice(1);
}

function byLabel(a: ChoiceOption, b: ChoiceOption): number {
	return a.label.localeCompare(b.label, 'pt-BR');
}

function idLabel(kind: string, id: string, comp: Compendium): string {
	switch (kind) {
		case 'spell':
			return comp.spells[id]?.name ?? humanize(id);
		case 'item':
		case 'weapon':
		case 'armor':
		case 'tool':
			return comp.items[id]?.name ?? humanize(id);
		case 'feat':
			return comp.feats[id]?.name ?? humanize(id);
		case 'species':
			return comp.species[id]?.name ?? humanize(id);
		case 'language':
			return comp.languages[id]?.name ?? humanize(id);
		case 'option':
			for (const cls of Object.values(comp.classes)) {
				const found = cls?.options.find((o) => o.id === id);
				if (found) return found.name;
			}
			return humanize(id);
		default:
			return humanize(id);
	}
}

export function resolveOptions(source: OptionSource, comp: Compendium, ctx: ChoiceContext = {}): ChoiceOption[] {
	const out: ChoiceOption[] = [];
	switch (source.kind) {
		case 'skills':
			for (const s of source.skills) out.push({ value: s, label: SKILL_LABEL[s], hint: '', tip: { kind: 'skill', id: s } });
			break;
		case 'any_skill':
			for (const s of SKILLS) out.push({ value: s, label: SKILL_LABEL[s], hint: '', tip: { kind: 'skill', id: s } });
			break;
		case 'expertise_from_proficient':
			// `ctx.skills` pode ter o mesmo id repetido quando a perícia veio de mais de uma fonte
			// (ex.: escolhida na classe e também fixa no antecedente) — sem isso, o `{#each}`
			// chaveado por id quebra com chave duplicada.
			for (const s of new Set(ctx.skills ?? SKILLS))
				out.push({ value: s, label: SKILL_LABEL[s], hint: '', tip: { kind: 'skill', id: s } });
			break;
		case 'ids':
			for (const id of source.ids)
				out.push({ value: id, label: idLabel(source.ids_kind, id, comp), hint: '', tip: tipForIdsKind(source.ids_kind, id) });
			break;
		case 'spells': {
			for (const spell of Object.values(comp.spells)) {
				if (!spell || !spell.classes.includes(source.list_class)) continue;
				if (source.cantrips ? spell.level !== 0 : spell.level < 1 || spell.level > source.max_level) continue;
				out.push({
					value: spell.id,
					label: spell.name,
					hint: source.cantrips ? 'Truque' : `${spell.level}º círculo`,
					tip: { kind: 'spell', id: spell.id }
				});
			}
			break;
		}
		case 'feats':
			for (const feat of Object.values(comp.feats)) {
				if (!feat || feat.category !== source.category) continue;
				if (
					source.max_level_prereq != null &&
					feat.prereq.min_level != null &&
					feat.prereq.min_level > source.max_level_prereq
				)
					continue;
				out.push({ value: feat.id, label: feat.name, hint: '', tip: { kind: 'feat', id: feat.id } });
			}
			break;
		case 'any_language':
			for (const lang of Object.values(comp.languages)) {
				if (lang) out.push({ value: lang.id, label: lang.name, hint: lang.rare ? 'Rara' : '' });
			}
			break;
		case 'tools':
			for (const id of source.ids)
				out.push({ value: id, label: idLabel('tool', id, comp), hint: '', tip: { kind: 'item', id } });
			break;
		case 'abilities':
			for (const a of source.abilities) out.push({ value: a, label: ABILITY_LABEL[a], hint: '', tip: { kind: 'ability', id: a } });
			break;
	}
	return out.sort(byLabel);
}

export function filterOptions(options: ChoiceOption[], query: string): ChoiceOption[] {
	const q = normalizeSearch(query);
	if (!q) return options;
	return options.filter((o) => normalizeSearch(o.label).includes(q));
}

function names(kind: string, ids: string[] | undefined, comp: Compendium): string {
	return (ids ?? [])
		.map((id) => idLabel(kind, id, comp))
		.sort((a, b) => a.localeCompare(b, 'pt-BR'))
		.join(', ');
}

/** Ausentes numa ficha vinda de servidor de versão anterior. */
type Known = { languages?: string[]; tools?: string[] };
export const languageNames = (comp: Compendium, sheet: Known): string => names('language', sheet.languages, comp);
export const toolNames = (comp: Compendium, sheet: Known): string => names('tool', sheet.tools, comp);
