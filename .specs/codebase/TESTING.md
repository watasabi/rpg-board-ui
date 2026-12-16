# Testes — rpg-board-ui

Mapa de onde ficam os testes, o que cada um cobre, fixtures usadas e os comandos de paridade com CI. Mantenha atualizado ao adicionar/mover testes.

## Layout

```
crates/rules/
  src/{derive,actions,validate,...}.rs   testes unitários inline (#[cfg(test)]), incl. export dos tipos TS (ts-rs)
  tests/
    common/mod.rs                        helpers: load_compendium() (fixture mini), build(), state(), equip()
    fixtures/mini/                       compêndio sintético mínimo (bárbaro, guerreiro, monge, mago, clérigo,
                                          paladino, feiticeiro, bruxo + armas/armaduras/condições usadas nos testes)
    derive.rs                            13 testes: CA, PV, espaços de magia (mono/multiclasse), exaustão,
                                          vantagem/desvantagem, capacidade de carga, @scale
    actions.rs                           4 testes: Fúria x dano, CD de concentração, salvaguarda contra morte
                                          (20 natural), descanso curto/longo
    validate.rs                          2 testes: compra por pontos, pré-requisito de multiclasse

crates/content/
  tests/content.rs                       9 testes contra o COMPÊNDIO REAL (content/, via rpg_content::from_dir):
                                          validate() sem erros, contagens (classes/espécies/antecedentes/talentos/
                                          condições/armas/armaduras/magias por círculo), amostras (Bola de Fogo,
                                          Acudir os Moribundos, progressão do Bárbaro), regressões: magias sempre
                                          preparadas do Domínio da Vida, Ataque Desarmado do Monge (Artes Marciais)

crates/server/
  tests/api.rs                           5 testes de integração via tower::ServiceExt::oneshot (Router + sqlite
                                          in-memory) + tokio-tungstenite para WS: auth, criação de personagem,
                                          permissões de mesa (dono/GM/jogador), WS por personagem, combate (NPCs
                                          ocultam PV do jogador, Next expira condição)

apps/web/src/lib/
  richtext.test.ts                       parser de RuleText: parágrafos, negrito, listas, tabela, links {{kind:id}}
  format.test.ts                         formatDm, formatGrams, formatPc
```

## Duas fontes de conteúdo nos testes Rust — não confundir

- **Fixture `mini`** (`crates/rules/tests/fixtures/mini/`, carregada por `common::load_compendium()`): usada em `crates/rules/tests/*`. Dados sintéticos mínimos para isolar o motor de regras do conteúdo real; **não tem** todas as classes/magias/talentos.
- **Compêndio real** (`content/`, carregado por `rpg_content::from_dir()` em `crates/content/tests/content.rs::load()`): o conteúdo que o servidor realmente serve. Testes que dependem de magias/características específicas do PHB (ex.: Magias do Domínio da Vida, Artes Marciais do Monge) **devem** usar o compêndio real, não a fixture — a fixture não tem subclasses nem a progressão completa.

Regra prática: bug em uma classe/magia/grant específico → teste de regressão em `crates/content/tests/content.rs` (compêndio real). Bug no motor de regras em si (fórmulas, agregação, d20) → teste em `crates/rules/tests/*` (fixture, mais rápido e isolado).

## Armadilhas já encontradas (não repetir)

