<script lang="ts">
	import { goto } from '$app/navigation';
	import { SERVER_KEY } from '$lib/api/server';

	let url = $state(localStorage.getItem(SERVER_KEY) ?? 'http://localhost:7420');
	let status = $state<string | null>(null);

	async function test(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		const base = url.trim().replace(/\/+$/, '');
		status = 'Testando…';
		try {
			const res = await fetch(`${base}/api/compendium`, { method: 'HEAD' });
			if (!res.ok && res.status !== 304) throw new Error(`HTTP ${res.status}`);
			localStorage.setItem(SERVER_KEY, base);
			await goto('/login');
		} catch (err) {
			status = `Falha: ${err instanceof Error ? err.message : String(err)}`;
		}
	}
</script>

<section class="panel narrow">
	<h1>Servidor</h1>
	<p class="muted">Endereço do servidor RPG Board (ex.: <code>http://192.168.0.10:7420</code>).</p>
	<form onsubmit={test}>
		<input bind:value={url} aria-label="URL do servidor" />
		<button class="primary">Testar conexão</button>
	</form>
	{#if status}<p class="small">{status}</p>{/if}
</section>

<style>
	.narrow {
		max-width: 28rem;
		margin: 3rem auto;
	}
	form {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
</style>
