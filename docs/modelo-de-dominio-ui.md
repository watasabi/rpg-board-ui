# Implicações das regras para a UI

Derivado das regras em `docs/regras/`; cada item cita o arquivo de origem. Documento de domínio, não de schema — não prescreve banco de dados nem framework.

## Personagem estático (definido na criação, muda só por avanço/edição deliberada)

- Espécie + linhagem/ancestralidade (quando aplicável: Elfo, Gnomo, Tiferino, Draconato, Golias) — `regras/origens.md`.
- Antecedente — `regras/origens.md`.
- Classe(s) e nível de cada uma (multiclasse), subclasse de cada classe (escolhida no nível 3) — `regras/classes/README.md`, `regras/classes/*.md`.
- Valores de atributo (6) e origem de cada bônus (array/compra/rolagem + ajuste de antecedente + talentos) — `regras/criacao-de-personagem.md`.
- Proficiências: salvaguardas, perícias (+ Especialização quando houver), armas, armaduras, ferramentas, idiomas — `regras/fundamentos.md`, `regras/classes/*.md`, `regras/origens.md`.
- Talentos (Origem, Gerais, Estilo de Luta, Dádiva Épica) — `regras/talentos.md`.
- Características de classe/subclasse/espécie (texto + efeito mecânico) — `regras/classes/*.md`, `regras/origens.md`.
- Alinhamento, nome, aparência — texto livre, sem regra mecânica.

## Atributos derivados (recalculados a partir do estático; UI nunca deve pedir para editar à mão)

| Derivado | Fórmula | Fonte |
|---|---|---|
| Modificador de atributo | `⌊(valor − 10) / 2⌋` | `fundamentos.md` |
| Bônus de Proficiência | por nível total (tabela) | `fundamentos.md` |
| Bônus de salvaguarda | `mod atributo + BP (se proficiente)` | `fundamentos.md` |
| Bônus de perícia | `mod atributo + BP (se proficiente, dobrado se Especialização)` | `fundamentos.md` |
| Percepção Passiva | `10 + mod Percepção` | `fundamentos.md` |
| Iniciativa | `mod Destreza (+ talentos/características)` | `fundamentos.md` |
| CA | `10 + mod Des + mod Con` (sem armadura) ou valor da armadura/escudo/Defesa sem Armadura de classe | `fundamentos.md`, `equipamento.md`, `classes/*.md` |
| PV máximo | PV nível 1 (máx. do dado + mod Con) + por nível acima (fixo ou rolado + mod Con) | `criacao-de-personagem.md` |
| CD de magia | `8 + mod atributo de conjuração + BP` | `magias/conjuracao.md` |
| Ataque de magia | `mod atributo de conjuração + BP` | `magias/conjuracao.md` |
| Espaços de magia | tabela de progressão da classe; multiclasse usa tabela combinada separada; Bruxo usa Magia de Pacto à parte | `classes/*.md`, `criacao-de-personagem.md` |
| Magias preparadas máx. | fórmula por classe (ex. `nível + mod atributo`, varia por classe) | `classes/*.md` |
| Capacidade de carga | `For × fator por tamanho` (Médio/Pequeno 7 kg) | `fundamentos.md` (tabela Capacidade de Carga) |
| Bônus de ataque (arma) | `mod atributo (For ou Des) + BP (se proficiente) + bônus mágico`; maestria disponível se arma proficiente | `equipamento.md` |

## Estado dinâmico de sessão (muda rodada a rodada; é o que a "gestão dinâmica" do produto rastreia)

- PV atual / máximo / temporários.
- Dados de Vida: total vs. gastos (recupera todos no Descanso Longo).
- Salvaguardas contra Morte: sucessos, falhas (zeram ao estabilizar ou recuperar PV).
- Condições ativas: lista com fonte e duração — `fundamentos.md#condições`.
- Nível de Exaustão (0–6) — `fundamentos.md#condições`.
- Concentração: magia ativa, CD de manutenção ao tomar dano — `magias/conjuracao.md`.
- Espaços de magia gastos por círculo (incluindo contagem separada de Magia de Pacto para Bruxo) — `classes/bruxo.md`, `criacao-de-personagem.md`.
- Recursos de classe/espécie/talento com uso limitado: ver tabela consolidada abaixo — campos `Usos` e `Recupera` extraídos de cada `classes/*.md`/`origens.md`/`talentos.md`.
- Inspiração Heroica (on/off) — `fundamentos.md`.
- Recursos "ativados" temporários por rodada/minuto (ex. Fúria do Bárbaro, Forma Selvagem do Druida): estado ligado/desligado + duração restante — `classes/barbaro.md`, `classes/druida.md`.
- Iniciativa rolada e ordem de combate da cena — `fundamentos.md`.
- Ações/Ação Bônus/Reação usadas no turno atual (reseta a cada turno) — `fundamentos.md`.
- Deslocamento restante no turno — `fundamentos.md`.
- Transições de Descanso Curto/Longo: cada um reseta um subconjunto específico de recursos (listado por classe em `classes/*.md`; regra geral em `fundamentos.md#descansos`).

