<script lang="ts">
  import type { LinkKind } from '$lib/richtext';
  import { tooltips } from '$lib/stores/tooltips.svelte';

  let { kind, id, label, depth = 0 }: { kind: LinkKind; id: string; label: string; depth?: number } = $props();

  function onEnter(ev: MouseEvent): void {
    const r = (ev.currentTarget as HTMLElement).getBoundingClientRect();
    tooltips.hoverStart(depth, { kind, id }, r.left, r.bottom);
  }
</script>

<button
  type="button"
  class="chip chip-{kind}"
  onmouseenter={onEnter}
  onmouseleave={() => tooltips.hoverLeave()}
  onclick={() => tooltips.pin({ kind, id })}
>{label}</button>

<style>
  .chip {
    display: inline;
    font: inherit;
    padding: 0 0.25em;
    border: none;
    border-bottom: 1px dotted currentColor;
    background: transparent;
    cursor: pointer;
    color: var(--muted);
  }
  .chip-cond { color: var(--warn); }
  .chip-spell { color: var(--magic); }
  .chip-item { color: #3a9a8f; }
  .chip-rule { color: var(--muted); }
  .chip-feature, .chip-feat, .chip-class, .chip-species, .chip-background, .chip-option { color: var(--gold); }
  .chip-creature { color: var(--text); }
  .chip-skill, .chip-ability { color: var(--muted); }
</style>
