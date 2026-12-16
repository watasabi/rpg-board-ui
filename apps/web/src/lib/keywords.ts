import type { Ability, Skill } from './api/generated';
import type { LinkKind } from './richtext';
import { findFeature } from './feature-lookup';
import { compendium } from './stores/compendium.svelte';
import { formatDm, formatGrams } from './format';
import { num } from './api/client';
import { ABILITY_LABEL, SKILL_ABILITY, SKILL_LABEL, spellDamageLabel } from './labels';

export type KeywordInfo = {
  title: string;
  tag: string | null;
  text: string;
  href: string | null;
};

const SKILL_DESC: Record<Skill, string> = {
  acrobacia: 'Manter o equilíbrio, fazer acrobacias e escapar de agarrões em movimentos ágeis.',
  arcanismo: 'Recordar conhecimento sobre magia, itens mágicos, planos e criaturas místicas.',
  atletismo: 'Escalar, nadar, saltar e lutar corpo a corpo em testes físicos de força.',
  atuacao: 'Entreter uma plateia com música, dança, teatro ou outra apresentação.',
  enganacao: 'Convencer alguém de uma mentira ou disfarçar suas reais intenções.',
  furtividade: 'Esconder-se, mover-se em silêncio ou passar despercebido.',
  historia: 'Recordar conhecimento sobre eventos, povos e lugares históricos.',
  intimidacao: 'Influenciar alguém pela ameaça, hostilidade ou presença física.',
  intuicao: 'Perceber as intenções e o estado emocional verdadeiro de alguém.',
  investigacao: 'Analisar pistas e deduzir conclusões a partir delas.',
  'lidar-com-animais': 'Acalmar, controlar ou entender o comportamento de um animal.',
  medicina: 'Estabilizar um moribundo ou diagnosticar uma doença ou ferimento.',
  natureza: 'Recordar conhecimento sobre terrenos, plantas, animais e clima.',
  percepcao: 'Notar algo pela visão, audição ou outros sentidos.',
  persuasao: 'Influenciar alguém com tato, graça social ou bons argumentos.',
  prestidigitacao: 'Manipulação manual precisa: punguear, esconder um objeto, truques de mão.',
  religiao: 'Recordar conhecimento sobre deuses, ritos e organizações religiosas.',
  sobrevivencia: 'Rastrear, forragear, prever o clima e sobreviver na natureza.'
};

const ABILITY_DESC: Record<Ability, string> = {
  for: 'Mede potência física, usado em ataques corpo a corpo, Atletismo e capacidade de carga.',
  des: 'Mede agilidade, usado na CA sem armadura pesada, Iniciativa e ataques à distância.',
  con: 'Mede resistência física, determina Pontos de Vida e salvaguardas contra exaustão e veneno.',
  int: 'Mede raciocínio e memória, usado por conjuradores que estudam a magia (ex.: Mago).',
  sab: 'Mede percepção e intuição, usado por conjuradores guiados pela intuição (ex.: Clérigo, Druida).',
  car: 'Mede força de personalidade, usado por conjuradores natos (ex.: Bardo, Feiticeiro, Bruxo, Paladino).'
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
      const flags = [
        s.duration.concentration ? 'Concentração' : null,
        s.ritual ? 'Ritual' : null,
        spellDamageLabel(s),
      ].filter(Boolean);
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
    case 'skill': {
      const s = id as Skill;
      if (!(s in SKILL_LABEL)) return null;
      return { title: SKILL_LABEL[s], tag: `Perícia · ${ABILITY_LABEL[SKILL_ABILITY[s]]}`, text: SKILL_DESC[s], href: null };
    }
    case 'ability': {
      const a = id as Ability;
      if (!(a in ABILITY_LABEL)) return null;
      return { title: ABILITY_LABEL[a], tag: 'Atributo', text: ABILITY_DESC[a], href: null };
    }
    case 'option': {
      for (const cls of Object.values(c.classes)) {
        const found = cls?.options.find((o) => o.id === id);
        if (found) return { title: found.name, tag: cls?.name ?? null, text: found.text, href: null };
      }
      return null;
    }
  }
}
