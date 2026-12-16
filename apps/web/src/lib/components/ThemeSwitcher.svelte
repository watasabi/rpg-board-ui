<script lang="ts">
	import { theme, THEMES } from '$lib/stores/theme.svelte';
</script>

<div class="theme-switcher" role="radiogroup" aria-label="Tema visual">
	{#each THEMES as t (t.id)}
		<button
			type="button"
			class="swatch"
			class:active={theme.current === t.id}
			role="radio"
			aria-checked={theme.current === t.id}
			title={t.label}
			onclick={() => theme.set(t.id)}
			style={`background: linear-gradient(135deg, ${t.swatch[0]} 50%, ${t.swatch[1]} 50%);`}
		>
			<span class="sr-only">{t.label}</span>
		</button>
	{/each}
</div>

<style>
	.theme-switcher {
		display: flex;
		gap: 0.3rem;
	}
	.swatch {
		width: 1.3rem;
		height: 1.3rem;
		border-radius: 50%;
		border: 2px solid var(--border);
		padding: 0;
		cursor: pointer;
	}
	.swatch.active {
		border-color: var(--gold);
		box-shadow: 0 0 0 2px var(--bg), 0 0 0 3px var(--gold);
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
	}
</style>
