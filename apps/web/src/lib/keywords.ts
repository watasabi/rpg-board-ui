import type { LinkKind } from './richtext';
import { findFeature } from './feature-lookup';
import { compendium } from './stores/compendium.svelte';
import { formatDm, formatGrams } from './format';
import { num } from './api/client';

export type KeywordInfo = {
  title: string;
  tag: string | null;
  text: string;
  href: string;
};

export function describeKeyword(kind: LinkKind, id: string): KeywordInfo | null {
  const c = compendium.all;
  switch (kind) {
    case 'cond': {
      const d = c.conditions[id];
      if (!d) return null;
      return { title: d.name, tag: 'Condição', text: d.text, href: `/compendium/cond/${id}` };
    }
    case 'rule': {
      const g = c.glossary[id];
      if (!g) return null;
      return { title: g.term, tag: g.tag, text: g.text, href: `/compendium/rule/${id}` };
    }
    case 'spell': {
      const s = c.spells[id];
      if (!s) return null;
      const lvl = s.level === 0 ? 'Truque' : `${s.level}º Círculo`;
      const flags = [s.duration.concentration ? 'Concentração' : null, s.ritual ? 'Ritual' : null].filter(Boolean);
      return {
        title: s.name,
        tag: [lvl, s.school, ...flags].join(' · '),
        text: s.text,
        href: `/compendium/spell/${id}`,
      };
    }
    case 'item': {
      const it = c.items[id];
      if (!it) return null;
      return {
        title: it.name,
        tag: `${it.kind} · ${formatGrams(num(it.weight_g))}`,
        text: it.text,
        href: `/compendium/item/${id}`,
      };
    }
    case 'feat': {
      const f = c.feats[id];
      if (!f) return null;
      return { title: f.name, tag: f.category, text: f.text, href: `/compendium/feat/${id}` };
    }
    case 'class': {
      const k = c.classes[id];
      if (!k) return null;
      return { title: k.name, tag: `Classe · d${k.hit_die}`, text: '', href: `/compendium/class/${id}` };
    }
    case 'species': {
      const sp = c.species[id];
      if (!sp) return null;
      return {
        title: sp.name,
        tag: `Espécie · ${formatDm(num(sp.speed_dm))}`,
        text: '',
        href: `/compendium/species/${id}`,
      };
    }
    case 'background': {
      const b = c.backgrounds[id];
      if (!b) return null;
      return { title: b.name, tag: 'Antecedente', text: '', href: `/compendium/background/${id}` };
    }
    case 'feature': {
      const f = findFeature(id);
      if (!f) return null;
      return { title: f.name, tag: `Nível ${f.level}`, text: f.text, href: `/compendium/class/${id.split('.')[0]}` };
    }
    case 'creature': {
      const cr = c.creatures[id];
      if (!cr) return null;
      return { title: cr.name, tag: `ND ${cr.cr} · ${cr.ctype}`, text: '', href: `/compendium/creature/${id}` };
    }
  }
}
