<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import type { CharacterAction, CharacterSheet, CharacterSummary, RollVisibility } from '$lib/api/generated';
  import type { CharacterView, ChatMessage, Combatant, CombatAction, Member } from '$lib/api/wire';
  import { api } from '$lib/api/client';
  import { act } from '$lib/actions';
  import { catalogValues } from '$lib/catalog';
  import { formatSigned } from '$lib/format';
  import ChatLog from '$lib/components/ChatLog.svelte';
  import BringCharacter from '$lib/components/BringCharacter.svelte';
  import RoomPanel from '$lib/components/RoomPanel.svelte';
  import { isLocalMode, isTauri } from '$lib/api/server';
  import ConditionBadge from '$lib/components/ConditionBadge.svelte';
  import HistoryLog from '$lib/components/HistoryLog.svelte';
  import HpBar from '$lib/components/HpBar.svelte';
  import { characters } from '$lib/stores/characters.svelte';
  import { campaigns } from '$lib/stores/campaign.svelte';
  import { compendium } from '$lib/stores/compendium.svelte';

  const id = $derived(page.params.id ?? '');
  const campaignState = $derived(campaigns.get(id));
  const detail = $derived(campaignState.detail);
  const isGm = $derived(detail?.role === 'gm');
  const comp = $derived(compendium.data);

  let error = $state<string | null>(null);
  let newCreature = $state('');
  let newCreatureCount = $state(1);
  let quickName = $state('');
  let quickAc = $state(10);
  let quickHp = $state(10);
  let quickInit = $state(0);
  let addCharId = $state('');
  let inviteBusy = $state(false);

  onMount(async () => {
    try {
      await compendium.load();
      await refresh();
    } catch (e) {
      error = e instanceof Error ? e.message : 'Falha ao carregar a mesa.';
    }
  });

  async function refresh(): Promise<void> {
    await campaigns.loadDetail(id);
    await campaigns.loadCombat(id);
    hasOlder = await campaigns.loadChat(id);
  }

  function viewId(v: CharacterView): string {
    return 'full' in v ? v.full.id : v.summary.id;
  }

  /** Lê do store de personagens para refletir o WS. */
  function liveSummary(cid: string): CharacterSummary | null {
    const e = characters.get(cid);
    if (e?.summary) return e.summary;
    return null;
  }

  function liveFull(cid: string): CharacterSheet | null {
    return characters.get(cid)?.full ?? null;
  }

  function characterName(cid: string): string | null {
    return liveFull(cid)?.build.name ?? liveSummary(cid)?.name ?? null;
  }

  /** O servidor guarda conversa e registros de jogo na mesma lista; a tela mostra em painéis separados. */
  const isHistory = (m: ChatMessage): boolean => m.payload.type === 'log' || m.payload.type === 'concentration';
  const chatMessages = $derived(campaignState.chat.filter((m) => !isHistory(m)));
  const historyMessages = $derived(campaignState.chat.filter(isHistory));

  let hasOlder = $state(false);

  function loadOlder(): Promise<void> {
    return run(async () => {
      hasOlder = await campaigns.loadOlderChat(id);
    });
  }

  const partyIds = $derived((detail?.characters ?? []).map(viewId));
  const myCharacters = $derived(
    (detail?.characters ?? []).filter((v): v is CharacterView & { full: CharacterSheet } => 'full' in v)
  );

  const combat = $derived(campaignState.combat);
  const combatOrder = $derived(
    combat ? [...combat.combatants].sort((a, b) => (b.initiative ?? -999) - (a.initiative ?? -999)) : []
  );
  const currentUid = $derived(combat && combat.combatants.length ? (combatOrder[combat.turn_index]?.uid ?? null) : null);

  async function run(fn: () => Promise<void>): Promise<void> {
    error = null;
    try {
      await fn();
    } catch (e) {
      error = e instanceof Error ? e.message : 'Falha na operação.';
    }
  }

  function sendCombat(action: CombatAction): Promise<void> {
    return run(() => campaigns.sendCombat(id, action));
  }

  function charAct(cid: string, a: CharacterAction): void {
    void run(() => act(cid, a, isGm ? undefined : ownSource()));
  }

  /** Personagem do jogador usado como origem de curas e efeitos em aliados. */
  function ownSource(): string | undefined {
    return myCharacters[0]?.full.id;
  }

  async function regenInvite(): Promise<void> {
    inviteBusy = true;
    await run(async () => {
      await api<unknown>(`/campaigns/${id}/invite-code`, { method: 'POST' });
      await campaigns.loadDetail(id);
    });
    inviteBusy = false;
  }

  async function removeMember(m: Member): Promise<void> {
    if (!confirm(`Remover ${m.username} da mesa? Os personagens dele serão desvinculados.`)) return;
    await run(async () => {
      await api<void>(`/campaigns/${id}/members/${m.user_id}`, { method: 'DELETE' });
      await campaigns.loadDetail(id);
    });
  }

  async function sendChat(text: string, visibility: RollVisibility): Promise<void> {
    await run(() => api<void>(`/campaigns/${id}/chat`, { method: 'POST', body: { text, visibility } }));
  }

  /** Jogador rola a salvaguarda de Concentração fora do app; aqui só se registra se ela falhou. */
  function endConcentration(cid: string): void {
    charAct(cid, { type: 'end_concentration' });
  }

  function addCreatures(): void {
    if (!newCreature) return;
    void sendCombat({ type: 'add_creature', creature_id: newCreature, count: Math.max(1, newCreatureCount) });
  }

  function addQuick(): void {
    if (!quickName.trim()) return;
    void sendCombat({
      type: 'add_quick_npc',
      name: quickName.trim(),
      ac: quickAc,
      hp: quickHp,
      init_bonus: quickInit
    });
    quickName = '';
  }

  function addCharacter(): void {
    if (!addCharId) return;
    void sendCombat({ type: 'add_character', character_id: addCharId });
    addCharId = '';
  }

  /** GM edita iniciativa de todos; jogador só a do próprio personagem. */
  function canSetInit(c: Combatant): boolean {
    if (isGm) return true;
    return c.kind === 'character' && myCharacters.some((v) => v.full.id === c.id);
  }

  function setInit(c: Combatant, value: number): void {
    if (!Number.isFinite(value)) return;
    void sendCombat({ type: 'set_initiative', uid: c.uid, value });
  }

  /** Única rolagem que o app ainda faz: a iniciativa, para destravar a ordem do combate. */
  function rollInit(c: Combatant): void {
    void sendCombat({ type: 'roll_initiative', uids: [c.uid], all_npcs: false });
  }

  function npcAmount(c: Combatant, input: HTMLInputElement, op: 'npc_damage' | 'npc_heal'): void {
    const amount = Number(input.value);
    if (!Number.isFinite(amount) || amount <= 0) return;
    void sendCombat({ type: op, uid: c.uid, amount });
    input.value = '';
  }

  function statusOf(c: Combatant): string {
    return c.status ?? '';
  }

  const creatureOptions = $derived(comp ? catalogValues(comp.creatures).sort((a, b) => a.name.localeCompare(b.name, 'pt-BR')) : []);
  const addableCharacters = $derived(
    partyIds.filter((cid) => !combat?.combatants.some((c) => c.kind === 'character' && c.id === cid))
  );
