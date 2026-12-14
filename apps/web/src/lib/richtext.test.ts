import { describe, expect, it } from 'vitest';
import { parseInline, parseRichText } from './richtext';

describe('parseRichText', () => {
  it('separa parágrafos por linha em branco', () => {
    const blocks = parseRichText('Primeiro.\n\nSegundo.');
    expect(blocks).toEqual([
      { t: 'p', c: [{ t: 'text', v: 'Primeiro.' }] },
      { t: 'p', c: [{ t: 'text', v: 'Segundo.' }] }
    ]);
  });

  it('une linhas consecutivas de um mesmo parágrafo com espaço', () => {
    const blocks = parseRichText('linha um\nlinha dois');
    expect(blocks).toEqual([{ t: 'p', c: [{ t: 'text', v: 'linha um linha dois' }] }]);
  });

  it('monta listas com marcador "- "', () => {
    const blocks = parseRichText('- um\n- dois');
    expect(blocks).toEqual([
      {
        t: 'ul',
        items: [[{ t: 'text', v: 'um' }], [{ t: 'text', v: 'dois' }]]
      }
    ]);
  });

  it('monta tabela e ignora a linha separadora', () => {
    const blocks = parseRichText('| Nível | Bônus |\n|---|---|\n| 1 | +2 |');
    expect(blocks).toEqual([
      {
        t: 'table',
        head: [[{ t: 'text', v: 'Nível' }], [{ t: 'text', v: 'Bônus' }]],
        rows: [[[{ t: 'text', v: '1' }], [{ t: 'text', v: '+2' }]]]
      }
    ]);
  });
});

describe('parseInline', () => {
  it('aplica negrito e itálico', () => {
    expect(parseInline('**forte** e _leve_')).toEqual([
      { t: 'strong', c: [{ t: 'text', v: 'forte' }] },
      { t: 'text', v: ' e ' },
      { t: 'em', c: [{ t: 'text', v: 'leve' }] }
    ]);
  });

  it('converte link com rótulo', () => {
    expect(parseInline('veja {{cond:cego|Cego}}')).toEqual([
      { t: 'text', v: 'veja ' },
      { t: 'link', kind: 'cond', id: 'cego', label: 'Cego' }
    ]);
  });

  it('usa o id como rótulo quando não há rótulo', () => {
    expect(parseInline('{{spell:bola-de-fogo}}')).toEqual([
      { t: 'link', kind: 'spell', id: 'bola-de-fogo', label: 'bola-de-fogo' }
    ]);
  });

  it('mantém "{{" sem fechamento como texto', () => {
    expect(parseInline('abre {{cond:cego sem fim')).toEqual([{ t: 'text', v: 'abre {{cond:cego sem fim' }]);
  });
});
