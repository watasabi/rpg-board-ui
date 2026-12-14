<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import type { CharacterBuild } from '$lib/api/generated';
  import { createCharacter } from '$lib/actions';
  import { emptyBuild } from '$lib/build';
  import CharacterWizard from '$lib/components/CharacterWizard.svelte';
  import { compendium } from '$lib/stores/compendium.svelte';

  const initial = emptyBuild();
  let loadError = $state<string | null>(null);

  onMount(() => {
    compendium.load().catch((e: unknown) => {
      loadError = e instanceof Error ? e.message : 'Falha ao carregar o compêndio.';
    });
  });

  async function submit(build: CharacterBuild): Promise<void> {
    const sheet = await createCharacter(build);
    await goto(`/characters/${sheet.id}`);
  }
</script>

<svelte:head>
  <title>Novo personagem · RPG Board</title>
</svelte:head>

<h1>Novo personagem</h1>

{#if loadError}
  <p class="error" role="alert">{loadError}</p>
{:else if compendium.data}
  <CharacterWizard comp={compendium.data} {initial} submitLabel="Criar personagem" onSubmit={submit} />
{:else}
  <p>Carregando compêndio…</p>
{/if}

<style>
  .error {
    color: var(--hp);
  }
</style>
