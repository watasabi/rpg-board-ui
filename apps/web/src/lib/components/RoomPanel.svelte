<script lang="ts">
	import { onMount } from 'svelte';
	import { currentRoom, openRoom, type Room } from '$lib/api/desktop';

	let room = $state<Room | null>(null);
	let error = $state<string | null>(null);
	let busy = $state(false);

	async function run(fn: () => Promise<Room | null>): Promise<void> {
		busy = true;
		error = null;
		try {
			room = await fn();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			busy = false;
		}
	}

	onMount(() => void run(currentRoom));
</script>

<div class="room">
	{#if room}
		<p><strong>Sala aberta.</strong> Passe aos jogadores o código da mesa e o endereço da rede em que eles estão:</p>
		<ul>
			{#each room.addresses as a (a.url)}
				<li><code>{a.url}</code> <span class="small muted">{a.network}</span></li>
			{:else}
				<li class="muted">Nenhuma rede encontrada. Ligue a VPN ou a rede e atualize.</li>
			{/each}
		</ul>
		<button type="button" class="ghost" disabled={busy} onclick={() => run(currentRoom)}>Atualizar endereços</button>
		<p class="small muted">A sala fica aberta até você fechar o app.</p>
	{:else}
		<button type="button" class="primary" disabled={busy} onclick={() => run(openRoom)}>Abrir sala</button>
		<p class="small muted">
			Deixa jogadores da sua rede ou VPN entrarem nas suas mesas. Se o Windows perguntar sobre o firewall, permita.
		</p>
	{/if}
	{#if error}<p class="error small" role="alert">{error}</p>{/if}
</div>

<style>
	ul {
		margin: 0.4rem 0;
		padding-left: 1.2rem;
	}
	code {
		user-select: all;
	}
</style>
