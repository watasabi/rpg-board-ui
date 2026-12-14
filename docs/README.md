# Documentação

Índice de `docs/`. Gerado a partir do Livro do Jogador D&D 5e 2024 (tradução pt-BR "Heróis Anônimos") e do estado do repositório.

## Contexto do projeto

- [`projeto.md`](projeto.md) — objetivo do produto, estado atual do repo, convenções.
- [`modelo-de-dominio-ui.md`](modelo-de-dominio-ui.md) — implicações das regras para a UI: personagem estático, derivados, estado dinâmico de sessão, kit, fluxo de criação, visibilidade Mestre × Jogador.

## Regras (`regras/`)

| Arquivo | Conteúdo | Cap./Apêndice |
|---|---|---|
| [`regras/fundamentos.md`](regras/fundamentos.md) | atributos, testes D20, proficiência, ações, interação social, exploração, combate, dano e cura, descansos, condições | Cap.1 |
| [`regras/criacao-de-personagem.md`](regras/criacao-de-personagem.md) | 5 passos, geração de atributos, idiomas, alinhamento, avanço de nível, multiclasse | Cap.2 |
| [`regras/classes/README.md`](regras/classes/README.md) | tabela das 12 classes + 48 subclasses | Cap.3 |
| `regras/classes/*.md` | uma por classe: traços, multiclasse, progressão 1–20, características por nível, subclasses, lista de magias | Cap.3 |
| [`regras/origens.md`](regras/origens.md) | 16 antecedentes, 10 espécies, linhagens | Cap.4 |
| [`regras/talentos.md`](regras/talentos.md) | Talentos de Origem, Gerais, Estilo de Luta, Dádiva Épica | Cap.5 |
| [`regras/equipamento.md`](regras/equipamento.md) | moedas, armas, armaduras, ferramentas, equipamento de aventura, montarias, serviços, itens mágicos, fabricação | Cap.6 |
| [`regras/magias/conjuracao.md`](regras/magias/conjuracao.md) | regras de conjuração: espaços, componentes, duração, Concentração, alcance, áreas de efeito | Cap.7 |
| [`regras/magias/catalogo.md`](regras/magias/catalogo.md) | catálogo das 390 magias por círculo | Cap.7 |
| [`regras/criaturas.md`](regras/criaturas.md) | índice de criaturas (ND, CA, PV, deslocamento) | Ap.B |
| [`regras/glossario.md`](regras/glossario.md) | termos do livro em ordem alfabética | Ap.C |

### Omitido deliberadamente

- **Apêndice A (Multiverso)** — lore de cenários de campanha, não mecânica relevante para a UI.
- Missões, aventuras, histórias, texto de sabor/narrativo de classes, espécies, antecedentes e itens.

## Convenções dos docs de regras

- Idioma pt-BR, terminologia exata da tradução (ver `regras/glossario.md` para termos-chave com equivalente em inglês quando confirmado).
- Cada seção termina com `(PHB24 p.X)` usando a **página do livro**.
- **Offset: página do livro = página do PDF − 6.**
- Texto resumido/parafraseado; só dados mecânicos (números, tabelas, fórmulas) são transcritos literalmente.
- Recursos limitados anotados como `Usos: <fórmula/tabela> · Recupera: Descanso Curto|Longo|outro`.
- Fonte do texto extraído: `data/interim/phb2024/` (não versionado; ver `data/interim/phb2024/README.md` para regenerar a partir de `data/external/dampd-5e---livro-do-jogador-2024.pdf`).
