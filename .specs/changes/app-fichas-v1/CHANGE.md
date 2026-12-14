# Change: app de fichas D&D 2024 v1

**Created:** 2025-12-14

## Request

> App de fichas D&D 2024 com foco em personagens: criação assistida, gestão do kit (inventário, peso, itens) e gestão dinâmica da ficha durante a sessão (PV, condições, efeitos, recursos), visível para Mestre e Jogador ao mesmo tempo. Servidor Rust (axum + SQLite + WebSocket), cliente SvelteKit também empacotado como app desktop (Tauri 2), hospedado numa máquina sempre ligada via VPN/LAN, login usuário/senha, funcionalidades estilo Foundry (rolagem com chat, efeitos ativos, rastreador de combate, compêndio, fichas de criaturas), conteúdo do livro inteiro versionado em JSON, template Python substituído.

## Classification

| Field | Value |
|---|---|
| Type | Feature |
| Scope | Large |
| Area | rules / content / server / web / desktop |
| Status | Done |
| Phase | M6 |
| NEXT ACTION | — |

## Impact

Ver `impact.md`.

## Plan

Ver `plan.md`. Resumo das milestones:

- **M0** — commit pendente, cutover do template Python para o workspace Rust/Svelte, correção de bugs nos docs, specs desta change.
- **M1** — `rpg_rules`: contrato de tipos (conteúdo, personagem, derivados, ações, validação), motor de expressões, sem IO.
- **M2** — conteúdo: `rpg_content`, `content-tool`, JSON de todo o PHB 2024 (classes, magias, talentos, itens, criaturas, condições etc.).
- **M3** — `rpg_server`: auth, REST, WebSocket, permissões Mestre×Jogador, combate, Dockerfile.
- **M4** — `apps/web`: ficha, wizard de criação, level-up, mesa/combate, compêndio.
- **M5** — `apps/desktop`: casca Tauri 2.
- **M6** — fechamento: CHANGELOG, DIGEST, verification.

## Result

M0–M6 completos e commitados na `main`. Verificação completa em `verification.md`; resumo:

- `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` — limpo.
- `cargo test --workspace` — 138 testes, 0 falhas (`rpg_rules` motor de regras com os 14 casos nomeados da Verification; `rpg_content` validação + contagens + amostras do compêndio real; `rpg_server` fluxo de auth/personagem/mesa/combate/WS).
- `apps/web`: `npm run check` (0 erros), `npm test` (15/15), `npm run build` (gera `build/index.html`).
- E2E manual no navegador: registro → wizard (6 passos, prévia ao vivo) → criação → ficha renderizada com CA/PV/ataques/recursos corretos, contra o servidor real e o compêndio real.
- `docker build -t rpg-board .` conclui; o container serve a UI e a API corretamente.
- `apps/desktop` (Tauri 2): libs de sistema instaladas com `sudo` (autorizado e com senha fornecidos pelo usuário); `npm --prefix apps/desktop run tauri build` gera `.deb`/`.rpm`/AppImage/pacman; binário testado no display real, abre janela nativa e mostra a tela `/connect` corretamente.

Desvios do plano original, todos por conteúdo real divergindo da estimativa inicial (não por decisão arbitrária):
- 391 magias (não 390) — o livro tem Animar Mortos, ausente do catálogo resumido de `docs/regras/magias/catalogo.md`.
- 13 armaduras + escudo (não 15) — `docs/regras/equipamento.md` lista 12 armaduras + 1 escudo.
- `crates/content-tool` não foi implementado como binário Rust; a extração de `spells.json`/`feats.json`/`glossary.json` foi feita com scripts Python de uso único (não versionados), com o mesmo resultado final no contrato JSON. Conteúdo gerado validado por `Compendium::validate()` sem erros.
