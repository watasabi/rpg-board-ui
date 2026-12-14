# Contexto do Projeto

## Objetivo do produto

`rpg-board-ui` é uma interface para mesas de **D&D 5e (regras 2024, tradução pt-BR)**, com três pilares:

1. **Criação assistida de personagem** — wizard que guia os 5 passos do Cap.2 (classe, origem, atributos, descrição, detalhes), com validações derivadas das regras (pré-requisitos de multiclasse, limite de 27 pontos na compra por pontos, atributo máximo 20, escolhas obrigatórias de perícia/talento/idioma).
2. **Gestão do kit do personagem** — inventário (itens, peso, custo, equipado, sintonização, cargas), moedas, armas com propriedades/maestria.
3. **Gestão dinâmica durante a sessão** — estado que muda a cada rodada: PV, condições, Concentração, espaços de magia gastos, Dados de Vida, Salvaguardas contra Morte, recursos de classe/espécie/talento, iniciativa.

Dois perfis usam a mesma ficha com visibilidade diferente: **Jogador** (seu próprio personagem) e **Mestre** (todos os personagens + criaturas). Ver `docs/modelo-de-dominio-ui.md` para a proposta de matriz de visibilidade.

Fora de escopo: lore, missões, histórias, texto de sabor de itens/classes/espécies — os docs de regras resumem só o mecânico.

## Fonte das regras

Livro do Jogador D&D 5e 2024, tradução pt-BR "Heróis Anônimos" (6ª ed., 13/08/2025, 397 págs), arquivo `data/external/dampd-5e---livro-do-jogador-2024.pdf` (não versionado — ignorado por `data/external/*` no `.gitignore`).

- Texto extraído em `data/interim/phb2024/` (também ignorado; ver `data/interim/phb2024/README.md` para regenerar).
- **Offset de página: página do livro = página do PDF − 6.** Toda referência `(PHB24 p.X)` nos docs de `docs/regras/` usa a página do **livro**.
- Resumos de regras em `docs/regras/`, indexados em `docs/README.md`.

## Stack decidida

- **Servidor:** Rust (axum + SQLite via sqlx + WebSocket), workspace em `crates/` (`rpg_rules`, `rpg_content`, `content-tool`, `rpg_server`). O servidor é a única autoridade de regras; calcula todos os derivados e faz todas as rolagens.
- **Cliente:** SvelteKit 2 + Svelte 5 + TypeScript (`apps/web`), SPA com `adapter-static`. Tipos de API gerados do Rust via `ts-rs`, commitados em `apps/web/src/lib/api/generated/`.
- **Desktop:** Tauri 2 (`apps/desktop`) empacota a mesma UI web como app instalável, conectando a um servidor remoto.
- **Hospedagem:** servidor roda numa máquina sempre ligada, acessado via VPN/LAN (estilo servidor de Minecraft).
- **Login:** contas usuário/senha (argon2id); o Mestre cria e controla a mesa (campanha).
- **Conteúdo:** o Livro do Jogador 2024 pt-BR inteiro, versionado em JSON (`content/`), carregado embutido no binário do servidor.
- Detalhes de arquitetura, unidades internas e contratos de tipo: ver `AGENT.md` e `.specs/changes/app-fichas-v1/`.

## Convenções já estabelecidas

- Rust edition 2024, `rustfmt` padrão, `clippy -D warnings`; `thiserror` em libs, `anyhow` só em bins.
- TypeScript strict, Svelte 5 runes, sem `any`.
- IDs de conteúdo são slugs ASCII; `Compendium` é o registro único de conteúdo.
- Commits: Conventional Commits (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `infra`, `imp`, `breaking`), regex de validação em `AGENT.md`.
