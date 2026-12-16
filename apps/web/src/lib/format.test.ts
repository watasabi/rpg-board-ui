import { describe, expect, it } from 'vitest';
import { formatCoins, formatDm, formatGoldPc, formatGrams, formatPc } from './format';

describe('formatDm', () => {
  it('converte decímetros em metros com vírgula', () => {
    expect(formatDm(15)).toBe('1,5 m');
    expect(formatDm(30)).toBe('3 m');
  });
});

describe('formatGrams', () => {
  it('converte gramas em quilos com vírgula', () => {
    expect(formatGrams(6500)).toBe('6,5 kg');
  });

  it('mantém gramas abaixo de 1 kg', () => {
    expect(formatGrams(500)).toBe('500 g');
  });
});

describe('formatPc', () => {
  it('converte cobre total em moedas de maior valor', () => {
    expect(formatPc(105)).toBe('1 PO 5 PC');
  });

  it('usa PL para o maior valor', () => {
    expect(formatPc(1000)).toBe('1 PL');
  });
});

describe('formatGoldPc', () => {
  it('converte cobre total em ouro com vírgula, sem quebrar em outras moedas', () => {
    expect(formatGoldPc(15500)).toBe('155 PO');
    expect(formatGoldPc(400)).toBe('4 PO');
    expect(formatGoldPc(50)).toBe('0,5 PO');
  });
});

describe('formatCoins', () => {
  it('mostra "1 PO 5 PP" ignorando zeros', () => {
    expect(formatCoins({ pl: 0, po: 1, pe: 0, pp: 5, pc: 0 })).toBe('1 PO 5 PP');
  });

  it('mostra 0 PC quando não há moedas', () => {
    expect(formatCoins({ pl: 0, po: 0, pe: 0, pp: 0, pc: 0 })).toBe('0 PC');
  });
});
