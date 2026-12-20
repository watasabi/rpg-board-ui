import { api, ApiError } from '$lib/api/client';
import type { CharacterSheet, CharacterSummary } from '$lib/api/generated';
import { isLocalMode, isTauri, localServer } from '$lib/api/server';
import type { CharacterFull, CharacterList, CharacterView } from '$lib/api/wire';
import { fingerprint, nextStep, type SyncBase } from '$lib/sync';
import { characters } from './characters.svelte';

/** Id da cópia no servidor da mesa → personagem deste PC e base da última sincronização. */
const LINKS_KEY = 'rpg.links';
type Link = SyncBase & { localId: string };

export type Conflict = { remoteId: string; local: CharacterSheet; remote: CharacterSheet };

function read(): Record<string, Link> {
	return JSON.parse(localStorage.getItem(LINKS_KEY) ?? '{}') as Record<string, Link>;
}

function write(remoteId: string, link: Link | null): void {
	const links = read();
	if (link) links[remoteId] = link;
	else delete links[remoteId];
	localStorage.setItem(LINKS_KEY, JSON.stringify(links));
}

async function fetchFull(id: string, local: boolean): Promise<CharacterFull | null> {
	try {
		const view = await api<CharacterView>(`/characters/${id}`, local ? { server: await localServer() } : {});
		return 'full' in view ? view : null;
	} catch (e) {
		if (e instanceof ApiError && e.status === 404) return null;
		throw e;
	}
}

/**
 * Mantém iguais o personagem deste PC e a cópia dele na mesa de outra pessoa.
 * Só age com o app conectado a outro servidor: é quando os dois lados estão ao alcance.
 */
class Links {
	conflicts = $state<Conflict[]>([]);
	error = $state<string | null>(null);

	private queue: Promise<void> = Promise.resolve();
	private waiting = new Set<string>();

	/** Cópia do personagem local que já existe no servidor atual. */
	private copyOf(localId: string): string | undefined {
		const links = read();
		return characters.owned.find((c) => links[c.id]?.localId === localId)?.id;
	}

	async localCharacters(): Promise<CharacterSummary[]> {
		const list = await api<CharacterList>('/characters', { server: await localServer() });
		return list.owned;
	}

	/** Põe um personagem deste PC na mesa, reaproveitando a cópia que já estiver no servidor. */
	async bring(localId: string, campaignId: string): Promise<void> {
		await characters.loadList();
		let remoteId = this.copyOf(localId);
		if (remoteId === undefined) remoteId = await this.copy(localId);
		else await this.sync(remoteId);
		await api(`/characters/${remoteId}/campaign`, { method: 'PUT', body: { campaign_id: campaignId } });
		await characters.loadList();
	}

	private async copy(localId: string): Promise<string> {
		const source = await fetchFull(localId, true);
		if (!source) throw new Error('Esse personagem não existe mais neste PC.');
		const { build, state } = source.full;
		const copy = await api<CharacterSheet>('/characters', { method: 'POST', body: { build, state } });
		const carried = (s: typeof state): string => JSON.stringify([s.inventory, s.currency, s.journal]);
		if (carried(copy.state) !== carried(state)) {
			// Versão antiga ignora `state`: sincronizar depois apagaria o inventário original.
			await api(`/characters/${copy.id}`, { method: 'DELETE' });
			throw new Error('O app de quem abriu a sala está desatualizado. Peça para instalar a versão nova.');
		}
		write(copy.id, { localId, local: fingerprint(source.full), remote: fingerprint(copy) });
		return copy.id;
	}

	/** Sincroniza todas as cópias que este usuário tem no servidor atual. */
	async syncAll(): Promise<void> {
		if (!isTauri() || isLocalMode()) return;
		const links = read();
		await Promise.all(characters.owned.filter((c) => links[c.id]).map((c) => this.sync(c.id)));
	}

	/** Uma de cada vez; pedidos repetidos na fila viram um só, pois cada um relê os dois lados. */
	sync(remoteId: string): Promise<void> {
		if (!isTauri() || isLocalMode() || !read()[remoteId]) return Promise.resolve();
		if (!this.waiting.has(remoteId)) {
			this.waiting.add(remoteId);
			this.enqueue(() => {
				this.waiting.delete(remoteId);
				return this.reconcile(remoteId);
			});
		}
		return this.queue;
	}

	/** Resolve um conflito com o lado escolhido pelo usuário. */
	resolve(remoteId: string, keep: 'local' | 'remote'): Promise<void> {
		this.enqueue(() => this.reconcile(remoteId, keep === 'local' ? 'push' : 'pull'));
		return this.queue;
	}

	private enqueue(task: () => Promise<void>): void {
		this.queue = this.queue.then(async () => {
			try {
				await task();
				this.error = null;
			} catch (e) {
				this.error = `Personagem não sincronizado: ${e instanceof Error ? e.message : String(e)}`;
			}
		});
	}

	private async reconcile(remoteId: string, forced?: 'push' | 'pull'): Promise<void> {
		const link = read()[remoteId];
		if (!link) return;
		const [local, remote] = await Promise.all([fetchFull(link.localId, true), fetchFull(remoteId, false)]);
		if (!local) write(remoteId, null);
		const others = this.conflicts.filter((c) => c.remoteId !== remoteId);
		if (!local || !remote) {
			this.conflicts = others;
			return;
		}

		const now = { local: fingerprint(local.full), remote: fingerprint(remote.full) };
		const step = forced ?? nextStep(link, now);
		if (step === 'conflict') {
			this.conflicts = [...others, { remoteId, local: local.full, remote: remote.full }];
			return;
		}
		if (step === 'pull') {
			now.local = await this.replace(local, remote, link.localId, true);
		} else if (step === 'push') {
			now.remote = await this.replace(remote, local, remoteId, false);
		}
		write(remoteId, { localId: link.localId, ...now });
		this.conflicts = others;
	}

	/** Grava `source` sobre `target` e devolve como o servidor guardou. */
	private async replace(target: CharacterFull, source: CharacterFull, id: string, local: boolean): Promise<string> {
		const { build, state } = source.full;
		const saved = await api<CharacterFull>(`/characters/${id}/build`, {
			method: 'PUT',
			body: { version: target.version, build, state },
			...(local && { server: await localServer() })
		});
		return fingerprint(saved.full);
	}
}

export const links = new Links();
