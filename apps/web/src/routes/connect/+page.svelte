<script lang="ts">
	import RoomPanel from '$lib/components/RoomPanel.svelte';
	import {
		isLocalMode,
		isTauri,
		localServerError,
		normalizeServerUrl,
		SERVER_KEY,
		useLocalServer,
		useRemoteServer
	} from '$lib/api/server';

	const local = isLocalMode();
	const localError = localServerError();

	let url = $state(localStorage.getItem(SERVER_KEY) ?? '');
	let status = $state<string | null>(null);

	// Trocar de servidor recarrega o app: fichas, mesas e sessão em memória são do servidor anterior.
	async function connect(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		const base = normalizeServerUrl(url);
		status = 'Conectando…';
		try {
			const res = await fetch(`${base}/api/compendium`, { method: 'HEAD' });
			if (!res.ok) throw new Error(`HTTP ${res.status}`);
			if (!res.headers.get('content-type')?.includes('application/json')) {
				throw new Error('esse endereço não é um servidor RPG Board');
			}
			useRemoteServer(base);
			location.assign('/');
		} catch (err) {
			status = `Falha: ${err instanceof Error ? err.message : String(err)}`;
		}
	}

	function backToLocal(): void {
		useLocalServer();
		location.assign('/');
	}
</script>

<div class="stack">
	{#if !isTauri()}
		<section class="panel">
			<h1>Conectar</h1>
			<p class="muted">No navegador, o servidor é o próprio endereço desta página.</p>
		</section>
	{:else}
		{#if localError}<p class="error" role="alert">{localError}</p>{/if}

		{#if !local}
			<section class="panel">
				<h1>Você está na mesa de outra pessoa</h1>
				<p class="muted">Seus personagens deste PC continuam salvos aqui.</p>
				<button type="button" class="primary" onclick={backToLocal}>Voltar para este PC</button>
			</section>
		{:else if !localError}
			<section class="panel">
				<h1>Abrir minha sala</h1>
				<RoomPanel />
			</section>
		{/if}

		<section class="panel">
			<h1>Entrar na mesa de outra pessoa</h1>
			<p class="muted">
				Endereço que o Mestre passou (ex.: <code>http://25.10.20.30:7420</code>). Lá você usa uma conta
				daquele servidor e, na página da mesa, pode levar um personagem deste PC.
			</p>
			<form onsubmit={connect}>
				<input bind:value={url} aria-label="Endereço do servidor" placeholder="25.10.20.30:7420" required />
				<button class="primary">Conectar</button>
			</form>
			{#if status}<p class="small" role="status">{status}</p>{/if}
		</section>
	{/if}
</div>

<style>
	.stack {
		max-width: 32rem;
		margin: 2rem auto;
		display: grid;
		gap: 1rem;
	}
	form {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
</style>
