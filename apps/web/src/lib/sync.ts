import type { CharacterSheet } from './api/generated';

/** Conteúdo das duas cópias de um personagem na última vez em que estavam iguais. */
export type SyncBase = { local: string; remote: string };
export type SyncStep = 'none' | 'pull' | 'push' | 'conflict';

/** O que é sincronizado. Efeitos, Concentração e turno pertencem ao combate de cada servidor. */
export function fingerprint(sheet: Pick<CharacterSheet, 'build' | 'state'>): string {
	const { effects: _e, concentration: _c, turn: _t, ...state } = sheet.state;
	return JSON.stringify([sheet.build, state], (_k, v: unknown) => (typeof v === 'bigint' ? Number(v) : v));
}

/**
 * Vale o lado que mudou desde a última sincronização. Cada lado é comparado com a própria base,
 * porque versões diferentes do servidor podem gravar a mesma ficha com campos diferentes.
 */
export function nextStep(base: SyncBase, now: SyncBase): SyncStep {
	if (now.local === now.remote) return 'none';
	const localChanged = now.local !== base.local;
	const remoteChanged = now.remote !== base.remote;
	if (localChanged && remoteChanged) return 'conflict';
	if (localChanged) return 'push';
	return remoteChanged ? 'pull' : 'none';
}
