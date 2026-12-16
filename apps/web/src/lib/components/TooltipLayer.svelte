<script lang="ts">
  import { goto } from '$app/navigation';
  import { describeKeyword } from '$lib/keywords';
  import { tooltips, type TipKey } from '$lib/stores/tooltips.svelte';
  import RuleText from './RuleText.svelte';

  function infoOf(key: TipKey) {
    return describeKeyword(key.kind, key.id);
  }

  function onKey(ev: KeyboardEvent) {
    if (ev.key === 'Escape') tooltips.closeAll();
  }

  const hoverStyle = (x: number, y: number) => `left:${Math.min(x, window.innerWidth - 340)}px;top:${y + 6}px`;
</script>

<svelte:window onkeydown={onKey} />

{#each tooltips.hover as tip, i (i)}
  {@const info = infoOf(tip)}
  {#if info}
    <div
      class="tip hover"
      style={hoverStyle(tip.x, tip.y)}
      role="tooltip"
      onmouseenter={() => tooltips.cardEnter()}
      onmouseleave={() => tooltips.hoverLeave()}
    >
      <header>
        <strong>{info.title}</strong>
        {#if info.tag}<span class="tag">{info.tag}</span>{/if}
      </header>
      {#if info.text}<div class="body"><RuleText text={info.text} depth={i + 1} /></div>{/if}
      <button type="button" class="link" onclick={() => tooltips.pin(tip)}>Fixar</button>
    </div>
  {/if}
{/each}

<div class="pinned">
  {#each tooltips.pinned as tip, i (tip.kind + tip.id)}
    {@const info = infoOf(tip)}
    {#if info}
      <div class="tip pinned-card">
        <header>
          <strong>{info.title}</strong>
          <button type="button" class="close" aria-label="Fechar" onclick={() => tooltips.unpin(i)}>×</button>
        </header>
        {#if info.tag}<span class="tag">{info.tag}</span>{/if}
        {#if info.text}<div class="body"><RuleText text={info.text} /></div>{/if}
        {#if info.href}<button type="button" class="link" onclick={() => goto(info.href as string)}>Abrir no compêndio</button>{/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .tip {
    background: var(--panel-2);
    border: 1px solid var(--gold);
    border-radius: var(--radius);
    padding: 0.6rem 0.8rem;
    color: var(--text);
    box-shadow: 0 6px 24px #0008;
    font-size: 0.92rem;
  }
  .tip header { display: flex; justify-content: space-between; align-items: baseline; gap: 0.5rem; }
  .tip header strong { font-family: var(--font-heading); color: var(--gold); }
  .tag { display: block; color: var(--muted); font-size: 0.82rem; margin: 0.15rem 0; }
  .body { max-height: 40vh; overflow: auto; }
  .hover { position: fixed; z-index: 50; width: 320px; }
  .pinned { position: fixed; z-index: 60; right: 1rem; bottom: 1rem; display: flex; flex-direction: column; gap: 0.5rem; max-width: 340px; }
  .pinned-card { width: 320px; }
  .close, .link {
    background: transparent;
    border: none;
    color: var(--gold);
    cursor: pointer;
    font: inherit;
    padding: 0.2rem 0;
  }
  .close { font-size: 1.1rem; }
  @media (max-width: 767px) {
    .hover { left: 0 !important; right: 0; top: auto !important; bottom: 0; width: auto; max-height: 70vh; border-radius: 12px 12px 0 0; }
    .pinned { left: 0; right: 0; bottom: 0; max-width: none; }
    .pinned-card { width: auto; max-height: 70vh; overflow: auto; border-radius: 12px 12px 0 0; }
  }
</style>
