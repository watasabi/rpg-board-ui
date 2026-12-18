import { describe, expect, it } from 'vitest';
import { normalizeServerUrl } from './server';

describe('normalizeServerUrl', () => {
  it('acrescenta http:// quando falta o esquema', () => {
    expect(normalizeServerUrl(' 25.10.20.30:7420/ ')).toBe('http://25.10.20.30:7420');
    expect(normalizeServerUrl('localhost:7420')).toBe('http://localhost:7420');
  });

  it('preserva o esquema informado e o vazio', () => {
    expect(normalizeServerUrl('https://mesa.exemplo//')).toBe('https://mesa.exemplo');
    expect(normalizeServerUrl('  ')).toBe('');
  });
});
