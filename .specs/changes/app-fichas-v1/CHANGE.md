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
| Status | In progress |
| Phase | M0 |
| NEXT ACTION | M1 |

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

(a preencher ao final — M6)
