import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { ClassDef } from './api/generated';
import { choiceAtLevel, languageChoice, masteryCount, maxCircle } from './build';

const load = (id: string): ClassDef =>
  JSON.parse(readFileSync(new URL(`../../../../content/classes/${id}.json`, import.meta.url), 'utf8')) as ClassDef;

describe('maxCircle com as classes reais', () => {
  const cases: [string, Record<number, number>][] = [
    // Regressão: a Magia de Pacto não usa slots_cols e dava sempre 0.
    ['bruxo', { 1: 1, 2: 1, 3: 2, 5: 3, 7: 4, 9: 5, 20: 5 }],
    ...['bardo', 'clerigo', 'druida', 'feiticeiro', 'mago'].map(
      (id): [string, Record<number, number>] => [id, { 1: 1, 2: 1, 3: 2, 5: 3, 9: 5, 17: 9, 20: 9 }]
    ),
    ...['artificeiro', 'guardiao', 'paladino'].map(
      (id): [string, Record<number, number>] => [id, { 1: 1, 4: 1, 5: 2, 9: 3, 13: 4, 17: 5, 20: 5 }]
    ),
    ['guerreiro', { 1: 0, 20: 0 }]
  ];
  it.each(cases)('%s', (id, expected) => {
    const cls = load(id);
    const actual = Object.fromEntries(Object.keys(expected).map((lv) => [lv, maxCircle(cls, Number(lv))]));
    expect(actual).toEqual(expected);
  });
});

// Regressão: quantidades "@scale…" eram lidas como 1 (invocações) ou 0 (maestrias).
describe('quantidades que crescem com o nível (regras de 2024)', () => {
  it('Invocações Místicas: quantidade e nível mínimo', () => {
    const cls = load('bruxo');
    const choice = cls.features.flatMap((f) => f.choices).find((c) => c.id === 'bruxo.invocacoes.escolha')!;
    const at = (level: number): { count: string; ids: string[] } => {
      const c = choiceAtLevel(choice, cls, level);
      return { count: c.count, ids: c.options.kind === 'ids' ? c.options.ids : [] };
    };
    expect([1, 2, 5, 7, 18].map((lv) => at(lv).count)).toEqual(['1', '3', '5', '6', '10']);
    expect(at(1).ids).not.toContain('bruxo.explosao-agonizante');
    expect(at(2).ids).toEqual(expect.arrayContaining(['bruxo.explosao-agonizante', 'bruxo.explosao-repulsiva']));
    expect(at(2).ids).not.toContain('bruxo.lamina-sedenta');
    expect(at(5).ids).toContain('bruxo.lamina-sedenta');
  });

  it('maestrias em arma', () => {
    expect([1, 4, 10].map((lv) => masteryCount(load('barbaro'), lv))).toEqual([2, 3, 4]);
    expect([1, 4, 10, 16].map((lv) => masteryCount(load('guerreiro'), lv))).toEqual([3, 4, 5, 6]);
    expect(masteryCount(load('paladino'), 1)).toBe(2);
    expect(masteryCount(load('mago'), 20)).toBe(0);
  });
});

it('idiomas da criação: só os comuns, sem o próprio Comum', () => {
  const list = JSON.parse(readFileSync(new URL('../../../../content/languages.json', import.meta.url), 'utf8')) as { id: string }[];
  const languages = Object.fromEntries(list.map((l) => [l.id, l]));
  const { options } = languageChoice({ languages } as unknown as Parameters<typeof languageChoice>[0]);
  const ids = options.kind === 'ids' ? options.ids : [];
  expect([...ids].sort()).toEqual(
    ['anao', 'draconico', 'elfico', 'gigante', 'gnomico', 'goblin', 'lingua-de-sinais-comum', 'orc', 'pequenino']
  );
});
