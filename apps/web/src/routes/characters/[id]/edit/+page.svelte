<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import type { CharacterBuild } from '$lib/api/generated';
  import { saveBuild } from '$lib/actions';
  import CharacterWizard from '$lib/components/CharacterWizard.svelte';
  import { characters } from '$lib/stores/characters.svelte';
  import { compendium } from '$lib/stores/compendium.svelte';

  const id = $derived(page.params.id ?? '');

  let initial = $state<CharacterBuild | null>(null);
  let version = $state(0);
  let loadError = $state<string | null>(null);

  onMount(async () => {
    try {
      await compendium.load();
      const view = await characters.load(id);
      if (!view || !('full' in view)) {
        loadError = 'Ficha não encontrada ou sem permissão para editar.';
        return;
      }
      version = view.version;
      initial = $state.snapshot(view.full.build);
    } catch (e) {
      loadError = e instanceof Error ? e.message : 'Falha ao carregar a ficha.';
    }
  });

  async function submit(build: CharacterBuild): Promise<void> {
    await saveBuild(id, version, build);
    await goto(`/characters/${id}`);
  }
</script>

<svelte:head>
  <title>Editar personagem · RPG Board</title>
</svelte:head>

<h1>Editar personagem</h1>

{#if loadError}
  <p class="error" role="alert">{loadError}</p>
{:else if compendium.data && initial}
  <CharacterWizard comp={compendium.data} initial={initial} submitLabel="Salvar alterações" editing onSubmit={submit} />
{:else}
  <p>Carregando ficha…</p>
{/if}

<style>
  .error {
    color: var(--hp);
  }
</style>
