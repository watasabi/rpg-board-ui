export type LinkKind =
  | 'cond'
  | 'rule'
  | 'spell'
  | 'item'
  | 'feat'
  | 'class'
  | 'feature'
  | 'species'
  | 'background'
  | 'creature'
  | 'skill'
  | 'ability'
  | 'option';

/** Chave de referência para abrir um cartão de descrição (hover/fixado). */
export type TipKey = { kind: LinkKind; id: string };

export type Inline =
  | { t: 'text'; v: string }
  | { t: 'strong'; c: Inline[] }
  | { t: 'em'; c: Inline[] }
  | { t: 'link'; kind: LinkKind; id: string; label: string };

export type Block =
  | { t: 'p'; c: Inline[] }
  | { t: 'ul'; items: Inline[][] }
  | { t: 'table'; head: Inline[][]; rows: Inline[][][] };

const LINK_KINDS: Record<LinkKind, true> = {
  cond: true,
  rule: true,
  spell: true,
  item: true,
  feat: true,
  class: true,
  feature: true,
  species: true,
  background: true,
  creature: true,
  skill: true,
  ability: true,
  option: true
};

const LINK_RE = /\{\{([a-z]+):([a-z0-9._-]+)(?:\|([^{}]*))?\}\}/y;

/** Parseia um trecho inline: `**negrito**`, `_itálico_` e `{{kind:id|rótulo}}`. */
export function parseInline(src: string): Inline[] {
  const out: Inline[] = [];
  let buf = '';
  const flush = () => {
    if (buf !== '') out.push({ t: 'text', v: buf });
    buf = '';
  };

  let i = 0;
  while (i < src.length) {
    if (src.startsWith('{{', i)) {
      LINK_RE.lastIndex = i;
      const m = LINK_RE.exec(src);
      if (m && LINK_KINDS[m[1] as LinkKind] === true) {
        flush();
        out.push({ t: 'link', kind: m[1] as LinkKind, id: m[2], label: m[3] ?? m[2] });
        i = LINK_RE.lastIndex;
        continue;
      }
    }
    if (src.startsWith('**', i)) {
      const end = src.indexOf('**', i + 2);
      if (end > i + 2) {
        flush();
        out.push({ t: 'strong', c: parseInline(src.slice(i + 2, end)) });
        i = end + 2;
        continue;
      }
    }
    if (src[i] === '_') {
      const end = src.indexOf('_', i + 1);
      if (end > i + 1 && src[i + 1] !== ' ') {
        flush();
        out.push({ t: 'em', c: parseInline(src.slice(i + 1, end)) });
        i = end + 1;
        continue;
      }
    }
    buf += src[i];
    i += 1;
  }
  flush();
  return out;
}

function splitRow(line: string): Inline[][] {
  const cells = line.trim().replace(/^\|/, '').replace(/\|$/, '').split('|');
  return cells.map((c) => parseInline(c.trim()));
}

const SEPARATOR_RE = /^\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?$/;

/** Parseia texto rico em blocos: parágrafos, listas `- `, tabelas `|`. */
export function parseRichText(src: string): Block[] {
  const blocks: Block[] = [];
  const groups = src
    .replace(/\r\n/g, '\n')
    .split(/\n\s*\n/)
    .map((g) => g.split('\n').filter((l) => l.trim() !== ''))
    .filter((g) => g.length > 0);

  for (const lines of groups) {
    if (lines.every((l) => l.trim().startsWith('|'))) {
      const rows = lines.filter((l) => !SEPARATOR_RE.test(l.trim()));
      const [head, ...body] = rows.map(splitRow);
      blocks.push({ t: 'table', head: head ?? [], rows: body });
    } else if (lines.every((l) => /^\s*- /.test(l))) {
      blocks.push({ t: 'ul', items: lines.map((l) => parseInline(l.replace(/^\s*- /, '').trim())) });
    } else {
      blocks.push({ t: 'p', c: parseInline(lines.map((l) => l.trim()).join(' ')) });
    }
  }
  return blocks;
}
