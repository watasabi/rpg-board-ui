# Impact: app-fichas-v1

| Arquivo/diretório | O que muda | Por quê |
|---|---|---|
| `Cargo.toml`, `.cargo/config.toml` | Novos — workspace Rust (members `crates/*`, exclude `apps/desktop/src-tauri`), `TS_RS_EXPORT_DIR` | Base do monorepo Rust; export automático de tipos TS |
| `crates/rules/` | Novo crate `rpg_rules` — domínio puro: ids, expressões, contrato de conteúdo, personagem, derivados, ações, validação | Motor de regras sem IO, única fonte de cálculo de ficha; base de todo o resto |
| `crates/content/` | Novo crate `rpg_content` — carrega `content/` embutido, expõe `Compendium`, valida referências | Acesso tipado ao conteúdo versionado; usado por `rpg_server` e testes |
| `crates/content-tool/` | Novo bin `content-tool` — normalização de texto do PDF e extratores (magias, talentos, glossário) | Autoria semi-automática do conteúdo a partir do texto extraído do PHB |
| `content/` | Novo — JSON versionado (classes, espécies, antecedentes, talentos, magias, itens, criaturas, condições, glossário, idiomas, tabelas) | Fonte de verdade das regras no app, substitui os resumos em `docs/regras/` como dado de runtime |
| `crates/server/` | Novo bin `rpg-board-server` — axum, sqlx (SQLite), auth, REST, WebSocket, estáticos, combate | Backend único, autoridade de regras e de visibilidade Mestre×Jogador |
| `apps/web/` | Novo — SvelteKit 2 + Svelte 5 + TS, `adapter-static` (SPA): ficha, wizard, mesa, compêndio | Cliente web, também servido pelo backend e empacotado pelo Tauri |
| `apps/desktop/` | Novo — casca Tauri 2 carregando `apps/web/build`, conectando a servidor remoto | App desktop instalável, mesma UI web |
| `.python-version`, `pyproject.toml`, `uv.lock`, `src/__init__.py`, `config/.env.example`, `queries/*`, `models/.gitkeep`, `notebooks/*/.gitkeep`, `reports/figures/.gitkeep`, `.venv/` | Removidos | Resíduos do template Python/Databricks, sem uso neste projeto |
| `.gitignore` | Reescrito: remove blocos Python/Models, adiciona `target/`, `node_modules/`, builds do web, `*.db*` | Reflete a stack Rust/Node e os artefatos do SQLite |
| `AGENT.md`, `.cursorrules`, `README.md` | Reescritos para a stack Rust/SvelteKit/Tauri, em pt-BR onde aplicável | Documentação precisa refletir o projeto real, não o template |
| `docs/regras/fundamentos.md` | Corrige linha da condição Cego (faltava efeito em jogadas de ataque) | Bug de extração do PDF corrigido antes de virar `content/conditions.json` |
| `docs/modelo-de-dominio-ui.md` | Corrige "Dados de Vida recuperam todos" e fonte de capacidade de carga | Bugs de transcrição que afetariam `derive.rs` se não corrigidos |
| `docs/projeto.md` | Substitui "Estado atual"/"Decisões em aberto" pela stack decidida | Documento de contexto não pode descrever decisões já tomadas como em aberto |
| `.specs/changes/DIGEST.md`, `.specs/changes/app-fichas-v1/*` | Novos — rastreamento da change conforme skill `proj-specs-changes` | Processo do repo para mudanças grandes |
| `CHANGELOG.md` | Atualizado no M6 (`[Unreleased]`) | Registro das funcionalidades entregues e do template removido |
