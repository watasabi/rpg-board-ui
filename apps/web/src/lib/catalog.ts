import type { Compendium } from '$lib/api/generated';
import { FEAT_CATEGORY_LABEL, ITEM_KIND_LABEL } from '$lib/labels';
import type { LinkKind } from '$lib/richtext';

/** Entradas presentes num mapa do compêndio (os tipos gerados marcam cada chave como opcional). */
export function catalogValues<T>(map: { [key: string]: T | undefined }): T[] {
  return Object.values(map).filter((v): v is T => v !== undefined);
}

export type CatalogRow = {
  kind: LinkKind;
  id: string;
  name: string;
  meta: string;
  level?: number;
  school?: string;
  classes: string[];
};

/** Índice plano de todo o compêndio, para busca e filtros. */
export function catalogRows(comp: Compendium): CatalogRow[] {
  const rows: CatalogRow[] = [];
  for (const s of catalogValues(comp.spells)) {
    const circle = s.level === 0 ? 'Truque' : `${s.level}º Círculo`;
    rows.push({ kind: 'spell', id: s.id, name: s.name, meta: `${circle} · ${s.school}`, level: s.level, school: s.school, classes: s.classes });
  }
  for (const f of catalogValues(comp.feats)) {
    rows.push({ kind: 'feat', id: f.id, name: f.name, meta: FEAT_CATEGORY_LABEL[f.category], classes: [] });
  }
  for (const i of catalogValues(comp.items)) {
    rows.push({ kind: 'item', id: i.id, name: i.name, meta: ITEM_KIND_LABEL[i.kind], classes: [] });
  }
  for (const c of catalogValues(comp.creatures)) {
    rows.push({ kind: 'creature', id: c.id, name: c.name, meta: `ND ${c.cr}`, classes: [] });
  }
  for (const c of catalogValues(comp.conditions)) {
    rows.push({ kind: 'cond', id: c.id, name: c.name, meta: 'Condição', classes: [] });
  }
  for (const g of catalogValues(comp.glossary)) {
    rows.push({ kind: 'rule', id: g.id, name: g.term, meta: g.tag ?? 'Regra', classes: [] });
  }
  for (const c of catalogValues(comp.classes)) {
    rows.push({ kind: 'class', id: c.id, name: c.name, meta: 'Classe', classes: [] });
  }
  for (const s of catalogValues(comp.species)) {
    rows.push({ kind: 'species', id: s.id, name: s.name, meta: 'Espécie', classes: [] });
  }
  for (const b of catalogValues(comp.backgrounds)) {
    rows.push({ kind: 'background', id: b.id, name: b.name, meta: 'Antecedente', classes: [] });
  }
  return rows;
}
