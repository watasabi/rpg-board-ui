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

## Estado atual do repositório

Template Python genérico, ainda sem código do produto:

- `pyproject.toml`: nome `rpg-board-ui`, `requires-python = ">=3.12"`, `dependencies = []`, dev-only `ruff`. Nenhuma stack de UI foi escolhida.
- `src/__init__.py` existe mas está vazio. **`src/rpg_board_ui/` e `tests/` ainda não existem**, apesar de `AGENT.md`/`.cursorrules` os referenciarem como se já existissem.
- `AGENT.md`/`.cursorrules` exigem "registry pattern" e "extend base classes" — nenhum dos dois está implementado; é uma convenção para quando o código começar a existir, não um padrão já em uso.
- Único commit: `983c8c5 chore: initial commit from template`.
- `README.md` e `config/.env.example` carregam resíduos de um template de projeto de dados Databricks (placeholders de Confluence/Jira/stakeholders, seção de workspace Databricks, `queries/example_query.txt`). Não é a stack deste projeto; não documentar como se fosse.
- `.gitignore` ignora `data/external/*`, `data/interim/*`, `data/processed/*`, `models/*`; **`docs/` é versionado**.

## Convenções já estabelecidas (de `AGENT.md`/`pyproject.toml`)

- Gerenciador de pacotes: `uv` (`uv run ruff check`, `uv run ruff format`, `uv run pytest tests/`).
- Lint/format: `ruff`, `line-length = 79`, regras `['I', 'F', 'E', 'W', 'PL', 'PT']` (preview), ignora `E402`/`F811`.
- Python 3.12+: type hints obrigatórios em toda função pública, docstrings estilo Google.
- Commits: Conventional Commits (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `infra`, `imp`, `breaking`), regex de validação em `AGENT.md`.
- Importar sempre de `rpg_board_ui` (pacote absoluto), nunca caminhos relativos.

## Decisões em aberto

- Stack de UI (web, desktop, TUI) — não decidida neste trabalho.
- Modelagem de dados/persistência do personagem — ver `docs/modelo-de-dominio-ui.md` para os campos que o domínio precisa cobrir, sem prescrever schema ou banco.
