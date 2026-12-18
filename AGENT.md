# Agent Guidelines for rpg-board-ui

This document provides guidelines for AI agents working on this codebase. **Always keep these rules updated** as the project evolves.

## Project Overview

rpg-board-ui — app de fichas de D&D 2024 (pt-BR) para Mestre e Jogadores: criação assistida de personagem, gestão de kit/inventário e gestão dinâmica da ficha durante a sessão (PV, condições, efeitos, recursos, combate), visível em tempo real para quem participa da mesa.

## Domain Rules

Regras do jogo seguem o Livro do Jogador D&D 5e 2024 (pt-BR). Consulte `docs/README.md` antes de implementar qualquer regra; use a terminologia de `docs/regras/glossario.md`. Página do livro = página do PDF − 6.

## Tech Stack

| Component | Technology |
|-----------|------------|
| Servidor | Rust (edition 2024), axum 0.8, sqlx 0.8 (sqlite), WebSocket |
| Auth | argon2id + tokens por hash em SQLite |
| Conteúdo | JSON versionado em `content/`, embutido via `include_dir` |
| Tipos API | `ts-rs` 10 — gerados do Rust para `apps/web/src/lib/api/generated/` |
| Cliente web | SvelteKit 2 + Svelte 5 + TypeScript, `adapter-static` (SPA) |
| Cliente desktop | Tauri 2 (`apps/desktop`), mesma UI web + `rpg_server` embutido |
| Banco | SQLite (usuários, campanhas, personagens, chat, combate) |

## Project Structure

```
Cargo.toml                    workspace (members = crates/*; exclude = apps/desktop/src-tauri)
.cargo/config.toml            env TS_RS_EXPORT_DIR
crates/rules/                 rpg_rules  — domínio puro (tipos, ficha, motor de derivados, efeitos, dados, ações), sem IO
crates/content/               rpg_content — carrega content/ embutido, valida referências, expõe Compendium
crates/content-tool/          content_tool (bin content-tool) — normalização de texto + extratores
crates/server/                rpg_server (bin rpg-board-server) — axum, sqlx, auth, REST, WS, estáticos
content/                      JSON versionado (fonte de verdade das regras no app)
apps/web/                     SvelteKit 2 + Svelte 5 + TS, adapter-static (SPA)
apps/desktop/src-tauri/       Tauri 2: carrega apps/web/build e embute o rpg_server (local por padrão; sala na rede sob demanda)
.specs/changes/               mudanças rastreadas (skill proj-specs-changes)
```

O servidor é a única autoridade: calcula todos os derivados e faz todas as rolagens; o cliente só renderiza e envia comandos. As regras não são duplicadas em TS — os tipos vêm de `ts-rs`.

## Code Conventions

- Rust: edition 2024, `rustfmt` padrão, `cargo clippy --workspace --all-targets -- -D warnings`. `thiserror` em libs, `anyhow` só em bins. Doc comments `///` em todo item `pub`.
- TypeScript: strict, Svelte 5 runes, nunca `any`.
- IDs de conteúdo são slugs ASCII (minúsculas, sem acento, `/` e espaço viram `-`).
- `Compendium` (`crates/content`) é o registro único de conteúdo — não reimplementar "registry pattern" em outro lugar.
- Unidades internas: distância em decímetros, peso em gramas, dinheiro em PC.

## Commands

```bash
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/web && npm ci && npm run check && npm test && npm run build
npm --prefix apps/desktop run tauri build   # desktop (requer libs webkit2gtk/libsoup no Linux)
docker build -t rpg-board .
```

## Commit Message Convention

All commits **must** follow Conventional Commits. Validation regex:

```
^(Notes added by 'git notes add')|(Revert "Merge branch '\S+' into '\S+'")|( chore|docs|feat|fix|perf|refactor|imp|style|infra|test|breaking)(\(.*\))?!?: .*($|\n\n.*)
```

Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `infra`, `imp`, `breaking`

Format: `<type>(<optional scope>): <description>`

Examples:
- `feat(rules): motor de regras e tipos da ficha`
- `fix(server): corrige expiração de token`
- `docs: fecha change app-fichas-v1`

## Important Rules

1. **Nunca duplique regras de D&D no cliente.** Todo cálculo derivado e toda rolagem vêm do servidor; o tipo TS vem de `ts-rs`.
2. **`crates/rules` não faz IO.** Entrada/saída fica em `crates/server`/`crates/content-tool`.
3. **IDs de conteúdo são slugs**, nunca UUID nem texto livre com acento/espaço.
4. **Sempre siga a convenção de commit** descrita acima.
