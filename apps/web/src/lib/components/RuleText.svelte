<script lang="ts">
  import { parseRichText, type Inline } from '$lib/richtext';
  import KeywordChip from './KeywordChip.svelte';

  let { text, depth = 0 }: { text: string; depth?: number } = $props();
  const blocks = $derived(parseRichText(text));
</script>

{#snippet inline(nodes: Inline[])}
  {#each nodes as node, i (i)}
    {#if node.t === 'text'}{node.v}{:else if node.t === 'strong'}<strong>{@render inline(node.c)}</strong>{:else if node.t === 'em'}<em>{@render inline(node.c)}</em>{:else}<KeywordChip kind={node.kind} id={node.id} label={node.label} {depth} />{/if}
  {/each}
{/snippet}

<div class="rule-text">
  {#each blocks as block, i (i)}
    {#if block.t === 'p'}
      <p>{@render inline(block.c)}</p>
    {:else if block.t === 'ul'}
      <ul>
        {#each block.items as item, j (j)}<li>{@render inline(item)}</li>{/each}
      </ul>
    {:else}
      <table>
        <thead>
          <tr>{#each block.head as cell, j (j)}<th>{@render inline(cell)}</th>{/each}</tr>
        </thead>
        <tbody>
          {#each block.rows as row, j (j)}
            <tr>{#each row as cell, k (k)}<td>{@render inline(cell)}</td>{/each}</tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/each}
</div>

<style>
  .rule-text p { margin: 0.4em 0; }
  .rule-text ul { margin: 0.4em 0; padding-left: 1.2em; }
  .rule-text table { border-collapse: collapse; margin: 0.5em 0; width: 100%; font-size: 0.92em; }
  .rule-text th, .rule-text td { border: 1px solid var(--border); padding: 0.25em 0.5em; text-align: left; }
  .rule-text th { color: var(--gold); }
</style>
