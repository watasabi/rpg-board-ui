<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, ApiError } from '$lib/api/client';
	import type { CampaignListItem } from '$lib/api/wire';
	import { characters } from '$lib/stores/characters.svelte';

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
						{c.classes.map(([id, lvl]) => `${id} ${lvl}`).join(' / ')}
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
		justify-content: space-between;
		gap: 0.5rem;
	}
	@media (max-width: 768px) {
		.columns {
			grid-template-columns: 1fr;
		}
	}
</style>
