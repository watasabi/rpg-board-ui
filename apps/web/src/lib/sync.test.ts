import { describe, expect, it } from 'vitest';
import type { CharacterSheet } from './api/generated';
import { fingerprint, nextStep } from './sync';

describe('nextStep', () => {
	const base = { local: 'a', remote: 'b' };

	it('segue o lado que mudou', () => {
		expect(nextStep(base, base)).toBe('none');
		expect(nextStep(base, { local: 'a', remote: 'b2' })).toBe('pull');
		expect(nextStep(base, { local: 'a2', remote: 'b' })).toBe('push');
	});

	it('só há conflito quando os dois mudaram para conteúdos diferentes', () => {
		expect(nextStep(base, { local: 'a2', remote: 'b2' })).toBe('conflict');
		expect(nextStep(base, { local: 'c', remote: 'c' })).toBe('none');
	});
});

describe('fingerprint', () => {
	const sheet = (state: object): CharacterSheet => ({ build: { name: 'Kira' }, state }) as unknown as CharacterSheet;

	it('ignora o que é do combate e percebe o resto', () => {
		const a = fingerprint(sheet({ hp_current: 5, effects: [], concentration: null, turn: {} }));
		expect(fingerprint(sheet({ hp_current: 5, effects: [1], concentration: {}, turn: { a: 1 } }))).toBe(a);
		expect(fingerprint(sheet({ hp_current: 4, effects: [], concentration: null, turn: {} }))).not.toBe(a);
	});
});
