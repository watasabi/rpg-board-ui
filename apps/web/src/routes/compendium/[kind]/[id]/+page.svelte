<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import type { BackgroundDef, ClassDef, ConditionDef, CreatureDef, FeatDef, GlossaryEntry, ItemDef, SpeciesDef, SpellDef } from '$lib/api/generated';
  import { act, saveBuild } from '$lib/actions';
  import RuleText from '$lib/components/RuleText.svelte';
  import { formatDm, formatGrams, formatPc, formatSigned } from '$lib/format';
  import { ABILITIES, ABILITY_LABEL, ABILITY_SHORT, FEAT_CATEGORY_LABEL, ITEM_KIND_LABEL, SIZE_LABEL, SKILL_LABEL, spellDamageLabel } from '$lib/labels';
  import type { LinkKind } from '$lib/richtext';
  import { characters } from '$lib/stores/characters.svelte';
  import { compendium } from '$lib/stores/compendium.svelte';

  type Entry =
    | { kind: 'cond'; data: ConditionDef }
    | { kind: 'rule'; data: GlossaryEntry }
    | { kind: 'spell'; data: SpellDef }
    | { kind: 'item'; data: ItemDef }
    | { kind: 'feat'; data: FeatDef }
    | { kind: 'class'; data: ClassDef }
    | { kind: 'species'; data: SpeciesDef }
    | { kind: 'background'; data: BackgroundDef }
    | { kind: 'creature'; data: CreatureDef };

  const kind = $derived(page.params.kind as LinkKind);
  const id = $derived(page.params.id ?? '');
  const ficha = $derived(page.url.searchParams.get('ficha'));
  const back = $derived(ficha ? `?ficha=${encodeURIComponent(ficha)}` : '');

  let loadError = $state<string | null>(null);
  let message = $state<string | null>(null);
  let failure = $state<string | null>(null);
  let busy = $state(false);

  onMount(() => {
    compendium.load().catch((e: unknown) => {
      loadError = e instanceof Error ? e.message : 'Falha ao carregar o compêndio.';
    });
  });

  const entry = $derived.by((): Entry | null => {
    const c = compendium.data;
    if (!c) return null;
    switch (kind) {
      case 'cond': {
        const d = c.conditions[id];
        return d ? { kind: 'cond', data: d } : null;
      }
      case 'rule': {
        const d = c.glossary[id];
        return d ? { kind: 'rule', data: d } : null;
      }
      case 'spell': {
        const d = c.spells[id];
        return d ? { kind: 'spell', data: d } : null;
      }
      case 'item': {
        const d = c.items[id];
        return d ? { kind: 'item', data: d } : null;
      }
      case 'feat': {
        const d = c.feats[id];
        return d ? { kind: 'feat', data: d } : null;
      }
      case 'class': {
        const d = c.classes[id];
        return d ? { kind: 'class', data: d } : null;
      }
      case 'species': {
        const d = c.species[id];
        return d ? { kind: 'species', data: d } : null;
      }
      case 'background': {
        const d = c.backgrounds[id];
        return d ? { kind: 'background', data: d } : null;
      }
      case 'creature': {
        const d = c.creatures[id];
        return d ? { kind: 'creature', data: d } : null;
      }
      default:
        return null;
    }
  });

  function titleOf(e: Entry): string {
    return e.kind === 'rule' ? e.data.term : e.data.name;
  }

  function nameOf(kindKey: 'classes' | 'feats', key: string): string {
    const c = compendium.data;
    if (!c) return key;
    return c[kindKey][key]?.name ?? key;
  }

  function componentsText(c: SpellDef['components']): string {
    const parts = [c.v ? 'V' : '', c.s ? 'S' : '', c.m ? 'M' : ''].filter(Boolean);
    return parts.join(', ') + (c.m ? ` (${c.m.text})` : '');
  }

  async function addSpell(spell: SpellDef, fichaId: string): Promise<void> {
    const view = await characters.load(fichaId);
    if (!view || !('full' in view)) throw new Error('Sem permissão para editar esta ficha.');
    const build = $state.snapshot(view.full.build);
    if (build.spells.some((p) => p.spell_id === spell.id)) throw new Error('A magia já está na ficha.');
    const cls = build.classes.find((c) => spell.classes.includes(c.class_id));
    if (!cls) throw new Error('A magia não está na lista de classes da ficha.');
    build.spells.push({ spell_id: spell.id, class_id: cls.class_id, prepared: spell.level > 0 });
    await saveBuild(fichaId, view.version, build);
  }

  async function add(e: Entry): Promise<void> {
    if (!ficha) return;
    busy = true;
    message = null;
    failure = null;
    try {
      if (e.kind === 'item') {
        await act(ficha, { type: 'add_item', item: { kind: 'compendium', id: e.data.id }, qty: 1 });
      } else if (e.kind === 'spell') {
        await addSpell(e.data, ficha);
      }
      message = `${titleOf(e)} adicionado à ficha.`;
    } catch (err) {
      failure = err instanceof Error ? err.message : 'Falha ao adicionar à ficha.';
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head>
  <title>{entry ? `${titleOf(entry)} · Compêndio` : 'Compêndio'} · RPG Board</title>
</svelte:head>

<nav class="crumbs">
  <a href={`/compendium${back}`}>← Compêndio</a>
  {#if ficha}
    · <a href={`/characters/${ficha}`}>Voltar à ficha</a>
  {/if}
</nav>

{#if loadError}
  <p class="error" role="alert">{loadError}</p>
{:else if !compendium.ready}
  <p>Carregando compêndio…</p>
{:else if !entry}
  <p>Entrada não encontrada.</p>
{:else}
  {@const e = entry}
  <article>
    <h1>{titleOf(e)}</h1>

    {#if ficha && (e.kind === 'item' || e.kind === 'spell')}
      <div class="ficha-add">
        <button type="button" disabled={busy} onclick={() => add(e)}>Adicionar à ficha</button>
        {#if message}<span role="status">{message}</span>{/if}
        {#if failure}<span class="error" role="alert">{failure}</span>{/if}
      </div>
    {/if}

    {#if e.kind === 'spell'}
      {@const dmg = spellDamageLabel(e.data)}
      <p class="meta">
        {e.data.level === 0 ? 'Truque' : `${e.data.level}º Círculo`} · {e.data.school}{e.data.ritual ? ' · Ritual' : ''}{e.data.duration.concentration ? ' · Concentração' : ''}{dmg ? ` · ${dmg}` : ''}
      </p>
      <dl>
        <dt>Tempo de conjuração</dt>
        <dd>{e.data.casting_time.text}</dd>
        <dt>Alcance</dt>
        <dd>{e.data.range.text}</dd>
        <dt>Componentes</dt>
        <dd>{componentsText(e.data.components)}</dd>
        <dt>Duração</dt>
        <dd>{e.data.duration.text}</dd>
        <dt>Classes</dt>
        <dd>{e.data.classes.map((c) => nameOf('classes', c)).join(', ')}</dd>
      </dl>
      <RuleText text={e.data.text} />
      {#if e.data.higher_levels}
        <h2>Em círculos superiores</h2>
        <RuleText text={e.data.higher_levels} />
      {/if}
      {#if e.data.cantrip_upgrade}
        <h2>Aprimoramento de truque</h2>
        <RuleText text={e.data.cantrip_upgrade} />
      {/if}
    {:else if e.kind === 'item'}
      <p class="meta">{ITEM_KIND_LABEL[e.data.kind]} · {formatGrams(e.data.weight_g)} · {formatPc(e.data.cost_pc)}</p>
      {#if e.data.weapon}
        <p>Dano: {e.data.weapon.damage}</p>
      {/if}
      {#if e.data.armor}
        <p>CA base: {e.data.armor.base_ac}</p>
      {/if}
      <RuleText text={e.data.text} />
    {:else if e.kind === 'feat'}
      <p class="meta">{FEAT_CATEGORY_LABEL[e.data.category]}{e.data.repeatable ? ' · Repetível' : ''}</p>
      {#if e.data.prereq.text}
        <p>Pré-requisito: {e.data.prereq.text}</p>
      {/if}
      <RuleText text={e.data.text} />
    {:else if e.kind === 'cond'}
      <RuleText text={e.data.text} />
    {:else if e.kind === 'rule'}
      {#if e.data.tag}
        <p class="meta">{e.data.tag}</p>
      {/if}
      <RuleText text={e.data.text} />
    {:else if e.kind === 'class'}
      <p class="meta">Dado de vida d{e.data.hit_die} · Subclasse no nível {e.data.subclass_level}</p>
      {#each e.data.features as f (f.id)}
        <h2>{f.name} <small>Nível {f.level}</small></h2>
        <RuleText text={f.text} />
      {/each}
      {#if e.data.subclasses.length > 0}
        <h2>Subclasses</h2>
        {#each e.data.subclasses as s (s.id)}
          <h3>{s.name}</h3>
          <p>{s.summary}</p>
          <RuleText text={s.text} />
          {#each s.features as f (f.id)}
            <h4>{f.name} <small>Nível {f.level}</small></h4>
            <RuleText text={f.text} />
          {/each}
        {/each}
      {/if}
    {:else if e.kind === 'species'}
      <p class="meta">
        {e.data.creature_type} · {e.data.sizes.map((s) => SIZE_LABEL[s]).join(' ou ')} · Deslocamento {formatDm(e.data.speed_dm)}
      </p>
      {#each e.data.features as f (f.id)}
        <h2>{f.name} <small>Nível {f.level}</small></h2>
        <RuleText text={f.text} />
      {/each}
      {#each e.data.lineages as l (l.id)}
        <h2>Linhagem: {l.name}</h2>
        {#each l.features as f (f.id)}
          <h3>{f.name}</h3>
          <RuleText text={f.text} />
        {/each}
      {/each}
    {:else if e.kind === 'background'}
      <p>Atributos: {e.data.abilities.map((a) => ABILITY_LABEL[a]).join(', ')}</p>
      <p>Perícias: {e.data.skills.map((s) => SKILL_LABEL[s]).join(' e ')}</p>
      <p>Talento: <a href={`/compendium/feat/${e.data.feat}${back}`}>{nameOf('feats', e.data.feat)}</a></p>
    {:else if e.kind === 'creature'}
      <p class="meta">{SIZE_LABEL[e.data.size]} {e.data.ctype} · ND {e.data.cr}</p>
      <p>CA {e.data.ac} · PV {e.data.hp_avg} ({e.data.hp_dice}) · Deslocamento {e.data.speed_text}</p>
      <p class="abil">
        {#each ABILITIES as a, i (a)}
          <span>{ABILITY_SHORT[a]} {e.data.abilities[i]}</span>
        {/each}
      </p>
      {#if e.data.saves_text}<p>Salvaguardas: {e.data.saves_text}</p>{/if}
      {#if e.data.skills_text}<p>Perícias: {e.data.skills_text}</p>{/if}
      {#if e.data.senses_text}<p>Sentidos: {e.data.senses_text}</p>{/if}
      {#if e.data.languages_text}<p>Idiomas: {e.data.languages_text}</p>{/if}
      {#each e.data.traits as t (t.name)}
        <h3>{t.name}</h3>
        <RuleText text={t.text} />
      {/each}
      {#if e.data.actions.length > 0}
        <h2>Ações</h2>
        {#each e.data.actions as a (a.name)}
          <h3>
            {a.name}
            {#if a.attack_bonus !== null}<small>{formatSigned(a.attack_bonus)}</small>{/if}
          </h3>
          <RuleText text={a.text} />
        {/each}
      {/if}
    {/if}
  </article>
{/if}

<style>
  .crumbs {
    margin-bottom: 0.75rem;
    color: var(--muted);
  }
  .meta {
    color: var(--muted);
  }
  .ficha-add {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin: 0.75rem 0;
    flex-wrap: wrap;
  }
  .abil {
    display: flex;
    gap: 0.75rem;
    flex-wrap: wrap;
  }
  .error {
    color: var(--hp);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 0.25rem 1rem;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
</style>
