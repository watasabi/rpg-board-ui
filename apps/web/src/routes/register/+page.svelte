<script lang="ts">
	import { goto } from '$app/navigation';
	import { ApiError } from '$lib/api/client';
	import { session } from '$lib/stores/session.svelte';

	let username = $state('');
	let password = $state('');
	let error = $state<string | null>(null);
	let busy = $state(false);

	async function submit(ev: SubmitEvent): Promise<void> {
		ev.preventDefault();
		busy = true;
		error = null;
		try {
			await session.register(username.trim().toLowerCase(), password);
			await goto('/');
		} catch (err) {
			error =
				err instanceof ApiError
					? err.message
					: 'Não foi possível criar a conta.';
		} finally {
			busy = false;
		}
	}
</script>

<section class="panel narrow">
	<h1>Criar conta</h1>
	<form onsubmit={submit}>
		<label>Usuário <input bind:value={username} autocomplete="username" required minlength="3" maxlength="32" /></label>
		<span class="small muted">Letras minúsculas, números, <code>_ . -</code> (3 a 32).</span>
		<label>Senha <input type="password" bind:value={password} autocomplete="new-password" required minlength="8" /></label>
		<span class="small muted">Mínimo de 8 caracteres.</span>
		<button class="primary" disabled={busy}>Criar conta</button>
		{#if error}<p class="error small">{error}</p>{/if}
	</form>
	<p class="small"><a href="/login">Já tenho conta</a></p>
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
