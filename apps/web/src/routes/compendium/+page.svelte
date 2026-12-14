<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { catalogRows } from '$lib/catalog';
  import { normalizeSearch } from '$lib/format';
  import { compendium } from '$lib/stores/compendium.svelte';
  import type { LinkKind } from '$lib/richtext';

  const KINDS: { value: LinkKind; label: string }[] = [
    { value: 'spell', label: 'Magias' },
    { value: 'feat', label: 'Talentos' },
    { value: 'item', label: 'Itens' },
    { value: 'creature', label: 'Criaturas' },
    { value: 'cond', label: 'Condições' },
    { value: 'rule', label: 'Glossário' },
    { value: 'class', label: 'Classes' },
    { value: 'species', label: 'Espécies' },
    { value: 'background', label: 'Antecedentes' }
  ];
  const MAX_SHOWN = 300;

  let kind = $state<LinkKind>('spell');
  let query = $state('');
  let level = $state('');
  let school = $state('');
  let classId = $state('');
  let loadError = $state<string | null>(null);

  const ficha = $derived(page.url.searchParams.get('ficha'));
  const back = $derived(ficha ? `?ficha=${encodeURIComponent(ficha)}` : '');

  onMount(() => {
    compendium.load().catch((e: unknown) => {
      loadError = e instanceof Error ? e.message : 'Falha ao carregar o compêndio.';
    });
  });

  const comp = $derived(compendium.data);
  const rows = $derived(comp ? catalogRows(comp) : []);
  const schools = $derived([...new Set(rows.filter((r) => r.kind === 'spell').map((r) => r.school ?? ''))].sort());
  const spellClasses = $derived(
    [...new Set(rows.filter((r) => r.kind === 'spell').flatMap((r) => r.classes))]
      .map((id) => ({ id, name: comp?.classes[id]?.name ?? id }))
      .sort((a, b) => a.name.localeCompare(b.name, 'pt-BR'))
  );

  const results = $derived.by(() => {
    const q = normalizeSearch(query.trim());
    return rows
      .filter((r) => {
        if (r.kind !== kind) return false;
        if (q && !normalizeSearch(r.name).includes(q)) return false;
        if (kind !== 'spell') return true;
        if (level !== '' && String(r.level) !== level) return false;
        if (school !== '' && r.school !== school) return false;
        return classId === '' || r.classes.includes(classId);
      })
      .sort((a, b) => a.name.localeCompare(b.name, 'pt-BR'));
  });
  const shown = $derived(results.slice(0, MAX_SHOWN));
</script>

<svelte:head>
  <title>Compêndio · RPG Board</title>
</svelte:head>

<header class="top">
  <h1>Compêndio</h1>
  {#if ficha}
    <a href={`/characters/${ficha}`}>← Voltar à ficha</a>
  {/if}
</header>

{#if loadError}
  <p class="error" role="alert">{loadError}</p>
{:else if !comp}
  <p>Carregando compêndio…</p>
{:else}
  <form class="filters" onsubmit={(e) => e.preventDefault()}>
    <label>
      Tipo
      <select bind:value={kind}>
        {#each KINDS as k (k.value)}
          <option value={k.value}>{k.label}</option>
        {/each}
      </select>
    </label>
    <label class="grow">
      Buscar
      <input type="search" bind:value={query} placeholder="Nome" />
    </label>
    {#if kind === 'spell'}
      <label>
        Círculo
        <select bind:value={level}>
          <option value="">Todos</option>
          {#each [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] as n (n)}
            <option value={String(n)}>{n === 0 ? 'Truque' : `${n}º`}</option>
          {/each}
        </select>
      </label>
      <label>
        Escola
        <select bind:value={school}>
          <option value="">Todas</option>
          {#each schools as s (s)}
            <option value={s}>{s}</option>
          {/each}
        </select>
      </label>
      <label>
        Classe
        <select bind:value={classId}>
          <option value="">Todas</option>
          {#each spellClasses as c (c.id)}
            <option value={c.id}>{c.name}</option>
          {/each}
        </select>
      </label>
    {/if}
  </form>

  <p class="count">{results.length} resultado{results.length === 1 ? '' : 's'}{results.length > MAX_SHOWN ? ` (mostrando ${MAX_SHOWN})` : ''}</p>

  <ul class="entries">
    {#each shown as r (r.kind + r.id)}
      <li>
        <a href={`/compendium/${r.kind}/${r.id}${back}`}>{r.name}</a>
        <span class="meta">{r.meta}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .top {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1rem;
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    align-items: end;
    margin-bottom: 0.75rem;
  }
  .filters label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    color: var(--muted);
    font-size: 0.9rem;
  }
  .filters .grow {
    flex: 1 1 14rem;
  }
  .filters input,
  .filters select {
    background: var(--panel-2);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 0.35rem 0.5rem;
  }
  .count {
    color: var(--muted);
    font-size: 0.9rem;
  }
  .entries {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .entries li {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.45rem 0;
    border-bottom: 1px solid var(--border);
  }
  .meta {
    color: var(--muted);
    font-size: 0.9rem;
  }
  .error {
    color: var(--hp);
  }
</style>
