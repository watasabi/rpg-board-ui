<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError } from '$lib/api/client';
	import { session } from '$lib/stores/session.svelte';
	import { isTauri } from '$lib/api/server';

	let username = $state('');
	let password = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);

	async function submit(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		busy = true;
		error = null;
		try {
			await session.login(username.trim().toLowerCase(), password);
			await goto('/');
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Não foi possível entrar.';
		} finally {
			busy = false;
		}
	}
</script>

<section class="panel narrow">
	<h1>Entrar</h1>
	<form onsubmit={submit}>
		<label>Usuário <input bind:value={username} autocomplete="username" required /></label>
		<label>Senha <input type="password" bind:value={password} autocomplete="current-password" required /></label>
		<button class="primary" disabled={busy}>Entrar</button>
		{#if error}<p class="error small">{error}</p>{/if}
	</form>
	<p class="small">Sem conta? <a href="/register">Criar conta</a>{#if isTauri()} · <a href="/connect">Trocar servidor</a>{/if}</p>
</section>

<style>
	.narrow {
		max-width: 26rem;
		margin: 3rem auto;
	}
	form {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}
	label {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}
</style>
