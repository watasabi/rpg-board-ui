import { describe, expect, it } from 'vitest';
import { formatCoins, formatDm, formatGrams, formatPc } from './format';

describe('formatação de unidades', () => {
  it('distância em decímetros vira metros com vírgula', () => {
    expect(formatDm(15)).toBe('1,5 m');
    expect(formatDm(9n)).toBe('0,9 m');
    expect(formatDm(90)).toBe('9 m');
  });

  it('peso em gramas vira quilos com vírgula', () => {
    expect(formatGrams(6500)).toBe('6,5 kg');
    expect(formatGrams(500)).toBe('500 g');
  });

  it('moedas listam só os tipos não zerados', () => {
    expect(formatCoins({ pl: 0, po: 1, pe: 0, pp: 5, pc: 0 })).toBe('1 PO 5 PP');
    expect(formatPc(150)).toBe('1 PO 1 PE');
  });
});
