import { describe, expect, it } from 'vitest';
import { parseInline, parseRichText } from './richtext';

describe('parseRichText', () => {
  it('separa parágrafos por linha vazia e junta linhas do mesmo parágrafo', () => {
    const blocks = parseRichText('primeira\nlinha\n\nsegundo');
    expect(blocks).toEqual([
      { t: 'p', c: [{ t: 'text', v: 'primeira linha' }] },
      { t: 'p', c: [{ t: 'text', v: 'segundo' }] }
    ]);
  });

  it('reconhece listas e tabelas', () => {
    const blocks = parseRichText('- um\n- dois\n\n| A | B |\n|---|---|\n| 1 | 2 |');
    expect(blocks[0]).toEqual({
      t: 'ul',
      items: [[{ t: 'text', v: 'um' }], [{ t: 'text', v: 'dois' }]]
    });
    expect(blocks[1]).toEqual({
      t: 'table',
      head: [[{ t: 'text', v: 'A' }], [{ t: 'text', v: 'B' }]],
      rows: [[[{ t: 'text', v: '1' }], [{ t: 'text', v: '2' }]]]
    });
  });

  it('aplica negrito e itálico', () => {
    expect(parseInline('a **forte** e _leve_')).toEqual([
      { t: 'text', v: 'a ' },
      { t: 'strong', c: [{ t: 'text', v: 'forte' }] },
      { t: 'text', v: ' e ' },
      { t: 'em', c: [{ t: 'text', v: 'leve' }] }
    ]);
  });
});

describe('links {{kind:id}}', () => {
  it('usa o id como rótulo quando não há barra', () => {
    expect(parseInline('veja {{cond:cego}}')).toEqual([
      { t: 'text', v: 'veja ' },
      { t: 'link', kind: 'cond', id: 'cego', label: 'cego' }
    ]);
  });

  it('usa o rótulo informado após a barra', () => {
    expect(parseInline('{{spell:bola-de-fogo|Bola de Fogo}}')).toEqual([
      { t: 'link', kind: 'spell', id: 'bola-de-fogo', label: 'Bola de Fogo' }
    ]);
  });

  it('mantém {{ sem fechamento como texto', () => {
    expect(parseInline('abre {{cond:cego sem fim')).toEqual([{ t: 'text', v: 'abre {{cond:cego sem fim' }]);
  });
});
