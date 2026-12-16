<script lang="ts">
	import '../app.css';
	import { onMount, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { connectWs } from '$lib/api/ws';
	import { getToken } from '$lib/api/client';
	import { isTauri, SERVER_KEY } from '$lib/api/server';
	import ConnectionDot from '$lib/components/ConnectionDot.svelte';
	import ThemeSwitcher from '$lib/components/ThemeSwitcher.svelte';
	import TooltipLayer from '$lib/components/TooltipLayer.svelte';
	import { campaigns } from '$lib/stores/campaign.svelte';
	import { characters } from '$lib/stores/characters.svelte';
	import { compendium } from '$lib/stores/compendium.svelte';
	import { connection } from '$lib/stores/connection.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { theme } from '$lib/stores/theme.svelte';

	let { children }: { children: Snippet } = $props();

	const PUBLIC = ['/connect', '/login', '/register'];

	onMount(() => {
		theme.init();
		const path = page.url.pathname;
		if (isTauri() && !localStorage.getItem(SERVER_KEY)) {
			if (path !== '/connect') void goto('/connect');
			return;
		}
		if (!getToken()) {
			if (!PUBLIC.includes(path)) void goto('/login');
			return;
		}
		void (async () => {
			await session.loadMe();
			await Promise.all([compendium.load(), characters.loadList()]);
		})();
		return connectWs({
			onMessage: (msg) => {
				characters.apply(msg);
				campaigns.apply(msg);
			},
			onStatus: (status) => {
				connection.status = status;
			},
			onReconnected: () => {
				void characters.reloadAll();
				void campaigns.reloadAll();
			}
		});
	});

	async function logout(): Promise<void> {
		await session.logout();
		await goto('/login');
	}
</script>

<header class="topbar">
	<a class="brand" href="/">RPG Board</a>
	<nav>
		<a href="/">Personagens</a>
		<a href="/compendium">Compêndio</a>
	</nav>
	<div class="spacer"></div>
	<ThemeSwitcher />
	<ConnectionDot />
	{#if session.signedIn}
		<span class="small muted">{session.user?.username}</span>
		<button class="ghost" onclick={logout}>Sair</button>
	{/if}
</header>

<main>
	{@render children()}
</main>

<TooltipLayer />

<style>
	.topbar {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.5rem 1rem;
		background: var(--panel);
		border-bottom: 1px solid var(--border);
		position: sticky;
		top: 0;
		z-index: 10;
	}
	.brand {
		font-family: var(--font-heading);
		font-weight: var(--heading-weight);
		color: var(--gold);
		font-size: 1.2rem;
		text-decoration: none;
	}
	nav {
		display: flex;
		gap: 0.8rem;
	}
	nav a {
		color: var(--text);
	}
	.spacer {
		flex: 1;
	}
	main {
		padding: 1rem;
		max-width: 1400px;
		margin: 0 auto;
	}
</style>
