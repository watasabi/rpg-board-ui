<script lang="ts">
	import '../app.css';
	import { onMount, untrack, type Snippet } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import { connectWs } from '$lib/api/ws';
	import { isLocalMode, isTauri, serverUrl } from '$lib/api/server';
	import ConnectionDot from '$lib/components/ConnectionDot.svelte';
	import SyncBanner from '$lib/components/SyncBanner.svelte';
	import ThemeSwitcher from '$lib/components/ThemeSwitcher.svelte';
	import TooltipLayer from '$lib/components/TooltipLayer.svelte';
	import { campaigns } from '$lib/stores/campaign.svelte';
	import { characters } from '$lib/stores/characters.svelte';
	import { compendium } from '$lib/stores/compendium.svelte';
	import { connection } from '$lib/stores/connection.svelte';
	import { links } from '$lib/stores/links.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { theme } from '$lib/stores/theme.svelte';

	let { children }: { children: Snippet } = $props();

	const PUBLIC = ['/connect', '/login', '/register'];

	const local = isLocalMode();

	// Guarda de rota: sem servidor só há `/connect`; sem sessão só as telas públicas.
	afterNavigate(() => {
		const path = page.url.pathname;
		if (serverUrl() === '') {
			if (path !== '/connect') void goto('/connect');
		} else if (local && (path === '/login' || path === '/register')) {
			void goto('/');
		} else if (!session.signedIn && !PUBLIC.includes(path)) {
			void goto('/login');
		}
	});

	onMount(() => theme.init());

	// Segue a sessão: o login acontece sem recarregar a página.
	$effect(() => {
		if (!session.signedIn) return;
		return untrack(start);
	});

	function start(): () => void {
		void (async () => {
			await session.loadMe();
			await Promise.all([compendium.load(), characters.loadList()]);
			await links.syncAll();
		})();
		return connectWs({
			onMessage: (msg) => {
				characters.apply(msg);
				campaigns.apply(msg);
				if (msg.type === 'character') void links.sync(msg.id);
			},
			onStatus: (status) => {
				connection.status = status;
			},
			onReconnected: () => {
				void characters.reloadAll().then(() => links.syncAll());
				void campaigns.reloadAll();
			}
		});
	}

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
	{#if isTauri()}
		<a class="button ghost" href="/connect">{local ? 'Conectar' : 'Conectado a outra mesa'}</a>
	{/if}
	<ThemeSwitcher />
	<ConnectionDot />
	{#if session.signedIn && !local}
		<span class="small muted">{session.user?.username}</span>
		<button class="ghost" onclick={logout}>Sair</button>
	{/if}
</header>

<main>
	<SyncBanner />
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