### Recursos limitados por classe (`Usos · Recupera`)

Tabela consolidada a partir de cada `classes/*.md` (buscar `Usos:` em cada arquivo para a lista completa; exemplos âncora):

| Recurso | Classe | Usos | Recupera |
|---|---|---|---|
| Fúria | Bárbaro | ver `classes/barbaro.md` | Descanso Longo |
| Inspiração de Bardo | Bardo | ver `classes/bardo.md` | Descanso Curto/Longo |
| Canalizar Divindade | Clérigo/Paladino | ver `classes/clerigo.md`, `classes/paladino.md` | Descanso Curto/Longo |
| Pontos de Feitiçaria | Feiticeiro | ver `classes/feiticeiro.md` | Descanso Longo |
| Pontos de Foco | Monge | ver `classes/monge.md` | Descanso Curto/Longo |
| Imposição de Mãos | Paladino | ver `classes/paladino.md` | Descanso Longo |

A UI deve gerar essa tabela por personagem a partir das características de classe/subclasse/espécie/talento efetivamente escolhidas, não como lista fixa.

## Kit / inventário

- Itens: nome, quantidade, peso, custo, equipado (sim/não), vestido (armadura), sintonizado (máx. 3 itens mágicos simultâneos), cargas restantes — `equipamento.md`.
- Moedas: PC/PP/PE/PO/PL com taxas de conversão — `equipamento.md`.
- Pacotes iniciais (A/B por classe e por antecedente) como ponto de partida do inventário — `classes/*.md`, `origens.md`.
- Armas com propriedades e maestria disponível — `equipamento.md`.

## Fluxo de criação (wizard)

Os 5 passos de `criacao-de-personagem.md`, cada um com as validações que a regra implica:

1. Escolher Classe — define dado de PV, salvaguardas, proficiências iniciais.
2. Determinar Origem (antecedente + espécie) — ajuste de atributos, talento de origem, idiomas, traços de espécie.
3. Determinar Valores de Atributo — array padrão, compra por pontos (total 27, custos da tabela, máx. 20 após bônus) ou rolagem 4d6; aplicar ajuste do passo 2.
4. Descrever Personagem — nome, alinhamento, aparência (sem validação mecânica).
5. Preencher Detalhes — calcular todos os derivados da tabela acima.

Multiclasse (quando adicionada depois do nível 1) exige validar pré-requisitos de atributo mínimo por classe (`criacao-de-personagem.md`) antes de liberar a escolha.

## Visibilidade Mestre × Jogador

**Proposta inicial — decisão de produto, não regra do livro.** Ajustar conforme o usuário validar.

| Grupo de dados | Jogador (dono) | Jogador (outros personagens) | Mestre |
|---|---|---|---|
| Personagem estático próprio | vê e edita | — | vê, edita |
| Personagem estático de outros | — | vê (somente leitura, resumo) | vê, edita |
| Derivados | vê (somente leitura, calculado) | vê resumo (PV/CA) | vê |
| Estado dinâmico de sessão próprio | vê e edita | — | vê, edita |
| Estado dinâmico de outros PJs | — | vê parcial (PV, condições visíveis) | vê e edita tudo |
| Kit/inventário próprio | vê e edita | — | vê, edita |
| Kit/inventário de outros | — | não vê (a menos que compartilhado) | vê, edita |
| Criaturas/NPCs (`regras/criaturas.md`) | não vê estatísticas | não vê | vê e edita |

Granularidade exata (ex. esconder PV exato de outros PJs vs. mostrar barra) fica para quando a stack de UI for escolhida.
