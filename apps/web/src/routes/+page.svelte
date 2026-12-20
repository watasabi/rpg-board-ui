<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, ApiError } from '$lib/api/client';
	import type { CampaignListItem } from '$lib/api/wire';
	import { isLocalMode, isTauri } from '$lib/api/server';
	import type { CharacterSummary } from '$lib/api/generated';
	import { characters } from '$lib/stores/characters.svelte';
	import { compendium } from '$lib/stores/compendium.svelte';
	import { session } from '$lib/stores/session.svelte';

	let mesas = $state<CampaignListItem[]>([]);
	let newName = $state('');
	let inviteCode = $state('');
	let error = $state<string | null>(null);

	async function loadMesas(): Promise<void> {
		mesas = await api<CampaignListItem[]>('/campaigns');
	}

	$effect(() => {
		void loadMesas();
		void characters.loadList();
	});

	async function createMesa(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		error = null;
		try {
			const created = await api<{ id: string }>('/campaigns', {
				method: 'POST',
				body: { name: newName.trim() }
			});
			newName = '';
			await goto(`/campaigns/${created.id}`);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Não foi possível criar a mesa.';
		}
	}

	async function remove(question: string, path: string): Promise<void> {
		if (!confirm(question)) return;
		error = null;
		try {
			await api<void>(path, { method: 'DELETE' });
			await Promise.all([loadMesas(), characters.loadList()]);
		} catch (err) {
			error = err instanceof Error ? err.message : 'Não foi possível concluir.';
		}
	}

	function deleteCharacter(c: CharacterSummary): Promise<void> {
		const where = isTauri() && !isLocalMode() ? ' deste servidor? O personagem salvo no seu PC não é afetado.' : '?';
		return remove(`Excluir ${c.name}${where} Não dá para desfazer.`, `/characters/${c.id}`);
	}

	function deleteMesa(m: CampaignListItem): Promise<void> {
		return remove(
			`Excluir a mesa ${m.name}? Chat, histórico e combate serão apagados para todos, e não dá para desfazer. Os personagens continuam com seus donos.`,
			`/campaigns/${m.id}`
		);
	}

	function leaveMesa(m: CampaignListItem): Promise<void> {
		return remove(
			`Sair da mesa ${m.name}? Seus personagens saem dela, mas não são apagados.`,
			`/campaigns/${m.id}/members/${session.user?.id}`
		);
	}

	async function joinMesa(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		error = null;
		try {
			const joined = await api<{ id: string }>('/campaigns/join', {
				method: 'POST',
				body: { invite_code: inviteCode.trim().toUpperCase() }
			});
			inviteCode = '';
			await goto(`/campaigns/${joined.id}`);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Código de convite inválido.';
		}
	}
</script>

<div class="actions">
	<a class="button primary" href="/characters/new">Novo personagem</a>
	<form class="inline" onsubmit={createMesa}>
		<input bind:value={newName} placeholder="Nome da mesa" required />
		<button class="ghost">Criar mesa</button>
	</form>
	<form class="inline" onsubmit={joinMesa}>
		<input bind:value={inviteCode} placeholder="Código de convite" maxlength="6" required />
		<button class="ghost">Entrar com código</button>
	</form>
</div>
{#if error}<p class="error small">{error}</p>{/if}

<div class="columns">
	<section class="panel">
		<h2>Meus Personagens</h2>
		{#if characters.owned.length === 0}
			<p class="muted">Nenhum personagem ainda.</p>
		{/if}
		<ul class="list">
			{#each characters.owned as c (c.id)}
				<li>
					<a href={`/characters/${c.id}`}>{c.name}</a>
					<span class="small muted">
						{c.classes.map(([id, lvl]) => `${compendium.data?.classes[id]?.name ?? id} ${lvl}`).join(' / ')}
					</span>
					<span class="manage">
						<a class="button ghost" href={`/characters/${c.id}/edit`}>Editar</a>
						<a class="button ghost" href={`/characters/${c.id}/level-up`}>Subir de nível</a>
						<button type="button" class="danger" aria-label={`Excluir ${c.name}`} onclick={() => deleteCharacter(c)}>Excluir</button>
					</span>
				</li>
			{/each}
		</ul>
	</section>

	<section class="panel">
		<h2>Minhas Mesas</h2>
		{#if mesas.length === 0}
			<p class="muted">Você ainda não participa de nenhuma mesa.</p>
		{/if}
		<ul class="list">
			{#each mesas as m (m.id)}
				<li>
					<a href={`/campaigns/${m.id}`}>{m.name}</a>
					<span class="badge">{m.role === 'gm' ? 'Mestre' : 'Jogador'}</span>
					<span class="manage">
						{#if m.role === 'gm'}
							<button type="button" class="danger" aria-label={`Excluir mesa ${m.name}`} onclick={() => deleteMesa(m)}>Excluir</button>
						{:else}
							<button type="button" class="ghost" aria-label={`Sair da mesa ${m.name}`} disabled={!session.user} onclick={() => leaveMesa(m)}>Sair da mesa</button>
						{/if}
					</span>
				</li>
			{/each}
		</ul>
	</section>
</div>

<style>
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.8rem;
		align-items: center;
		margin-bottom: 1rem;
	}
	.inline {
		display: flex;
		gap: 0.4rem;
	}
	.columns {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem;
	}
	.list {
		list-style: none;
		padding: 0;
		margin: 0;
	}
	.list li {
		padding: 0.4rem 0;
		border-bottom: 1px solid var(--border);
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}
	.manage {
		display: flex;
		gap: 0.4rem;
		margin-left: auto;
	}
	@media (max-width: 768px) {
		.columns {
			grid-template-columns: 1fr;
		}
	}
</style>
