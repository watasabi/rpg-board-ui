<script lang="ts">
	import type { CharacterSheet } from '$lib/api/generated';
	import { links } from '$lib/stores/links.svelte';

	let busy = $state(false);

	const describe = (s: CharacterSheet): string =>
		`nível ${s.build.classes.reduce((n, c) => n + c.level, 0)}, PV ${s.state.hp_current}/${s.hp_max}`;

	async function keep(remoteId: string, side: 'local' | 'remote'): Promise<void> {
		busy = true;
		await links.resolve(remoteId, side);
		busy = false;
	}
</script>

{#each links.conflicts as c (c.remoteId)}
	<section class="panel sync" role="alert">
		<p>
			<strong>{c.local.build.name}</strong> mudou no seu PC e também nesta mesa. Qual versão vale? A outra será substituída.
		</p>
		<button type="button" disabled={busy} onclick={() => keep(c.remoteId, 'local')}>
			Usar a do meu PC ({describe(c.local)})
		</button>
		<button type="button" disabled={busy} onclick={() => keep(c.remoteId, 'remote')}>
			Usar a da mesa ({describe(c.remote)})
		</button>
	</section>
{/each}
{#if links.error}<p class="error small" role="alert">{links.error}</p>{/if}

<style>
	.sync {
		margin-bottom: 1rem;
	}
	.sync p {
		margin-top: 0;
	}
</style>