</script>

<svelte:head>
  <title>Mesa · RPG Board</title>
</svelte:head>

{#if error}
  <p class="error" role="alert">{error}</p>
{/if}

{#if campaigns.deleted.has(id)}
  <p>Esta mesa foi excluída pelo Mestre. Sua ficha continua salva. <a href="/">Voltar ao início</a></p>
{:else if !detail}
  <p>Carregando mesa…</p>
{:else}
  <header class="top">
    <div>
      <h1>{detail.name}</h1>
      <p class="meta">{isGm ? 'Mestre' : 'Jogador'} · {detail.members.length} membro(s)</p>
    </div>
    {#if isGm && isLocalMode()}<RoomPanel />{/if}
    {#if isGm && detail.invite_code}
      <div class="invite">
        <span>Código de convite: <strong>{detail.invite_code}</strong></span>
        <button type="button" disabled={inviteBusy} onclick={regenInvite}>Gerar outro código</button>
      </div>
    {/if}
  </header>

  <div class="layout">
    <main class="col">
      {#if isGm}
        <section class="panel">
          <h2>Party</h2>
          <div class="grid">
            {#each partyIds as cid (cid)}
              {@const full = liveFull(cid)}
              {@const sum = liveSummary(cid)}
              {#if full}
                <article class="card">
                  <header>
                    <a href={`/characters/${cid}`}><strong>{full.build.name}</strong></a>
                    <span class="meta">{full.build.classes.length} classe(s) · nível {full.build.classes.reduce((n, c) => n + c.level, 0)}</span>
                  </header>
                  <HpBar
                    current={Number(full.state.hp_current)}
                    max={Number(full.hp_max)}
                    temp={Number(full.state.hp_temp)}
                    dead={full.state.dead}
                    stable={full.state.stable}
                    deathSaves={full.state.death_saves}
                    onAction={(a) => charAct(cid, a)}
                  />
                  <p class="stats">CA {Number(full.ac)} · Percepção Passiva {Number(full.passive_perception)}</p>
                  <div class="badges">
                    {#each full.state.conditions as c (c.condition_id)}
                      <ConditionBadge
                        id={c.condition_id}
                        rounds={c.rounds ?? null}
                        onRemove={() => charAct(cid, { type: 'remove_condition', condition_id: c.condition_id })}
                      />
                    {/each}
                  </div>
                  {#if comp}
                    <select
                      class="set-status"
                      aria-label={`Definir status de ${full.build.name}`}
                      onchange={(ev) => {
                        const v = (ev.currentTarget as HTMLSelectElement).value;
                        if (v) charAct(cid, { type: 'apply_condition', condition_id: v, rounds: null });
                        ev.currentTarget.value = '';
                      }}
                    >
                      <option value="">+ Definir status…</option>
                      {#each Object.values(comp.conditions) as cd (cd?.id)}
                        {#if cd && !full.state.conditions.some((c) => c.condition_id === cd.id)}
                          <option value={cd.id}>{cd.name}</option>
                        {/if}
                      {/each}
                    </select>
                  {/if}
                  {#if full.state.concentration}
                    <p class="conc">
                      Concentração: {full.state.concentration.spell_id}
                      <button type="button" onclick={() => endConcentration(cid)}>Perdeu concentração</button>
                    </p>
                  {/if}
                </article>
              {:else if sum}
                <article class="card">
                  <header>
                    <strong>{sum.name}</strong>
                    <span class="meta">{sum.species}</span>
                  </header>
                  <p class="stats">PV {Number(sum.hp_current)}/{Number(sum.hp_max)} · CA {Number(sum.ac)}</p>
                </article>
              {/if}
            {/each}
          </div>
        </section>

        <section class="panel">
          <h2>Membros</h2>
          <ul class="members">
            {#each detail.members as m (m.user_id)}
              <li>
                <span>{m.username} <span class="meta">({m.role === 'gm' ? 'Mestre' : 'Jogador'})</span></span>
                {#if m.role !== 'gm'}
                  <button type="button" onclick={() => removeMember(m)}>Remover</button>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {:else}
        <section class="panel">
          <h2>Minhas fichas</h2>
          {#if myCharacters.length === 0}
            <p class="meta">Você ainda não vinculou um personagem a esta mesa. Abra a ficha e escolha a campanha.</p>
          {/if}
          {#each myCharacters as v (v.full.id)}
            {@const full = liveFull(v.full.id) ?? v.full}
            <article class="card">
              <header>
                <a href={`/characters/${full.id}`}><strong>{full.build.name}</strong></a>
              </header>
              <HpBar
                current={Number(full.state.hp_current)}
                max={Number(full.hp_max)}
                temp={Number(full.state.hp_temp)}
                dead={full.state.dead}
                stable={full.state.stable}
                deathSaves={full.state.death_saves}
                onAction={(a) => charAct(full.id, a)}
              />
            </article>
          {/each}
          {#if isTauri() && !isLocalMode()}
            <BringCharacter campaignId={id} onBrought={() => campaigns.loadDetail(id)} />
          {/if}
        </section>

        <section class="panel">
          <h2>Party</h2>
          <ul class="party">
            {#each partyIds as cid (cid)}
              {@const sum = liveSummary(cid)}
              {@const full = liveFull(cid)}
              {#if !full && sum}
                <li>
                  <strong>{sum.name}</strong>
                  <span class="meta">PV {Number(sum.hp_current)}/{Number(sum.hp_max)} · CA {Number(sum.ac)}</span>
                  <span class="badges">
                    {#each sum.conditions as c (c)}
                      <ConditionBadge id={c} />
                    {/each}
                  </span>
                </li>
              {/if}
            {/each}
          </ul>
        </section>
      {/if}

      <section class="panel">
        <h2>Combate{combat?.active ? ` · Rodada ${combat.round}` : ''}</h2>
        {#if !combat || !combat.active}
          {#if isGm}
            <button type="button" onclick={() => sendCombat({ type: 'start' })}>Iniciar combate</button>
          {:else}
            <p class="meta">Nenhum combate em andamento.</p>
          {/if}
        {:else}
          {#if isGm}
            <div class="row">
              <button type="button" onclick={() => sendCombat({ type: 'prev' })}>Anterior</button>
              <button type="button" onclick={() => sendCombat({ type: 'next' })}>Próximo</button>
              <button type="button" onclick={() => sendCombat({ type: 'roll_initiative', uids: null, all_npcs: true })}>Rolar iniciativa dos NPCs</button>
              <button type="button" onclick={() => sendCombat({ type: 'end' })}>Encerrar</button>
            </div>
          {/if}

          <ol class="order">
            {#each combatOrder as c (c.uid)}
              <li class:current={c.uid === currentUid}>
                <div class="head">
                  <strong>{c.name}</strong>
                  <span class="meta">
                    {c.initiative === null ? 'sem iniciativa' : `iniciativa ${c.initiative}`}
                    {#if c.kind !== 'character' && statusOf(c)} · {statusOf(c)}{/if}
                  </span>
                  {#if canSetInit(c)}
                    <input
                      type="number"
                      class="init"
                      aria-label="Iniciativa"
                      value={c.initiative ?? ''}
                      onchange={(e) => setInit(c, Number(e.currentTarget.value))}
                    />
                    <button type="button" onclick={() => rollInit(c)}>Rolar iniciativa</button>
                  {/if}
                </div>
                {#if c.hp !== null && c.hp_max !== null && c.kind !== 'character' && isGm}
                  <div class="row">
                    <span class="meta">PV {c.hp}/{c.hp_max}{c.ac !== null ? ` · CA ${c.ac}` : ''}</span>
                    <input type="number" min="1" placeholder="Dano" aria-label="Dano" onkeydown={(e) => { if (e.key === 'Enter') npcAmount(c, e.currentTarget, 'npc_damage'); }} />
                    <input type="number" min="1" placeholder="Cura" aria-label="Cura" onkeydown={(e) => { if (e.key === 'Enter') npcAmount(c, e.currentTarget, 'npc_heal'); }} />
                    <button type="button" onclick={() => sendCombat({ type: 'remove', uid: c.uid })}>Remover</button>
                  </div>
                {/if}
                {#if c.conditions.length > 0}
                  <div class="badges">
                    {#each c.conditions as cond (cond)}
                      <ConditionBadge id={cond} onRemove={isGm && c.kind !== 'character' ? () => sendCombat({ type: 'npc_condition', uid: c.uid, condition_id: cond, add: false }) : undefined} />
                    {/each}
                  </div>
                {/if}
              </li>
            {/each}
          </ol>

          {#if isGm}
            <div class="add">
              <h3>Adicionar ao combate</h3>
              <div class="row">
                <select bind:value={addCharId} aria-label="Personagem">
                  <option value="">Personagem da mesa</option>
                  {#each addableCharacters as cid (cid)}
                    <option value={cid}>{liveFull(cid)?.build.name ?? liveSummary(cid)?.name ?? cid}</option>
                  {/each}
                </select>
                <button type="button" disabled={!addCharId} onclick={addCharacter}>Adicionar personagem</button>
              </div>
              <div class="row">
                <select bind:value={newCreature} aria-label="Criatura">
                  <option value="">Criatura do compêndio</option>
                  {#each creatureOptions as cr (cr.id)}
                    <option value={cr.id}>{cr.name}</option>
                  {/each}
                </select>
                <input type="number" min="1" max="20" bind:value={newCreatureCount} aria-label="Quantidade" />
                <button type="button" disabled={!newCreature} onclick={addCreatures}>Adicionar criaturas</button>
              </div>
              <div class="row">
                <input placeholder="Nome do NPC" bind:value={quickName} aria-label="Nome do NPC rápido" />
                <input type="number" bind:value={quickAc} aria-label="CA do NPC rápido" title="CA" />
                <input type="number" bind:value={quickHp} aria-label="PV do NPC rápido" title="PV" />
                <input type="number" bind:value={quickInit} aria-label="Bônus de iniciativa" title="Bônus de iniciativa" />
                <button type="button" disabled={!quickName.trim()} onclick={addQuick}>Adicionar NPC rápido</button>
              </div>
            </div>
          {/if}
        {/if}
      </section>
    </main>

    <aside class="col">
      {#if combat?.active}
        <section class="panel order-compact">
          <h2>Ordem da rodada</h2>
          <ol class="order-compact-list">
            {#each combatOrder as c (c.uid)}
              <li class:current={c.uid === currentUid}>
                <span class="init">{c.initiative ?? '—'}</span>
                <span class="name">{c.name}</span>
                {#if c.kind !== 'character' && statusOf(c)}<span class="meta">{statusOf(c)}</span>{/if}
              </li>
            {/each}
          </ol>
        </section>
      {/if}

      <section class="panel chat">
        <h2>Chat</h2>
        <ChatLog
          messages={chatMessages}
          isGm={!!isGm}
          onSend={sendChat}
        />
      </section>

      <section class="panel history">
        <h2>Histórico</h2>
        <HistoryLog messages={historyMessages} nameOf={characterName} onConcentrationFail={endConcentration} />
      </section>

      {#if hasOlder}
        <button type="button" onclick={loadOlder}>Carregar mensagens e histórico anteriores</button>
      {/if}
    </aside>
  </div>
{/if}

<style>
  .top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 1rem;
    margin-bottom: 1rem;
    flex-wrap: wrap;
  }
  .invite {
    display: flex;
    gap: 0.75rem;
    align-items: center;
  }
  .layout {
    display: grid;
    gap: 1rem;
    grid-template-columns: 1fr;
  }
  @media (min-width: 1100px) {
    .layout {
      grid-template-columns: minmax(0, 1fr) 22rem;
    }
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }
  .panel {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.75rem 1rem;
  }
  .grid {
    display: grid;
    gap: 0.75rem;
    grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
  }
  .card {
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.6rem 0.75rem;
  }
  .card header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.5rem;
    margin-bottom: 0.4rem;
  }
  .stats {
    margin: 0.3rem 0;
    font-size: 0.9rem;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .conc {
    font-size: 0.9rem;
    color: var(--magic);
  }
  .set-status {
    margin-top: 0.3rem;
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.2rem;
    font-size: 0.85rem;
  }
  .order-compact-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .order-compact-list li {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.2rem 0.4rem;
    border-radius: var(--radius-sm);
    font-size: 0.9rem;
  }
  .order-compact-list li.current {
    background: var(--panel-2);
    border: 1px solid var(--gold);
  }
  .order-compact-list .init {
    min-width: 1.6rem;
    text-align: right;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .order-compact-list .name {
    flex: 1;
  }
  .meta {
    color: var(--muted);
    font-size: 0.9rem;
  }
  .members,
  .party {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .members li,
  .party li {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    justify-content: space-between;
    padding: 0.25rem 0;
    flex-wrap: wrap;
  }
  .row {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
    margin: 0.4rem 0;
  }
  .row input {
    width: 6rem;
  }
  .order {
    list-style: none;
    padding: 0;
    margin: 0.5rem 0;
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .order li {
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.4rem 0.6rem;
  }
  .order li.current {
    border-color: var(--gold);
    box-shadow: 0 0 0 1px var(--gold) inset;
  }
  .head {
    display: flex;
    gap: 0.6rem;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .init {
    width: 5rem;
  }
  .add {
    margin-top: 0.75rem;
    border-top: 1px solid var(--border);
    padding-top: 0.5rem;
  }
  .add h3 {
    margin: 0.25rem 0;
    font-size: 1rem;
  }
  .error {
    color: var(--hp);
  }
</style>
