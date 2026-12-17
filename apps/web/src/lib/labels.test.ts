import { describe, expect, it } from 'vitest';
import { senseLabel } from './labels';

describe('senseLabel', () => {
  it('usa o nome em pt-BR para sentidos conhecidos', () => {
    expect(senseLabel('visao-no-escuro')).toBe('Visão no Escuro');
    expect(senseLabel('visao-as-cegas')).toBe('Visão às Cegas');
  });

  it('humaniza um id desconhecido como alternativa', () => {
    expect(senseLabel('faro-apurado')).toBe('Faro Apurado');
  });
});