- **`Grant` com `_ => {}` no loop de agregação** (`crates/rules/src/derive.rs`): o `match` principal sobre grants tinha um catch-all que descartava silenciosamente `Grant::Spell`, `Grant::UnarmoredStrikeDie`, `Grant::Sense` etc. — sem erro, sem warning, só o campo nunca aparecia na ficha. Ao adicionar um novo `Grant::*` variant, confira se ele é de fato consumido em algum lugar de `derive()` (ou documente por que não é) e cubra com um teste em `crates/content/tests/content.rs` contra o compêndio real, já que a fixture `mini` não tem o grant em questão.
- **Mutação de `$state` fora de posição inicializadora** (Svelte 5, `apps/web/src/lib/stores/*.svelte.ts`): `$state(...)` só pode ser o inicializador direto de `let`/`const`, campo de classe, ou primeira atribuição a campo de classe no construtor — nunca uma reatribuição posterior (`s = $state(...)` depois de `let s = algo()`) nem o retorno direto de uma função chamada de fora. Use uma função auxiliar cujo próprio corpo seja `let s = $state(...); return s;`.
- **Leitura que cria entrada como efeito colateral, usada dentro de `$derived`**: um método tipo `get(id)` que faz `map.set(id, novoValor)` quando a chave não existe (lazy-init) dispara `state_unsafe_mutation` se chamado de dentro de um `$derived`. `get()` deve ser leitura pura; só os métodos que efetivamente carregam dados (chamados de `onMount`/handlers, nunca de `$derived`) podem criar a entrada.
- **Objeto comum guardado num `SvelteMap`**: `SvelteMap.set(chave, valor)` é observado, mas mutar uma propriedade do `valor` depois (`mapa.get(id).campo = x`) não é — o valor armazenado também precisa ser `$state(...)` para que escritas de propriedade propaguem. Sintoma: a chamada de API funciona (200), mas a UI nunca sai do estado de "carregando".
- **Testar `$effect` com `$effect.root` + `flushSync` (vitest)**: `flushSync()` e os `expect(...)` que dependem do efeito ter rodado **precisam estar dentro do callback de `$effect.root(() => { ... })`**, não depois dele. Chamar `flushSync()`/`expect(...)` só depois que `$effect.root(...)` já retornou (fora do callback) faz o efeito nunca rodar nos testes — sem erro, só a asserção falha com o valor inicial. Siga exatamente o padrão da [documentação oficial](https://svelte.dev/docs/svelte/testing#Using-runes-inside-your-test-files): tudo (criação de estado, `$effect`, `flushSync`, `expect`) dentro do callback; só `cleanup()` fica fora.
- Testar um módulo `*.svelte.ts` que usa `$state`/`$effect` exige: (1) o arquivo de teste se chamar `*.svelte.test.ts` (o plugin do Svelte só compila runes em arquivos com `.svelte.` no nome) e (2) `resolve.conditions: ['browser']` em `vite.config.ts` quando `process.env.VITEST` (ver `vite.config.ts`) — sem isso o Vitest resolve a build server-side do Svelte, onde efeitos não rodam, e os testes "passam" silenciosamente sem checar nada de verdade.

## CI parity (antes de abrir PR / finalizar uma mudança)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

cd apps/web
npm ci
npm run check   # svelte-kit sync && svelte-check
npm test        # vitest run
npm run build   # adapter-static; falha se houver erro de build

# opcional, mudança em apps/desktop/src-tauri:
npm --prefix apps/desktop run tauri build   # requer libs webkit2gtk/libsoup no Linux

# opcional, mudança em Dockerfile/empacotamento:
docker build -t rpg-board .
```

Mudança que só altera UI (Svelte) mas toca `CharacterSheet`/`RollRequest`/outro tipo gerado por `ts-rs`: rodar `cargo test -p rpg_rules` (ou `--workspace`) primeiro para regenerar `apps/web/src/lib/api/generated/`, só então rodar `npm run check` — senão o `svelte-check` vê o tipo antigo.

## O que falta (não existe ainda)

- Testes de UI (Playwright/Vitest component tests) para `apps/web/src/routes/**` e `apps/web/src/lib/components/**`: hoje a cobertura de rotas/componentes Svelte é só verificação manual via navegador (ver `.specs/changes/app-fichas-v1/verification.md`). `richtext.test.ts`/`format.test.ts` cobrem só helpers puros em `lib/`.
- Testes automatizados para o fluxo de WebSocket de `apps/web/src/lib/api/ws.ts` (reconexão, backoff, `resync`) — hoje só verificado manualmente.
