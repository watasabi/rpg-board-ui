<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import type { ChoiceDef, CharacterBuild, HpChoice, Issue, Skill } from '$lib/api/generated';
  import { previewCharacter, saveBuild } from '$lib/actions';
  import { choiceCount } from '$lib/choices';
  import { catalogValues } from '$lib/catalog';
  import { formatSigned } from '$lib/format';
  import {
    choiceAtLevel,
    choiceSelection,
    columnNumber,
    featChoiceSelection,
    featuresAtLevel,
    masteryChoice,
    masteryCount,
    maxCircle,
    setChoice,
    setFeatChoice,
    syncHp,
    totalLevel
  } from '$lib/build';
  import ChoiceInput from '$lib/components/ChoiceInput.svelte';
  import RuleText from '$lib/components/RuleText.svelte';
  import type { PreviewResponse } from '$lib/api/wire';
  import { characters } from '$lib/stores/characters.svelte';
  import { compendium } from '$lib/stores/compendium.svelte';

  const id = $derived(page.params.id ?? '');
  const comp = $derived(compendium.data);

  let base = $state.raw<CharacterBuild | null>(null);
  let version = $state(0);
  // Escolhas do usuário (escolhas de característica, talentos e magias). Começa como cópia da base.
  let picks = $state<CharacterBuild | null>(null);
  let target = $state('0');
  let newClassId = $state('');
  let hpMode = $state<'fixed' | 'roll_pending'>('fixed');
  let subclassId = $state('');
  let preview = $state<PreviewResponse | null>(null);
  let previewError = $state<string | null>(null);
  let loadError = $state<string | null>(null);
  let saveError = $state<string | null>(null);
  let saving = $state(false);

  onMount(async () => {
    try {
      await compendium.load();
      const view = await characters.load(id);
      if (!view || !('full' in view)) {
        loadError = 'Ficha não encontrada ou sem permissão para editar.';
        return;
      }
      version = view.version;
      base = $state.snapshot(view.full.build);
      picks = $state.snapshot(view.full.build);
    } catch (e) {
      loadError = e instanceof Error ? e.message : 'Falha ao carregar a ficha.';
    }
  });

  const isNew = $derived(target === 'new');
  const entryIndex = $derived(isNew ? -1 : Number(target));
  const curEntry = $derived(base && !isNew ? base.classes[entryIndex] : undefined);
  const cls = $derived.by(() => {
    if (!comp) return undefined;
    return isNew ? comp.classes[newClassId] : comp.classes[curEntry?.class_id ?? ''];
  });
  const newLevel = $derived((curEntry?.level ?? 0) + 1);
  const total = $derived(base ? totalLevel(base) : 0);
  const subclassNeeded = $derived(
    !!cls && newLevel >= cls.subclass_level && !curEntry?.subclass_id
  );
  const effectiveSubclass = $derived(curEntry?.subclass_id ?? (subclassId || null));

  /** Perícias já concedidas (classe + antecedente + outros talentos), para talentos com escolha
   * de perícia (ex.: Habilidoso) não oferecerem de novo uma que o personagem já tem. */
  const skillCtx = $derived.by(() => {
    if (!comp || !base) return { skills: [], feats: [] };
    const classSkills = base.classes.flatMap((e) => {
      const c = comp.classes[e.class_id];
      return c ? choiceSelection(base!, c.skill_choice.id) : [];
    });
    const bgSkills = comp.backgrounds[base.background.id]?.skills ?? [];
    const featSkills = picks
      ? picks.feats.flatMap((pick) => {
          const feat = comp.feats[pick.feat_id];
          if (!feat) return [];
          return feat.choices
            .filter((c) => c.options.kind === 'skills' || c.options.kind === 'any_skill')
            .flatMap((c) => featChoiceSelection(picks!, pick.source, pick.feat_id, c.id));
        })
      : [];
    // Talentos já escolhidos (antecedente, espécie, níveis anteriores e este nível em
    // progresso), para não oferecer de novo um talento não-repetível.
    const chosenFeats = picks ? picks.feats.map((pick) => pick.feat_id) : [];
    return { skills: [...classSkills, ...bgSkills, ...featSkills] as Skill[], feats: chosenFeats };
  });

  /** Build que será salvo: a base com o nível aplicado mais as escolhas do usuário. */
  const work = $derived.by((): CharacterBuild | null => {
    if (!base || !picks) return null;
    const b = $state.snapshot(base);
    const hp: HpChoice = hpMode === 'fixed' ? { kind: 'fixed' } : { kind: 'roll_pending' };
    if (isNew) {
      b.classes.push({ class_id: newClassId, level: 1, subclass_id: null, hp: [] });
    } else if (b.classes[entryIndex]) {
      b.classes[entryIndex].level += 1;
    }
    const entry = isNew ? b.classes[b.classes.length - 1] : b.classes[entryIndex];
    if (entry && subclassNeeded && subclassId) entry.subclass_id = subclassId;
    syncHp(b);
    if (entry && entry.hp.length > 0) entry.hp[entry.hp.length - 1] = hp;
    b.choices = $state.snapshot(picks.choices);
    b.feats = $state.snapshot(picks.feats);
    b.spells = $state.snapshot(picks.spells);
    b.weapon_masteries = $state.snapshot(picks.weapon_masteries);
    return b;
  });

  const newFeatures = $derived(cls ? featuresAtLevel(cls, newLevel, effectiveSubclass) : []);
  /**
   * Escolhas deste nível: as das características novas e as de níveis anteriores cuja quantidade
   * cresceu (ex.: Invocações Místicas). Compara com `base`, não com `picks`, para o bloco não
   * sumir assim que o usuário completa a escolha.
   */
  const levelChoices = $derived.by((): ChoiceDef[] => {
    if (!cls || !base) return [];
    const c = cls;
    const known = base;
    const grown = c.features
      .filter((f) => f.level < newLevel)
      .flatMap((f) => f.choices)
      .filter((ch) => ch.count.startsWith('@scale.'))
      .filter((ch) => choiceSelection(known, ch.id).length < choiceCount(choiceAtLevel(ch, c, newLevel)));
    return [...grown, ...newFeatures.flatMap((f) => f.choices)].map((ch) => choiceAtLevel(ch, c, newLevel));
  });
  /** Total de maestrias após este nível: as atuais mais as que o nível acrescenta. */
  const masteryTotal = $derived.by(() => {
    if (!cls || !base) return 0;
    const now = masteryCount(cls, newLevel);
    const before = newLevel > 1 ? masteryCount(cls, newLevel - 1) : 0;
    return Math.max(now, base.weapon_masteries.length + now - before);
  });
  const availableClasses = $derived(
    comp && base
      ? catalogValues(comp.classes).filter((c) => !base!.classes.some((e) => e.class_id === c.id))
      : []
  );

  const blockingIssues = $derived((preview?.issues ?? []).filter((i: Issue) => i.severity === 'error'));
  const canSave = $derived(
    !!cls &&
      !!work &&
      !!preview &&
      blockingIssues.length === 0 &&
      !(subclassNeeded && !subclassId) &&
      total < 20 &&
      !saving
  );

  let previewSeq = 0;
  $effect(() => {
    const snap = work ? $state.snapshot(work) : null;
    if (!snap) return;
    const seq = ++previewSeq;
    const timer = setTimeout(async () => {
      try {
        const r = await previewCharacter(snap);
        if (seq === previewSeq) {
          preview = r;
          previewError = null;
        }
      } catch (e) {
        if (seq === previewSeq) previewError = e instanceof Error ? e.message : 'Falha na prévia.';
      }
    }, 300);
    return () => clearTimeout(timer);
  });

  function mutate(fn: (b: CharacterBuild) => void): void {
    if (picks) fn(picks);
  }

  /** Trocar de classe reinicia as escolhas, porque elas dependem das características da classe. */
  function resetPicks(): void {
    picks = base ? $state.snapshot(base) : null;
    subclassId = '';
    hpMode = 'fixed';
  }

  function setTarget(value: string): void {
    target = value;
    newClassId = '';
    resetPicks();
  }

  function setNewClass(value: string): void {
    newClassId = value;
    resetPicks();
  }

  // Limite de truques/magias conhecidas: mesma coluna de progressão usada na criação (wizard),
  // avaliada no novo nível da classe. `knownCount` já inclui as magias de níveis anteriores
  // (vindas de `base`, nunca removidas aqui) mais as marcadas nesta tela.
  const cantripCountLU = $derived(cls?.spellcasting ? columnNumber(cls, cls.spellcasting.cantrips_col, newLevel) : 0);
  const preparedCountLU = $derived(cls?.spellcasting ? columnNumber(cls, cls.spellcasting.prepared_col, newLevel) : 0);

  function isCantripLU(spellId: string): boolean {
    return comp?.spells[spellId]?.level === 0;
  }
  function knownCount(cantrip: boolean): number {
    if (!picks || !cls) return 0;
    return picks.spells.filter((p) => p.class_id === cls!.id && isCantripLU(p.spell_id) === cantrip).length;
  }
  /** Quantas já eram conhecidas antes deste nível (vindas de `base`, nunca tocadas aqui). */
  function baseCount(cantrip: boolean): number {
    if (!base || !cls) return 0;
    return base.spells.filter((p) => p.class_id === cls!.id && isCantripLU(p.spell_id) === cantrip).length;
  }
  /** Quantas magias novas este nível libera — é o que o `ChoiceInput` oferece, não o total
   * conhecido (as já conhecidas de níveis anteriores nem aparecem como opção). */
  function room(cantrip: boolean): number {
    const cap = cantrip ? cantripCountLU : preparedCountLU;
    return Math.max(0, cap - baseCount(cantrip));
  }
  /** Ids já conhecidos desta classe antes deste nível, para o `ChoiceInput` não oferecer de
   * novo uma magia que o personagem já tem (igual ao dedup de perícia/talento). */
  const spellCtx = $derived.by(() => ({
    spells: base && cls ? base.spells.filter((p) => p.class_id === cls!.id).map((p) => p.spell_id) : []
  }));
  const cantripChoiceLU = $derived<ChoiceDef>({
    id: 'level-up-cantrips',
    label: 'Truques',
    count: String(room(true)),
    options: { kind: 'spells', list_class: cls?.id ?? '', max_level: 0, cantrips: true }
  });
  const preparedChoiceLU = $derived<ChoiceDef>({
    id: 'level-up-spells',
    label: 'Magias',
    count: String(room(false)),
    options: { kind: 'spells', list_class: cls?.id ?? '', max_level: cls ? maxCircle(cls, newLevel) : 0, cantrips: false }
  });
  function selectedSpellsLU(cantrip: boolean): string[] {
    if (!picks || !cls) return [];
    const known = new Set(spellCtx.spells ?? []);
    return picks.spells
      .filter((p) => p.class_id === cls!.id && isCantripLU(p.spell_id) === cantrip && !known.has(p.spell_id))
      .map((p) => p.spell_id);
  }
  function setSpellsLU(cantrip: boolean, ids: string[]): void {
    mutate((b) => {
      if (!cls) return;
      const known = new Set(spellCtx.spells ?? []);
      b.spells = b.spells.filter(
        (p) => !(p.class_id === cls!.id && isCantripLU(p.spell_id) === cantrip && !known.has(p.spell_id))
      );
      b.spells.push(...ids.map((spell_id) => ({ spell_id, class_id: cls!.id, prepared: !cantrip })));
    });
  }

  async function save(): Promise<void> {
    if (!work || !canSave) return;
    saving = true;
    saveError = null;
    try {
      await saveBuild(id, version, $state.snapshot(work));
      await goto(`/characters/${id}`);
    } catch (e) {
      saveError = e instanceof Error ? e.message : 'Falha ao salvar o nível.';
    } finally {
      saving = false;
    }
  }
