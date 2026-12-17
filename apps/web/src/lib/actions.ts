import { api } from './api/client';
import type { CharacterAction, CharacterBuild, CharacterSheet, RollResult } from './api/generated';
import type { ActionResponse, PreviewResponse } from './api/wire';
import { characters } from './stores/characters.svelte';

export function applySheet(id: string, sheet: CharacterSheet): void {
	characters.setSheet(id, sheet);
}

export async function act(id: string, action: CharacterAction, sourceCharacterId?: string): Promise<void> {
	const body = sourceCharacterId ? { action, source_character_id: sourceCharacterId } : { action };
	const res = await api<ActionResponse>(`/characters/${id}/actions`, { method: 'POST', body });
	applySheet(id, res.sheet);
}

export function rollFormula(formula: string): Promise<RollResult> {
	return api<RollResult>('/dice', { method: 'POST', body: { formula } });
}

export function previewCharacter(build: CharacterBuild): Promise<PreviewResponse> {
  return api<PreviewResponse>('/characters/preview', { method: 'POST', body: { build } });
}

export function createCharacter(build: CharacterBuild): Promise<CharacterSheet> {
	return api<CharacterSheet>('/characters', { method: 'POST', body: { build } });
}

export async function saveBuild(id: string, version: number, build: CharacterBuild): Promise<void> {
	await api(`/characters/${id}/build`, { method: 'PUT', body: { version, build } });
	await characters.load(id);
}

/** Vincula (ou desvincula, com `null`) o personagem a uma mesa. */
export async function setCampaign(id: string, campaignId: string | null): Promise<void> {
	await api(`/characters/${id}/campaign`, { method: 'PUT', body: { campaign_id: campaignId } });
	await characters.load(id);
}