</script>

<svelte:head>
  <title>Subir de nível · RPG Board</title>
</svelte:head>

<header class="top">
  <h1>Subir de nível</h1>
  <a href={`/characters/${id}`}>← Voltar à ficha</a>
</header>

{#if loadError}
  <p class="error" role="alert">{loadError}</p>
{:else if !comp || !base || !picks || !work}
  <p>Carregando ficha…</p>
{:else}
  <section class="block">
    <h2>Classe</h2>
    <label>
      Subir o nível de
      <select value={target} onchange={(e) => setTarget(e.currentTarget.value)}>
        {#each base.classes as c, i (i)}
          <option value={String(i)}>{comp.classes[c.class_id]?.name ?? c.class_id} (nível {c.level})</option>
        {/each}
        {#if total < 20}
          <option value="new">Nova classe (multiclasse)</option>
        {/if}
      </select>
    </label>

    {#if isNew}
      <label>
        Classe
        <select value={newClassId} onchange={(e) => setNewClass(e.currentTarget.value)}>
          <option value="">Escolha uma classe</option>
          {#each availableClasses as c (c.id)}
            <option value={c.id}>{c.name}</option>
          {/each}
        </select>
      </label>
    {/if}

    <p class="meta">Nível total: {total} → {total + 1}. Nível da classe: {newLevel}.</p>
  </section>

  {#if cls}
    <section class="block">
      <h2>Pontos de vida</h2>
      <label><input type="radio" name="hp" value="fixed" bind:group={hpMode} /> Valor fixo ({cls.hp_fixed})</label>
      <label><input type="radio" name="hp" value="roll_pending" bind:group={hpMode} /> Rolar (o servidor sorteia ao salvar)</label>
    </section>

    {#if subclassNeeded}
      <section class="block">
        <h2>Subclasse</h2>
        <select bind:value={subclassId}>
          <option value="">Escolha a subclasse</option>
          {#each cls.subclasses as s (s.id)}
            <option value={s.id}>{s.name}</option>
          {/each}
        </select>
        {#if subclassId}
          {@const sub = cls.subclasses.find((s) => s.id === subclassId)}
          {#if sub}<p>{sub.summary}</p>{/if}
        {/if}
      </section>
    {/if}

    {#if newFeatures.length > 0}
      <section class="block">
        <h2>Novas características</h2>
        {#each newFeatures as f (f.id)}
          <h3>{f.name}</h3>
          <p class="meta">Nível {f.level}</p>
          <RuleText text={f.text} />
        {/each}
      </section>
    {/if}

    {#each levelChoices as c (c.id)}
      <section class="block">
        <ChoiceInput
          choice={c}
          comp={comp}
          ctx={skillCtx}
          selected={choiceSelection(picks, c.id)}
          onChange={(ids: string[]) => mutate((b) => setChoice(b, c, ids))}
        />

        {#each picks.feats.filter((p) => p.source === c.id) as feat (feat.feat_id)}
          {@const def = comp.feats[feat.feat_id]}
          {#if def}
            {#each def.choices as sub (sub.id)}
              <div class="sub">
                <h4>{def.name}: {sub.label}</h4>
                <ChoiceInput
                  choice={sub}
                  comp={comp}
                  ctx={skillCtx}
                  selected={featChoiceSelection(picks, c.id, feat.feat_id, sub.id)}
                  onChange={(ids: string[]) => mutate((b) => setFeatChoice(b, c.id, feat.feat_id, sub.id, ids))}
                />
              </div>
            {/each}
          {/if}
        {/each}
      </section>
    {/each}

    {#if masteryTotal > base.weapon_masteries.length}
      <section class="block">
        <h2>Maestria em arma</h2>
        <ChoiceInput
          choice={masteryChoice(comp, masteryTotal)}
          comp={comp}
          selected={picks.weapon_masteries}
          onChange={(ids: string[]) => mutate((b) => (b.weapon_masteries = ids))}
        />
      </section>
    {/if}

    {#if cls.spellcasting && (room(true) > 0 || room(false) > 0)}
      <section class="block">
        <h2>Magias</h2>
        <p class="meta">
          Truques: {knownCount(true)}/{cantripCountLU} · Magias: {knownCount(false)}/{preparedCountLU}. Truques não são preparados.
        </p>
        {#if room(true) > 0}
          <ChoiceInput
            choice={cantripChoiceLU}
            comp={comp}
            ctx={spellCtx}
            selected={selectedSpellsLU(true)}
            onChange={(ids: string[]) => setSpellsLU(true, ids)}
          />
        {/if}
        {#if room(false) > 0}
          <ChoiceInput
            choice={preparedChoiceLU}
            comp={comp}
            ctx={spellCtx}
            selected={selectedSpellsLU(false)}
            onChange={(ids: string[]) => setSpellsLU(false, ids)}
          />
        {/if}
      </section>
    {/if}
  {/if}

  <section class="block">
    <h2>Prévia</h2>
    {#if previewError}
      <p class="error" role="alert">{previewError}</p>
    {:else if preview}
      <p>CA {Number(preview.sheet.ac)} · PV máximo {Number(preview.sheet.hp_max)} · Iniciativa {formatSigned(Number(preview.sheet.initiative))}</p>
      {#if preview.issues.length > 0}
        <ul class="issues">
          {#each preview.issues as i, idx (idx)}
            <li class={i.severity}>{i.message}</li>
          {/each}
        </ul>
      {/if}
    {:else}
      <p class="meta">Calculando…</p>
    {/if}
  </section>

  {#if saveError}
    <p class="error" role="alert">{saveError}</p>
  {/if}

  <div class="actions">
    <button type="button" disabled={!canSave} onclick={save}>{saving ? 'Salvando…' : 'Confirmar nível'}</button>
    <a href={`/characters/${id}`}>Cancelar</a>
  </div>
{/if}

<style>
  .top {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1rem;
  }
  .block {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.75rem 1rem;
    margin-bottom: 0.75rem;
  }
  .block label {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    margin: 0.25rem 0;
  }
  .meta {
    color: var(--muted);
    font-size: 0.9rem;
  }
  .sub {
    margin-left: 0.75rem;
    padding-left: 0.75rem;
    border-left: 2px solid var(--border);
  }
  .issues .error {
    color: var(--hp);
  }
  .issues .warning {
    color: var(--warn);
  }
  .actions {
    display: flex;
    gap: 1rem;
    align-items: center;
  }
  .error {
    color: var(--hp);
  }
</style>
