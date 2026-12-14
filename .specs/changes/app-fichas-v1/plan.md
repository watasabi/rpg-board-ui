# Plano: app de fichas D&D 2024 (rpg-board-ui v1)

## Context
O usuário quer o app propriamente dito, com foco em personagens: **criação assistida**, **gestão do kit** (inventário, peso, itens) e **gestão dinâmica da ficha durante a sessão** (PV, condições, efeitos, recursos), visível para **Mestre e Jogador** ao mesmo tempo. As fichas também precisam ser consultáveis fora de uma sessão.
Decisões já tomadas pelo usuário:
- **Stack:** servidor Rust (axum + SQLite + WebSocket) e cliente SvelteKit (TypeScript). O cliente sai como **app desktop instalável (Tauri 2)** e como a **mesma UI no navegador**.
- **Hospedagem:** o servidor fica numa **máquina sempre ligada**, acessada via VPN/LAN (estilo servidor de Minecraft).
- **Login:** contas com usuário e senha. O Mestre cria e controla a mesa.
- **Funcionalidades estilo Foundry:** rolagem pela ficha com chat, efeitos ativos, rastreador de combate, compêndio e fichas de criaturas para o Mestre. **Fora:** homebrew no compêndio e mapa/tokens.
- **Conteúdo:** o livro inteiro, com texto completo versionado em JSON (o repo é privado).
- **Repo:** o template Python será substituído.
- **UX:** legível e dinâmica, inspirada em BG3: tooltips aninhados, cartões de ação, pips de recursos.
Fluxo de trabalho do repo: skill `proj-specs-changes` (pasta `.specs/changes/<id>/` + entrada no `CHANGELOG.md`).

## Fatos verificados (não re-investigar)
- Raiz: `/home/rwp/code/rpg_board_ui`. Único commit: `983c8c5`. `docs/` e `AGENT.md` (seção Domain Rules) têm mudanças **não commitadas** da tarefa anterior.
- Arquivos versionados do template a remover: `.python-version`, `pyproject.toml`, `uv.lock`, `src/__init__.py`, `config/.env.example`, `queries/example_query.txt`, `queries/get_data/.gitkeep`, `models/.gitkeep`, `notebooks/{eda,get_data,modeling,processing,qa,training}/.gitkeep`, `reports/figures/.gitkeep`. Manter: `data/raw/.gitkeep`, `LICENSE`, `CHANGELOG.md` (Keep a Changelog pt-BR, já tem `## [Unreleased]`), `docs/`, `.gitignore` (será editado).
- Ferramentas: cargo/rustc 1.95 (edition 2024 ok), node 18.19.1, npm (sem pnpm), sqlite3, docker, make. **Libs do Tauri no Linux ausentes** (`webkit2gtk-4.1`, `libsoup-3.0`).
- Versões npm compatíveis com Node 18 (conferidas via `npm view … engines`): `@sveltejs/kit@^2`, `svelte@^5`, `vite@^6` (Vite 7 exige Node 20), `@sveltejs/vite-plugin-svelte@^5`, `@sveltejs/adapter-static@^3`, `vitest@^3`, `svelte-check@^4`, `typescript@^5`, `@tauri-apps/cli@^2`, `@tauri-apps/api@^2`. **Não usar Tailwind** (v4 exige Node 20); CSS próprio.
- Texto do PDF já extraído em `data/interim/phb2024/{text,layout}/pNNN.txt` + `full.txt` (página do livro = página do PDF − 6). Não versionado.
- Resumos verificados em `docs/regras/**`: progressões 1–20 das 12 classes, 48 subclasses, 390 magias (`magias/catalogo.md`, colunas `Nome|Escola|Classes|Tempo|Alcance|Comp.|Duração|C|R|Resumo|p.`), 75 talentos (10 Origem, 43 Gerais, 10 Estilo de Luta, 12 Dádivas Épicas), tabelas de armas/armaduras (`equipamento.md`), capacidade de carga (`fundamentos.md` linhas ~117–125: Médio/Pequeno carregar = For × 7 kg; Minúsculo For × 3,5; Grande For × 13,5; Enorme For × 27), multiclasse (`criacao-de-personagem.md`: Guardião/Paladino = metade arredondada **para cima**; Cavaleiro Místico/Trapaceiro Arcano = 1/3 arredondado **para baixo**), PV fixo por nível (`criacao-de-personagem.md` ~linha 124), Descanso Longo recupera **todos** os Dados de Vida.
- Formato de página do texto extraído: cabeçalhos `^CAPÍTULO \d \| …`, `^APÊNDICE [ABC] \| …`, número de página isolado `^\d{1,3}$`. Títulos decorativos usam caracteres de uso privado U+F7xx, que mapeiam para `char(cp − 0xF700)` (ex.: U+F775 → `u`, U+F7E1 → `á`).
- **Bugs nos docs** (corrigir no M0):
  - `docs/regras/fundamentos.md`, tabela de condições: na linha **Cego** falta "Ataques Afetados: jogadas de ataque contra você têm Vantagem e as suas têm Desvantagem" (fonte: `full.txt` linhas 48700–48702, deslocadas pela quebra de coluna).
  - `docs/modelo-de-dominio-ui.md` diz que os Dados de Vida "recuperam metade" (o certo é *todos*) e atribui a capacidade de carga a `equipamento.md` (o certo é `fundamentos.md`, tabela Capacidade de Carga).
- Nomes pt-BR exatos — 18 perícias: Acrobacia, Arcanismo, Atletismo, Atuação, Enganação, Furtividade, História, Intimidação, Intuição, Investigação, Lidar com Animais, Medicina, Natureza, Percepção, Persuasão, Prestidigitação, Religião, Sobrevivência.
- 13 tipos de dano: Ácido, Contundente, Cortante, Elétrico, Energético, Gélido, Ígneo, Necrótico, Perfurante, Psíquico, Radiante, Trovejante, Venenoso.
- 15 condições: Amedrontado, Atordoado, Caído, Cego, Contido, Enfeitiçado, Envenenado, Exaustão, Imobilizado, Incapacitado, Inconsciente, Invisível, Paralisado, Petrificado, Surdo.

## Arquitetura (fixa)

```
Cargo.toml                    workspace (members = crates/*; exclude = apps/desktop/src-tauri)
.cargo/config.toml            [env] TS_RS_EXPORT_DIR = { value = "apps/web/src/lib/api/generated", relative = true }
crates/rules/                 rpg_rules  — domínio puro (tipos de conteúdo, ficha, motor de derivados, efeitos, dados, ações). Sem IO.
crates/content/               rpg_content — carrega content/ embutido (include_dir 0.7), valida referências, expõe Compendium
crates/content-tool/          content_tool (bin `content-tool`) — normalização de texto + extratores (magias, talentos, glossário)
crates/server/                rpg_server (bin `rpg-board-server`) — axum 0.8, sqlx 0.8 (sqlite), auth, REST, WS, arquivos estáticos
content/                      JSON versionado (fonte de verdade das regras no app)
apps/web/                     SvelteKit 2 + Svelte 5 + TS, adapter-static (SPA, fallback index.html, ssr=false)
apps/desktop/src-tauri/       Tauri 2: casca que carrega apps/web/build e conversa com um servidor remoto
.specs/changes/app-fichas-v1/ CHANGE.md, plan.md, impact.md, verification.md ; .specs/changes/DIGEST.md
```
- **O servidor é a única autoridade.** Ele calcula todos os derivados e faz todas as rolagens; o cliente só renderiza e envia comandos. As regras não são duplicadas em TS.
- **Tipos TS gerados por `ts-rs` 10** (`#[derive(TS)] #[ts(export)]`). São gerados ao rodar `cargo test` e commitados em `apps/web/src/lib/api/generated/`. O web nunca declara à mão um tipo que exista no Rust.
- **Crates fixados:**
  - axum 0.8, tokio 1 (full), tower-http 0.6 (fs, cors, compression-gzip, trace)
  - sqlx 0.8 (`runtime-tokio`, `sqlite`, `migrate`) — **só `sqlx::query`/`query_as` em runtime, sem macros `query!`**
  - serde/serde_json 1, argon2 0.5, rand 0.8, uuid 1 (v4, serde), sha2 0.10, base64 0.22, chrono 0.4 (serde)
  - thiserror 2, anyhow 1, tracing + tracing-subscriber, include_dir 0.7, regex 1, clap 4 (derive), ts-rs 10
  - testes: tokio-tungstenite 0.24 (dev, server), tempfile 3
- **Unidades internas inteiras:**
  - distância em **decímetros** (1,5 m = 15; exibir `dm/10` com vírgula + " m")
  - peso em **gramas**
  - dinheiro em **PC** (PP = 10, PE = 50, PO = 100, PL = 1000)
- **IDs = slug ASCII:** minúsculas, sem acento, espaço e `/` viram `-`, sem pontuação (ex.: "Aumentar/Reduzir" → `aumentar-reduzir`). Formatos:
  - característica: `<classe>.<slug>`
  - subclasse: `<classe>.<subclasse-slug>`
  - característica de subclasse: `<classe>.<subclasse>.<slug>`
  - linhagem: `<especie>.<slug>`
  - recurso: mesmo id da característica que o concede

## Approach

### M0 — Commit pendente, cutover do repo, specs, correção dos docs
1. Commitar o trabalho anterior via eval `commit`: `d = await commit.draft(); await d.only("docs/**","AGENT.md"); await d.commit("docs: adiciona contexto do projeto e regras D&D 2024", ["- docs/regras extraídas do PHB 2024 pt-BR","- AGENT.md aponta para docs/"])`.
2. `git rm` dos arquivos de template listados em "Fatos". Apagar o diretório local `.venv/`.
3. `.gitignore`:
   - remover os blocos `# Python` e `# Models` e a linha `config/.env`
   - adicionar `target/`, `node_modules/`, `apps/web/build/`, `apps/web/.svelte-kit/`, `apps/desktop/src-tauri/target/`, `*.db`, `*.db-shm`, `*.db-wal`
   - manter os blocos `data/*`
4. Reescrever `AGENT.md`:
   - manter `## Project Overview`, `## Domain Rules` e `## Commit Message Convention` (com a regex) sem alteração
   - Tech Stack = tabela da Arquitetura acima
   - Project Structure = árvore acima
   - Code Conventions: Rust edition 2024, rustfmt padrão, `clippy -D warnings`, `thiserror` em libs e `anyhow` só em bins, doc comments `///` em itens `pub`; TS strict, Svelte 5 runes, sem `any`; IDs de conteúdo como slugs; o `Compendium` é o registro único de conteúdo (substitui as regras "registry pattern/base classes" do template)
   - Commands: os comandos da seção Verification
   - remover a regra "import from rpg_board_ui"
5. Reescrever `.cursorrules` com o mesmo conteúdo resumido: ler AGENT.md, convenções Rust/TS, comandos e commits.
6. Reescrever `README.md` em pt-BR:
   - o que é o app
   - como rodar o servidor (env vars do M3)
   - como conectar pelo navegador e pelo app
   - como gerar o build do app desktop (Linux local; o instalador Windows é gerado numa máquina Windows com `npm --prefix apps/desktop run tauri build`)
   - remover todo o conteúdo Databricks/UV/placeholders
7. Corrigir os docs:
   - linha **Cego** em `docs/regras/fundamentos.md`: acrescentar "Jogadas de ataque contra você têm Vantagem e as suas têm Desvantagem."
   - `docs/modelo-de-dominio-ui.md`: "recupera todos no Descanso Longo"; carga → `fundamentos.md`, fórmula "For × fator por tamanho (Médio/Pequeno 7 kg)"
   - em `docs/projeto.md`, substituir "Estado atual do repositório" e "Decisões em aberto" pela stack decidida
8. Criar `.specs/changes/DIGEST.md`: título + linha `- app-fichas-v1 — app de fichas v1 (em andamento)`.
9. Criar `.specs/changes/app-fichas-v1/`:
   - `CHANGE.md` no formato da skill: título "Change: app de fichas D&D 2024 v1"; `Created`; `Request` = frase do usuário; tabela Classification com Type Feature, Scope Large, Area rules/content/server/web/desktop, Status In progress, Phase "M0", NEXT ACTION "M1"; seções Impact, Plan (= milestones M0–M6) e Result (vazia)
   - `plan.md` = cópia deste plano
   - `impact.md` = tabela arquivo/diretório → o que muda → por quê (um registro por diretório da Arquitetura)
   - `verification.md` = checklist da seção Verification
10. Workspace `Cargo.toml`: `[workspace] members = ["crates/*"]`, `exclude = ["apps/desktop/src-tauri"]`, `resolver = "3"`, `[workspace.package] edition = "2024"`, `[workspace.dependencies]` com os crates fixados. Criar também `.cargo/config.toml`.
11. Commit: `chore: substitui template python por workspace rust + svelte`.

### M1 — `rpg_rules` (contrato de tipos e motor de regras; dependência de todo o resto)
Arquivos: `crates/rules/src/{lib.rs, ids.rs, content.rs, expr.rs, dice.rs, character.rs, effects.rs, derive.rs, actions.rs, validate.rs}`. Todos os tipos públicos derivam `Serialize, Deserialize, Clone, Debug, TS`. Enums são serializados em minúsculas/kebab.

**Enums base** (`ids.rs`):
- `Ability {For,Des,Con,Int,Sab,Car}` → `"for"…"car"`.
- `Skill` com as 18 perícias. Serde em kebab sem acento (`"lidar-com-animais"`). `Skill::ability()` segue a tabela de `fundamentos.md`. `Skill::label()` devolve o nome pt-BR com acento.
- `DamageType` com os 13 tipos (`"acido"`, `"contundente"` …).
- `Size {Minusculo,Pequeno,Medio,Grande,Enorme,Imenso}`.
- `Recovery {short: Option<RecoverAmount>, long: Option<RecoverAmount>}` com `RecoverAmount = All | Amount(Formula)`.

**Expressões** (`expr.rs`): `Formula(String)` avaliada por parser recursivo próprio (não existe crate equivalente pequeno que cubra `@refs` e dados).
- Gramática: `expr := term (('+'|'-') term)*`; `term := dice (('*'|'/') dice)*`; `dice := unary ('d' unary ('kh' int | 'kl' int)?)?`; `unary := '-' unary | atom`; `atom := int | '@' path | func '(' expr (',' expr)* ')' | '(' expr ')'`. Os sufixos `kh`/`kl` mantêm os N maiores/menores; os demais vão para `dropped`. Exemplo: `4d6kh3`.
- `path` usa `[a-z0-9_.-]+`. Funções: `min`, `max`, `divup`. `/` é divisão inteira para baixo.
- Avaliação:
  - `eval_int(&Ctx) -> Result<i64, ExprError>`: dados nesse contexto geram erro `DiceInNumericContext`.
  - `eval_roll(&Ctx, &mut impl Rng, crit: bool) -> RollResult`: crítico dobra a quantidade de cada termo de dado.
- Refs suportadas:
  - `@prof`, `@level` (nível total), `@class.<id>.level`
  - `@abl.<a>.mod`, `@abl.<a>.score`
  - `@scale.<class>.<coluna>`: valor da coluna de progressão no nível atual da classe. Coluna `kind=int` → inteiro (remove `+`; `—` vira 0). Coluna `kind=dice` → termo de dado.
  - `@exhaustion`, `@slot` (círculo usado ao conjurar; vale 0 fora de conjuração)
  - `@speed.walk.base`: deslocamento da espécie antes dos efeitos
  - ref desconhecida → `ExprError::UnknownRef(path)`
- `RollResult {formula, total, terms: Vec<RollTerm>}` com `RollTerm::Dice{count,sides,results:Vec<u8>,dropped:Vec<u8>} | RollTerm::Const{value,label}`.
- `D20Mode {Normal, Advantage, Disadvantage}`: vantagem e desvantagem juntas resultam em `Normal`. A outra rolagem do d20 vai em `dropped`.

**Conteúdo** (`content.rs`) — o JSON do M2 segue exatamente estes structs:
- `RichText(String)`: Markdown restrito (parágrafos, `**negrito**`, `_itálico_`, listas `- `, tabelas `|`) mais links `{{kind:id}}` ou `{{kind:id|rótulo}}`. `kind ∈ cond, rule, spell, item, feat, class, feature, species, background, creature`.
- `Change {target: String, op: Op, value: String, when: Option<When>}`.
  - `Op {Add, Set, Max, Grant}`.
  - `When {Unarmored, UnarmoredNoShield, ArmorWorn, StrengthAttack, MeleeAttack, RangedAttack}`.
- `EffectDef {id, name, changes: Vec<Change>, notes: Option<RichText>}`.
- `ResourceDef {id, name, max: Formula, recovery: Recovery}`.
- `Grant` (tag `kind`):
  - proficiências: `SaveProf{ability}`, `SkillProf{skill}`, `Expertise{skill}`, `WeaponProf{id}` (`"simples"`, `"marciais"` ou id de item), `ArmorProf{id}` (`"leve"|"media"|"pesada"|"escudo"`), `ToolProf{id}`, `Language{id}`
  - recursos e efeitos: `Resource{def}`, `Passive{effect}`, `Toggle{effect, cost: Option<(resource_id, u32)>}`
  - outros: `Spell{spell_id, always_prepared: bool}`, `Speed{kind, dm}`, `Sense{id, dm}`, `Feat{id}`, `AttacksPerAction{count}`, `WeaponMasteryCount{formula}`, `UnarmoredStrikeDie{column}`
- `ChoiceDef {id, label, count: Formula, options: OptionSource}`.
  - `OptionSource = Skills(Vec<Skill>) | AnySkill | ExpertiseFromProficient | Ids{kind, ids} | Spells{list_class, max_level, cantrips: bool} | Feats{category, max_level_prereq} | AnyLanguage | Tools(Vec<Id>) | Abilities(Vec<Ability>)`.
  - Cada opção selecionável também pode trazer `grants` quando é um objeto (ex.: invocações, metamagias, estilos de luta). Isso usa `Ids` com o kind `option`, e as opções ficam definidas em `ClassDef.options`.
- `Feature {id, name, level: u8, text: RichText, grants: Vec<Grant>, choices: Vec<ChoiceDef>}`.
- `ClassDef`:
  - identificação e base: `id, name, hit_die: u8, hp_fixed: u8, primary: AbilityReq, saves: [Ability;2], skill_choice: ChoiceDef`
  - proficiências e equipamento: `weapon_profs, armor_profs, tool_grants: Vec<Grant>, tool_choices: Vec<ChoiceDef>, starting_equipment: StartingEquipment {a: Vec<ItemQty>, a_gold_pc: i64, b_gold_pc: i64}`
  - multiclasse: `multiclass_grants: Vec<Grant>`
  - progressão: `progression: Vec<Column{key,label,kind: Int|Dice|Text, values:[String;20]}>`, `features: Vec<Feature>`
  - subclasses e opções: `subclass_level: u8, subclasses: Vec<SubclassDef{id,name,summary,text,features}>, options: Vec<OptionDef{id,name,prereq_text,text,grants,min_level}>`
  - magia: `spellcasting: Option<Spellcasting{ability, kind: Full|Half|Third|Pact, cantrips_col, prepared_col, slots_cols: Vec<String>, pact_slots_col, pact_level_col, spell_list: Vec<Id>}>`
  - `AbilityReq = AllOf(Vec<Ability>) | AnyOf(Vec<Ability>)`.
- `SpeciesDef {id, name, creature_type, sizes: Vec<Size>, speed_dm, features: Vec<Feature>, lineages: Vec<LineageDef{id,name,features}>}`.
- `BackgroundDef {id, name, abilities: [Ability;3], feat: Id, skills: [Skill;2], tool: Grant|ChoiceDef, equipment_a: Vec<ItemQty>, a_gold_pc, b_gold_pc}`.
- `FeatDef {id, name, category: Origin|General|FightingStyle|EpicBoon, prereq: FeatPrereq{min_level, abilities: AbilityReqMin, feature: Option<Id>, text}, repeatable: bool, text, grants, choices}`.
- `SpellDef`:
  - básico: `id, name, level: u8, school, classes: Vec<Id>`
  - conjuração: `casting_time{text, kind: Action|Bonus|Reaction|Minutes|Hours, amount}, ritual, range{text, dm: Option<u32>}, components{v,s,m: Option<{text, cost_pc: Option<i64>, consumed: bool}>}, duration{text, concentration, rounds: Option<u32>}`
  - texto: `text, higher_levels: Option<RichText>, cantrip_upgrade: Option<RichText>`
  - mecânica: `attack: Option<Melee|Ranged>, save: Option<Ability>, damage: Option<SpellDamage{dice: Formula, dtype, per_slot: Option<Formula>, cantrip_scaling: bool}>, heal: Option<SpellHeal{dice, per_slot}>, effect: Option<EffectDef>, page: u16`
- `ItemDef`:
  - básico: `id, name, kind: Weapon|Armor|Shield|Gear|Tool|Pack|Ammo|Focus|Magic|Mount|Vehicle, weight_g, cost_pc, text`
  - `weapon: Option<{category: Simple|Martial, range: Melee|Ranged, damage: Formula, dtype, properties: Vec<WeaponProperty{id, normal_dm, long_dm, versatile, ammo}>, mastery: Id}>`
  - `armor: Option<{category: Light|Medium|Heavy|Shield, base_ac, dex_cap: Option<i8>, str_req: Option<u8>, stealth_dis}>`
  - `pack_contents: Vec<ItemQty>`
  - `magic: Option<{rarity, attunement: bool, charges: Option<Formula>, ac_bonus, attack_bonus, effects: Vec<EffectDef>}>`
- `CreatureDef {id, name, size, ctype, ac, hp_avg, hp_dice, speed_text, abilities:[u8;6], cr, saves_text, skills_text, senses_text, languages_text, traits: Vec<NamedText>, actions: Vec<CreatureAction{name, text, attack_bonus: Option<i8>, damage: Option<Formula>, dtype: Option}>, page}`.
- `ConditionDef {id, name, text, effect: EffectDef}`; `GlossaryEntry {id, term, tag: Option<String>, text}`; `LanguageDef {id, name, rare: bool}`; `Tables {xp: [u32;20], multiclass_slots: [[u8;9];20]}`.
- **Alvos válidos de `Change.target`** (lista fechada; o `validate()` rejeita qualquer outro). `<a>` = atributo ou `all`; `<s>` = perícia; `<t>` = tipo de dano; `<c>` = id de condição.
  - CA: `ac.base`, `ac.bonus`
  - atributos: `abl.<a>.score`, `abl.<a>.max`
  - salvaguardas: `save.<a>.bonus|adv|dis`, `autofail.save.<a>`
  - testes e perícias: `check.<a>.bonus|adv|dis`, `skill.<s>.bonus|adv|dis|prof|expert`
  - ataque e dano: `attack.<melee|ranged|spell|all>.bonus|adv|dis`, `attacked.adv|dis`, `autocrit.melee`, `damage.<melee|ranged|all>.bonus`, `crit.range`
  - d20 e iniciativa: `d20.bonus`, `initiative.bonus|adv|dis`
  - deslocamento e sentidos: `speed.<walk|fly|swim|climb>`, `sense.<id>`
  - defesas: `resist.<t>`, `immune.<t>`, `vuln.<t>`, `immune.cond.<c>`
  - estado: `cond.<c>` (Grant: a condição conta como ativa, com badge e efeito), `incapacitated`
  - vida e magia: `hp.max.bonus`, `spell.dc.bonus`, `spell.attack.bonus`
  - proficiências: `prof.<weapon|armor|tool|language>.<id>`
- **Bônus em dados** (ex.: `value: "1d4"` da Bênção) nunca entram em valores estáticos da ficha. Eles aparecem como texto (`"+1d4 (Bênção)"`) e viram um `RollTerm` extra na rolagem da categoria correspondente.
- Validação: `Compendium` (definido no M2) implementa `fn validate(&self) -> Vec<ContentError>`.

**Personagem** (`character.rs`):
- `CharacterBuild`:
  - `schema_version: u32 (=1), name, alignment: Option<Id>, appearance: String, notes: String`
  - `species: {id, lineage: Option<Id>, size: Size}`, `background: {id, bonuses: BTreeMap<Ability,i8>}`
  - `ability_method: Standard|PointBuy|Rolled|Manual, base_scores: [u8;6]`
  - `classes: Vec<ClassEntry{class_id, level, subclass_id: Option<Id>, hp: Vec<HpChoice>}>` — a primeira entrada é a classe inicial; `hp[i]` vale para o nível i+2; `HpChoice = Fixed | RollPending | Rolled(u8)`
  - `choices: BTreeMap<choice_id, Vec<Id>>`, `feats: Vec<FeatPick{feat_id, source: String, choices}>`
  - `spells: Vec<SpellPick{spell_id, class_id, prepared: bool}>`, `starting_equipment: {class: A|B, background: A|B}`, `weapon_masteries: Vec<Id>`
- `CharacterState`:
  - vida: `hp_current, hp_temp, hp_max_reduction, hit_dice_spent: BTreeMap<u8,u8>, death_saves{successes,failures}, stable, dead`
  - condições e efeitos: `exhaustion: u8, conditions: Vec<AppliedCondition{condition_id, source: String, rounds: Option<u32>}>, effects: Vec<ActiveEffect{uid, effect: EffectDef, source_label, source_character: Option<Uuid>, concentration_of: Option<(Uuid, Id)>, rounds: Option<u32>, active: bool}>, concentration: Option<{spell_id, slot}>`
  - recursos: `slots_spent: [u8;9], pact_slots_spent: u8, resources_used: BTreeMap<Id,u32>, inspiration: bool`
  - kit: `inventory: Vec<InventoryItem{uid, item: ItemRef, qty: u32, equipped, attuned, charges: Option<u32>, notes}>`, com `ItemRef = Compendium(Id) | Custom{name, weight_g, cost_pc, text, ac_bonus, attack_bonus, attunement: bool, max_charges: Option<u32>}`
  - `currency: {pc,pp,pe,po,pl}`, `turn: {action, bonus, reaction: bool, movement_used_dm: u32}`

**Derivados** (`derive.rs`): `fn derive(build, state, &Compendium) -> CharacterSheet`. Ordem de cálculo:
1. Coletar os grants de: características de classe com `level ≤ nível da classe`, subclasse, espécie + linhagem, antecedente, talentos e opções escolhidas. Na multiclasse, as classes após a primeira usam `multiclass_grants` no lugar das profs iniciais e da escolha de perícias.
2. Atributos: `base + bônus de antecedente + Add de talentos e efeitos`, limitados por `abl.<a>.max` (padrão 20). `mod = (score − 10).div_euclid(2)`.
3. `prof = 2 + (nível_total − 1) / 4`.
4. Efeitos ativos = efeitos `Passive` + condições (via `ConditionDef.effect`; Exaustão usa refs `@exhaustion`) + `state.effects` com `active` + bônus mágicos de itens equipados ou sintonizados.
5. Agregação por alvo: se existe `Set` → mínimo dos `Set`; senão `max(base, Max…) + Σ Add`. `Grant` = flag.
6. **CA** = maior candidato aplicável + escudo (+2, ou o `base_ac` do item) + `ac.bonus` + bônus mágicos. Candidatos:
   - sem armadura: `10 + mod Des`
   - armadura vestida: `base_ac + min(mod Des, dex_cap)`
   - fórmulas `ac.base` com `When` satisfeito
   - armadura sem treino: o valor entra, mas gera aviso
   - devolver `ac_breakdown: Vec<(label, value)>`
7. **PV máx** = `hit_die da 1ª classe + mod Con` + Σ por nível extra (`Fixed` → `hp_fixed` da classe; `Rolled(n)` → n; `RollPending` → hp_fixed + aviso) + mod Con por nível, com mínimo de 1 por nível + `hp.max.bonus` − `hp_max_reduction`.
8. Salvaguardas, perícias (prof, especialização = 2×prof, `check.*`/`skill.*` bonus/adv/dis), Percepção Passiva = `10 + bônus de Percepção` (±5 por vantagem/desvantagem), iniciativa = `mod Des + initiative.bonus`.
9. Deslocamento:
   - `speed_dm` da espécie + efeitos; Exaustão = `−15 × nível`
   - peso total > capacidade de carga → deslocamento limitado a 15 dm + aviso
   - capacidade = `For × fator(tamanho)` em gramas (Minúsculo 3.500; Pequeno/Médio 7.000; Grande 13.500; Enorme 27.000; Imenso 54.500)
10. Conjuração:
    - por classe: `CD = 8 + mod + prof + spell.dc.bonus`, ataque = `mod + prof + spell.attack.bonus`, truques e preparadas máx. pelas colunas da progressão
    - espaços: classe única → colunas `slots_cols`; multiclasse → `Tables.multiclass_slots[nível_conjurador − 1]`, com `nível_conjurador = Σ Full + Σ divup(Half, 2) + Σ (Third / 3)`
    - Pacto: sempre separado, pelas colunas do Bruxo
11. Recursos: `max` avaliado e `used` vindo do estado.
12. Ataques:
    - armas equipadas: atributo For (corpo a corpo) ou Des (distância); Acuidade usa o maior; acerto = `mod + prof se proficiente + attack_bonus mágico + attack.*.bonus`; dano = `dado + mod + damage.*.bonus`; maestria listada se o id estiver em `weapon_masteries` e a contagem permitir
    - Ataque Desarmado: `1 + mod For`, ou o dado de `UnarmoredStrikeDie` + max(For, Des)
    - magias com `attack`
    - `attacks_per_action` = maior `AttacksPerAction` (não soma)
13. `roll_modes`: para cada categoria (`attack`, `save.<a>`, `check.<a>`, `skill.<s>`, `initiative`), a lista de fontes de vantagem e de desvantagem e o modo resultante. `d20_bonus` = Σ `d20.bonus` (Exaustão −2×nível).
14. `warnings: Vec<String>` (pt-BR). `CharacterSheet` traz tudo isso mais `build` e `state`.
- `CharacterSummary` é a visão para outros jogadores: `id, name, species, classes, hp_current, hp_max, hp_temp, ac, conditions, exhaustion, concentration, death_saves, dead`.

**Ações e rolagens** (`actions.rs`), funções puras sobre `(&mut CharacterState, &CharacterSheet, rng)` que devolvem `Vec<LogEntry>`:
- `CharacterAction` (serde tag `type`):
  - vida e dano: `Damage{amount, dtype: Option, critical}`, `Heal{amount}`, `SetTempHp{amount}`, `SetHp{value}`
  - condições e efeitos: `ApplyCondition{condition_id, rounds}`, `RemoveCondition{condition_id}`, `SetExhaustion{level}`, `AddEffect{effect, rounds, concentration_of}`, `ToggleEffect{uid, active}`, `RemoveEffect{uid}`
  - recursos e magia: `UseResource{id, amount}`, `RestoreResource{id, amount}`, `ToggleFeature{effect_id, active}` (gasta o custo do `Toggle`), `CastSpell{spell_id, slot: Option<u8>, pact: bool}` (gasta o espaço; se a magia tem concentração, encerra a anterior e inicia a nova), `SpendSlot{level, pact}`, `RecoverSlot{level, pact}`, `EndConcentration`
  - descanso e estado: `ShortRest{hit_dice: Vec<u8>}`, `LongRest`, `SetInspiration{value}`, `ResetTurn`, `UseActionEconomy{kind, value}`, `MoveDm{dm}`
  - inventário: `AddItem{item, qty}`, `RemoveItem{uid, qty}`, `UpdateItem{uid, equipped, attuned, charges, notes, qty}`, `SetCurrency{currency}`, `ConvertCurrency{from,to,amount}`
- Regras de dano (ordem fixa):
  1. imunidade → 0; resistência → metade, para baixo; vulnerabilidade → ×2
  2. desconta primeiro o PV temporário, depois o PV
  3. personagem já em 0 PV que sofre dano → +1 falha (+2 se `critical`)
  4. dano excedente ao chegar a 0 ≥ PV máx → `dead = true`
  5. se há concentração e o dano é > 0 → `LogEntry::ConcentrationCheck{dc = min(30, max(10, dano/2))}`
- Cura em 0 PV: zera as salvaguardas contra morte, `stable = false`.
- `SetTempHp` fica com o maior valor (não acumula).
- `ShortRest`: rola cada Dado de Vida + mod Con (mín. 1 por dado); recursos com `recovery.short`; espaços de Pacto restaurados.
- `LongRest`: PV ao máximo, PV temporário 0, todos os Dados de Vida recuperados, espaços zerados, recursos `long`, `exhaustion − 1`, `hp_max_reduction = 0`, salvaguardas contra morte zeradas.
- `RollRequest {kind: Ability{a} | Save{a, purpose: None|Concentration|Death} | Skill{s} | Initiative | Attack{attack_id} | Damage{attack_id, critical} | SpellAttack{spell_id} | SpellDamage{spell_id, slot, critical} | Heal{spell_id, slot} | HitDie{die} | Custom{formula}, mode: Option<D20Mode>, visibility: Public|Gm}` → `RollOutcome{label, result: RollResult, mode, breakdown: Vec<(String,i64)>, nat20, nat1}`.
- Efeitos colaterais de rolagens:
  - `Save{purpose: Death}`: ≥10 sucesso; 1 natural = 2 falhas; 20 natural = 1 PV e zera; 3 sucessos → `stable`; 3 falhas → `dead`
  - `Save{purpose: Concentration}` com falha → encerra a concentração e remove os efeitos `concentration_of` em todos os alvos (o server faz isso entre personagens)

**Validação** (`validate.rs`): `fn validate_build(build, &Compendium) -> Vec<Issue{severity: Error|Warning, path, message}>`.
- Erros:
  - array padrão ≠ permutação de `[15,14,13,12,10,8]`
  - compra por pontos com valor fora de 8–15 ou custo ≠ 27 (custos 8:0, 9:1, 10:2, 11:3, 12:4, 13:5, 14:7, 15:9)
  - rolagem fora de 3–18
  - bônus de antecedente diferente de {+2,+1} em atributos distintos ou {+1,+1,+1} nos três atributos do antecedente
  - atributo final > máximo
  - escolha sem a contagem exata, opção inválida ou perícia duplicada
  - nível total > 20
  - subclasse ausente com nível ≥ `subclass_level`
  - pré-requisito de multiclasse: todos os `primary` da nova classe e de cada classe existente ≥ 13, respeitando AllOf/AnyOf
  - pré-requisito de talento
  - magia fora da lista da classe, ou de círculo maior que o máximo da classe
  - truques além da coluna da progressão
- Avisos: `Manual`, preparadas acima do máximo.

**Testes unitários** (`crates/rules/tests/derive.rs`, `actions.rs`, `expr.rs`) usam o `Compendium` real (dev-dependency `rpg_content`). Enquanto o conteúdo não existe, usam um fixture mínimo em `crates/rules/tests/fixtures/mini/` com bárbaro, guerreiro, monge, mago, clérigo, paladino, feiticeiro, bruxo, as armas e armaduras usadas e as condições Envenenado/Exaustão. Os casos estão em Verification.

Commit: `feat(rules): motor de regras e tipos da ficha`.

### M2 — Conteúdo (`content/`, `rpg_content`, `content-tool`). Depende do M1. Paralelo ao M3.
1. **`crates/content`:**
   - `Compendium {classes, species, backgrounds, feats, spells, items, creatures, conditions, glossary, languages, tables}` em `BTreeMap<Id, _>`
   - `Compendium::embedded() -> &'static Compendium` (OnceLock + `include_dir!("$CARGO_MANIFEST_DIR/../../content")`)
   - `Compendium::from_dir(path)` para os testes
   - `content_hash()` = sha256 dos bytes, usado como ETag
   - `validate()` confere:
     - ids únicos e slug-válidos
     - todo `{{kind:id}}` e todo id referenciado (spell_list, feat do antecedente, ItemQty, mastery, Grant ids, condition ids) existe
     - progressões com 20 valores
     - todo `Formula` faz parse
2. **Layout de `content/`:** `meta.json`, `conditions.json`, `glossary.json`, `languages.json`, `tables.json`, `species.json`, `backgrounds.json`, `feats.json`, `spells.json`, `items.json`, `creatures.json`, `classes/<id>.json` (12 arquivos, subclasses e opções embutidas). Arrays ordenados por `name`. JSON com 2 espaços de indentação.
3. **`content-tool`** (clap):
   - `normalize <página-pdf>`: imprime o texto limpo da página. Regras:
     - mapear U+F700–U+F7FF → `char(cp − 0xF700)`
     - remover linhas `^\d{1,3}$`, `^(CAPÍTULO|APÊNDICE) .* \| `
     - juntar linhas do mesmo parágrafo: `-\n` + minúscula → sem hífen; senão espaço
     - linha vazia = novo parágrafo
   - `extract spells --out content/spells.json`:
     - percorre o `full.txt` normalizado de PDF 245–349 e divide nos cabeçalhos `^(Truque de [A-ZÀ-ú]|[1-9]º Círculo, )`; a linha anterior é o nome
     - campos lidos de `Tempo de Conjuração:`, `Alcance:`, `Componentes:`, `Duração:`
     - parágrafos `Usando um Espaço de Magia de Círculo Superior.` → `higher_levels`; `Aprimoramento de Truque.` → `cantrip_upgrade`
     - `damage`: primeiro `(\d+)d(\d+) de dano (\p{L}+)`; `per_slot`: `aumenta em (\d+)d(\d+) para cada círculo`
     - `save`: `salvaguarda de (Força|Destreza|Constituição|Inteligência|Sabedoria|Carisma)`; `attack`: `ataque (corpo a corpo|à distância) com magia`
     - `concentration`: `Concentração` na duração; `ritual`: `Ritual` no cabeçalho; `classes`: parênteses do cabeçalho → ids de classe; `page = pdf − 6`
     - `range.dm`: número em metros × 10
     - componente M: custo de `(\d[\d.]*) PO` → ×100 PC; `consumid[ao]` → `consumed`
     - recusa sobrescrever sem `--force`; ao final imprime a contagem (deve ser 390)
   - `extract feats --out content/feats.json`: cabeçalhos `^Talento (de Origem|Geral|de Estilo de Luta)` e `^Dádiva Épica` em PDF 205–217. Pré-requisito vem do parêntese; `repeatable` se o texto contém `Repetível`. Grants e choices de **Aumento de Atributo** saem do padrão "Aumente seu valor de X ou Y em 1, até um máximo de 20". Os demais grants são preenchidos à mão.
   - `extract glossary --out content/glossary.json`: PDF 366–383, entradas = linha título seguida de linha vazia; `tag` = `[…]`.
   - `link --content content/`: reescreve no lugar os campos `text`/`higher_levels`/`cantrip_upgrade`/`notes` de todos os JSON com as regras de auto-link do item 4. É idempotente: não re-linka o que já está dentro de `{{…}}`. Rodar uma vez, depois de todo o conteúdo autorado.
4. **Conteúdo autorado** (agentes paralelos; texto completo vem do `normalize` das páginas; números conferidos com `docs/regras/**`):
   - **`conditions.json`** — 15 condições com `EffectDef` exatos:
     - Amedrontado: `check.all dis`, `attack.all dis`
     - Atordoado: `incapacitated Grant`, `autofail.save.for`, `autofail.save.des`, `attacked adv`
     - Caído: `attack.all dis` + notas da regra de 1,5 m
     - Cego: `attack.all dis`, `attacked adv`
     - Contido: `speed.walk Set 0`, `attacked adv`, `attack.all dis`, `save.des dis`
     - Enfeitiçado: só notas
     - Envenenado: `attack.all dis`, `check.all dis`
     - Exaustão: `d20.bonus Add "-2*@exhaustion"`, `speed.walk Add "-15*@exhaustion"`
     - Imobilizado: `speed.walk Set 0` + notas
     - Incapacitado: `incapacitated Grant` + `initiative dis`
     - Inconsciente: `incapacitated`, `speed.walk Set 0`, `attacked adv`, `autofail.save.for/des`, `autocrit.melee Grant`
     - Invisível: `attack.all adv`, `attacked dis`, `initiative adv`
     - Paralisado: igual a Inconsciente, sem Caído
     - Petrificado: `incapacitated`, `speed.walk Set 0`, `attacked adv`, `autofail.save.for/des`, `resist.*` em todos os 13 tipos, `immune.cond.envenenado`
     - Surdo: só notas
   - **`classes/*.json`** (um agente por grupo de 4 classes):
     - progressão transcrita de `docs/regras/classes/<id>.md`
     - texto das características via `normalize` das páginas da classe
     - todo `Usos:/Recupera:` do doc vira `Grant::Resource`
     - mecânica obrigatória autorada:
       - Defesa sem Armadura: Bárbaro `ac.base Max "10+@abl.des.mod+@abl.con.mod" when Unarmored`; Monge `… +@abl.sab.mod when UnarmoredNoShield`
       - Fúria: `Toggle` com custo `barbaro.furia`, mudanças `resist.contundente/cortante/perfurante Grant`, `damage.melee.bonus Add "@scale.barbaro.dano-da-furia" when StrengthAttack`, `check.for adv`, `save.for adv`
       - Ataque Extra (`AttacksPerAction 2`; Guerreiro 3/4 nos níveis 11/20)
       - Maestria em Arma (`WeaponMasteryCount` pela coluna)
       - Artes Marciais (`UnarmoredStrikeDie`)
       - Ataque Furtivo (coluna dice)
       - perícias da classe
       - Estilos de Luta via `Feats{category: FightingStyle}`
       - Aumento no Valor de Atributo nos níveis da tabela → `Feats{category: General}`
       - opções (Invocações Místicas, Metamagia, Manobras etc.) em `options` com `min_level`
       - magias sempre preparadas das subclasses como `Grant::Spell{always_prepared: true}` no nível certo
       - `Spellcasting` com `spell_list` vindo de "Lista de Magias da Classe" (Cavaleiro Místico e Trapaceiro Arcano usam a lista de `mago`)
   - **`species.json`, `backgrounds.json`:** de `docs/regras/origens.md` + texto PDF 183–202; traços com `Resource`/`Sense`/`Resist` grants.
   - **`items.json`:**
     - todas as linhas de armas (38), armaduras e escudo (15), ferramentas (25) e equipamento de aventura, pacotes com `pack_contents`, munição, montarias/veículos, de `docs/regras/equipamento.md`
     - texto de efeito do equipamento via `normalize` PDF 219–239
     - itens mágicos citados no cap. 6
     - Defesa (Estilo de Luta) `ac.bonus Add 1 when ArmorWorn` e Arquearia `attack.ranged.bonus Add 2` ficam em `feats.json`
   - **`creatures.json`:** todas as criaturas do Ap.B (PDF 352–365), blocos completos, usando `layout/` quando o texto embaralhar.
   - **Magias com `effect` autorado:**
     - Bênção (`attack.all.bonus Add "1d4"`, `save.all.bonus Add "1d4"`)
     - Perdição (−1d4 nos mesmos alvos)
     - Escudo da Fé (`ac.bonus 2`), Escudo Arcano (`ac.bonus 5`), Armadura Arcana (`ac.base Max "13+@abl.des.mod" when Unarmored`)
     - Celeridade (`ac.bonus 2`, `save.des adv`, `speed.walk Add "@speed.walk.base"`)
     - Lentidão (`ac.bonus -2`, `save.des.bonus -2`, metade do deslocamento via `Add "-@speed.walk.base/2"`)
     - Invisibilidade e Invisibilidade Maior (`cond.invisivel Grant`)
     - Auxílio (`hp.max.bonus Add "5*(@slot-1)"`), Pele-Casca (`ac.base Max 17`), Pele-Rocha (resist contundente/cortante/perfurante)
     - Heroísmo (`immune.cond.amedrontado`), Orientação (`check.all.bonus 1d4`), Resistência (`save.all.bonus 1d4`)
     - Visão no Escuro (`sense.visao-no-escuro Max 180`), Passos Largos (`speed.walk Add 30`), Arma Mágica (`attack.all.bonus 1`, `damage.all.bonus 1`)
     - Proteção Contra Energia, Proteção Contra Veneno (`resist.venenoso`, `save.con adv`), Raio do Enfraquecimento (notas), Aumentar/Reduzir (notas)
     - Marca do Predador (`damage.all.bonus 1d6`)
     - Os valores de `@slot` são fixados no momento da conjuração: `CastSpell` grava o `EffectDef` com as fórmulas já avaliadas no `ActiveEffect`.
   - O texto de toda entrada passa por **auto-link** (passo do `content-tool link`): 1ª ocorrência por parágrafo de nome exato de condição → `{{cond:id}}`; de termo do glossário com `tag` → `{{rule:id}}`; de nome de magia em itálico → `{{spell:id}}`.
5. **Testes** em `crates/content/tests/content.rs`:
   - `validate()` vazio
   - contagens: spells 390 (34/64/63/51/41/48/34/21/18/16 por círculo), feats 75, classes 12, subclasses 48, backgrounds 16, species 10, conditions 15, armas 38, armaduras + escudo 15
   - amostras: Bola de Fogo = 3º, Evocação, `damage 8d6 igneo`, `per_slot 1d6`, `save des`; Acudir os Moribundos = truque, Necromancia, classes clerigo+druida, `range.dm 45`; Bárbaro nível 3 → `furias` "3", `dano-da-furia` "+2"
6. Commit: `feat(content): compêndio PHB 2024 estruturado`.

### M3 — Servidor (`crates/server`). Depende do M1; usa `rpg_content` (pode começar com o fixture mini).
- **Config** (env, com padrão): `RPG_BIND=0.0.0.0:7420`, `RPG_DB=./rpg-board.db`, `RPG_WEB_DIR=./apps/web/build`, `RPG_ALLOW_REGISTRATION=true`, `RUST_LOG=info`. Na subida: cria o arquivo do banco (`?mode=rwc`), roda `sqlx::migrate!("./migrations")`, loga a URL.
- **Migração `0001_init.sql`:**
  - `users(id TEXT PK, username TEXT UNIQUE NOT NULL, password_hash TEXT NOT NULL, created_at TEXT)`
  - `auth_tokens(token_hash TEXT PK, user_id TEXT REFERENCES users ON DELETE CASCADE, expires_at TEXT)`
  - `campaigns(id TEXT PK, name TEXT, gm_user_id TEXT, invite_code TEXT UNIQUE, created_at TEXT)`
  - `campaign_members(campaign_id, user_id, role TEXT CHECK(role IN ('gm','player')), PRIMARY KEY(campaign_id,user_id))`
  - `characters(id TEXT PK, owner_user_id TEXT, campaign_id TEXT NULL, name TEXT, build_json TEXT, state_json TEXT, version INTEGER, updated_at TEXT)`
  - `combats(campaign_id TEXT PK, data_json TEXT, updated_at TEXT)`
  - `chat_messages(id INTEGER PK AUTOINCREMENT, campaign_id TEXT, user_id TEXT, character_id TEXT NULL, visibility TEXT CHECK(visibility IN ('public','gm')), payload_json TEXT, created_at TEXT)`
  - pool com `PRAGMA foreign_keys=ON`, WAL
- **Auth:**
  - argon2id (padrão do crate)
  - token = 32 bytes aleatórios em base64url; guarda `sha256` hex; validade 30 dias
  - header `Authorization: Bearer <token>`; extractor `AuthUser` → 401 `{"error":"unauthorized"}`
  - username `^[a-z0-9_.-]{3,32}$` (normalizado para minúsculas), senha ≥ 8 → senão 422
- **Erros:** `AppError` → JSON `{error: code, message, issues?}`. Códigos: 400 `bad_request`, 401, 403 `forbidden`, 404 `not_found`, 409 `conflict` (username ou version), 422 `validation` (traz `issues`).
- **Permissões** (`perm.rs`, única fonte):
  - `can_view_full(user, char)` = dono **ou** GM da campanha do personagem
  - `can_view_summary` = membro da mesma campanha
  - `can_edit_build` = dono ou GM
  - `can_act(user, target, action)`:
    - dono ou GM → tudo
    - outro jogador da mesma campanha → só `Heal`, `AddEffect`, `ApplyCondition`, com `source_character_id` de um personagem dele na mesma campanha
    - o resto → 403
  - criaturas e combate: GM edita; jogador lê a ordem com NPCs reduzidos a `{name, conditions, status}`, onde `status ∈ "Ileso"` (PV = máx), `"Ferido"` (> metade), `"Sangrando"` (≤ metade, > 0), `"Caído"` (0)
- **REST** (prefixo `/api`; JSON; mudanças retornam o recurso atualizado):
  - Auth:
    - `POST /auth/register` → 201 `{token,user}` (403 se o registro estiver desligado)
    - `POST /auth/login` → 200 `{token,user}`
    - `POST /auth/logout` → 204
    - `GET /me`
  - Compêndio: `GET /compendium` → bundle JSON inteiro com `ETag: "<hash>"`, 304 em `If-None-Match`, gzip.
  - Dados avulsos: `POST /dice {formula}` (autenticado) → `RollResult`; não grava no chat. Fórmula inválida → 422.
  - Personagens:
    - `GET /characters` → `{owned: [CharacterSummary], campaign: [CharacterSummary]}`
    - `POST /characters/preview {build}` → `{sheet, issues}` (não persiste)
    - `POST /characters {build}` → valida (erro → 422). Estado inicial: PV máx; inventário montado pelos pacotes escolhidos (`ItemQty` resolvidos; `Pack` expandido em itens; ouro em `currency`); `RollPending` → rolado e salvo. → 201 `CharacterSheet`
    - `GET /characters/{id}` → `{full: CharacterSheet}` ou `{summary}` conforme a permissão
    - `PUT /characters/{id}/build {version, build}` → 409 se `version` divergir; valida; resolve `RollPending` (loga no chat); limita `hp_current` ao novo máximo; `version += 1`
    - `DELETE /characters/{id}` (dono)
    - `PUT /characters/{id}/campaign {campaign_id|null}` (dono, precisa ser membro)
    - `POST /characters/{id}/actions {action, source_character_id?}` → dentro de uma transação: lê, aplica `rpg_rules::actions`, grava, publica no hub, escreve os `LogEntry` no chat se houver campanha. `ConcentrationCheck` vira mensagem de chat com o botão de rolagem.
    - `POST /characters/{id}/rolls {RollRequest}` → `RollOutcome`, mais chat. Se houver combate ativo na campanha, `Initiative` grava o valor no combatente do personagem.
  - Campanhas:
    - `POST /campaigns {name}` → código de convite de 6 caracteres em `[A-HJ-NP-Z2-9]`
    - `POST /campaigns/join {invite_code}`
    - `GET /campaigns`, `GET /campaigns/{id}` (membros + summaries; GM recebe as sheets completas)
    - `POST /campaigns/{id}/invite-code` (GM, gera outro)
    - `DELETE /campaigns/{id}/members/{user_id}` (GM; desvincula os personagens do membro)
    - `GET /campaigns/{id}/chat?before=<id>&limit=50` (jogador não vê `gm`)
    - `POST /campaigns/{id}/chat {text, visibility}`
  - Combate:
    - `GET /campaigns/{id}/combat`
    - `POST /campaigns/{id}/combat/actions {CombatAction}`: `Start`, `End`, `AddCharacter{character_id}`, `AddCreature{creature_id, count}` (nomes "Lobo 1", "Lobo 2"; PV = `hp_avg`), `AddQuickNpc{name, ac, hp, init_bonus}`, `Remove{uid}`, `RollInitiative{uids|all_npcs}`, `SetInitiative{uid, value}`, `Next`, `Prev`, `NpcDamage{uid, amount}`, `NpcHeal`, `NpcCondition{uid, condition_id, add}`
    - jogador: só `SetInitiative` do próprio personagem
    - `Combat {active, round, turn_index, combatants: Vec<Combatant{uid, kind: Character{id}|Creature{creature_id}|Quick, name, initiative: Option<i32>, init_bonus, hp, hp_max, ac, conditions}>}`; ordem: iniciativa desc, depois bônus desc, depois nome
    - `Next` → para o personagem que inicia o turno: `ResetTurn` e decrementa `rounds` das condições e efeitos dele; os que chegam a 0 são removidos e registrados no chat ("efeito expirou")
- **WebSocket** `GET /api/ws?token=…`:
  - `Hub` = `tokio::sync::broadcast::channel::<HubEvent>(1024)`, com `HubEvent = CharacterChanged{id} | CharacterDeleted{id} | CombatChanged{campaign_id} | Chat{campaign_id, message_id} | CampaignChanged{campaign_id}`
  - cada conexão filtra por permissão e envia a mensagem já montada para aquele usuário: `{"type":"character","full"|"summary":…}`, `{"type":"character_deleted","id"}`, `{"type":"combat","campaign_id","combat"}` (versão do jogador ou do GM), `{"type":"chat","campaign_id","message"}`, `{"type":"campaign","campaign_id"}`
  - `RecvError::Lagged` → `{"type":"resync"}`
  - ping a cada 30 s; o cliente só manda `{"type":"ping"}`
- **Estático:**
  - `ServeDir(RPG_WEB_DIR)` com fallback para `index.html`
  - CORS: `CorsLayer` com qualquer origem, métodos GET/POST/PUT/DELETE e headers `authorization`, `content-type`, `if-none-match`; expor `etag`. Necessário para o Tauri, cuja origem é `tauri://localhost` ou `http://tauri.localhost`.
- **Testes de integração** (`crates/server/tests/api.rs`): `Router` montado com `sqlite::memory:` e `max_connections=1`, via `tower::ServiceExt::oneshot`. Para WS: `TcpListener` em `127.0.0.1:0` + tokio-tungstenite. Casos em Verification.
- **Packaging:** `Dockerfile` multi-stage.
  - stage node:18 → `npm ci && npm run build` em `apps/web`
  - stage rust:1.95 → `cargo build --release -p rpg_server`
  - runtime debian:bookworm-slim com o binário + `/app/web`, `ENV RPG_WEB_DIR=/app/web RPG_DB=/data/rpg-board.db`, `VOLUME /data`, `EXPOSE 7420`
- Commit: `feat(server): api, auth, websocket e combate`.

### M4 — Web (`apps/web`). Depende dos tipos gerados (M1) e da API (M3). Fazer em agente separado.
- **Setup:**
  - escrever os arquivos à mão (sem `npm create`): `package.json` (scripts `dev`, `build`, `check: svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`, `test: vitest run`), `svelte.config.js` (adapter-static `fallback: 'index.html'`), `vite.config.ts` (proxy `/api` → `http://localhost:7420` com `ws: true`), `src/routes/+layout.ts` (`export const ssr = false; export const prerender = false;`)
  - `engines.node ">=18.19"`; versões da seção Fatos
- **`lib/api/`:**
  - `server.ts`: `serverUrl()` = `localStorage['rpg.server']` no Tauri (`'__TAURI_INTERNALS__' in window`), senão `location.origin`
  - `client.ts`: `fetch` com Bearer de `localStorage['rpg.token']`; 401 → limpa e vai para `/login`; erros tipados com o `AppError` gerado
  - `ws.ts`: conecta em `serverUrl` com `ws(s)`; backoff 1 s/2 s/5 s/10 s; ao reconectar ou receber `resync`, recarrega os stores ativos
  - `generated/` vem do ts-rs
- **Stores** (Svelte 5 runes, `lib/stores/*.svelte.ts`):
  - `session` (user, token)
  - `compendium` (bundle carregado uma vez; mapas por kind/id)
  - `characters` (Map id → full | summary; atualizado pelo WS)
  - `campaign` (detalhe, combate, chat)
  - `connection` (`online|reconnecting|offline`)
- **Rotas:**
  - `/connect` (só Tauri: campo URL do servidor + "Testar conexão" via `GET /api/compendium` com HEAD/ETag)
  - `/login`, `/register`
  - `/` (Meus Personagens + Minhas Mesas + botões "Novo personagem", "Criar mesa", "Entrar com código")
  - `/characters/new` (wizard)
  - `/characters/[id]` (ficha)
  - `/characters/[id]/edit` (o mesmo wizard com o build carregado)
  - `/characters/[id]/level-up`
  - `/campaigns/[id]` (Mesa)
  - `/compendium`, `/compendium/[kind]/[id]`
- **Tema e layout:**
  - `src/app.css` com variáveis: `--bg #14110f`, `--panel #1f1a17`, `--panel-2 #2a231e`, `--border #4a3b2c`, `--gold #c9a45c`, `--text #e8dcc8`, `--muted #a8977d`, `--hp #b33a3a`, `--temp #3a7bb3`, `--magic #8a5cc9`, `--good #4f9a5b`, `--warn #d08a2e`
  - títulos em `Georgia, serif`; corpo em `system-ui`
  - breakpoints: <768 px mobile (coluna única + barra inferior de abas: Resumo, Ações, Magias, Inventário, Mais); ≥1100 px três colunas
- **Componentes** (`lib/components/`):
  - `RuleText.svelte`: parser próprio em `lib/richtext.ts` → AST → componentes; nunca usa `{@html}`. Links `{{…}}` viram `KeywordChip`.
  - `KeywordChip` + `Tooltip.svelte`:
    - hover de 300 ms (tap no mobile) abre um cartão com título, linha de tag (ex.: "3º Círculo · Evocação · Concentração"), corpo `RuleText` (aninhado) e botão "Abrir no compêndio"
    - clique fixa o tooltip (pilha de até 5, fechar com X ou Esc); no mobile abre como bottom sheet
    - cores dos chips por kind: cond `--warn`, spell `--magic`, item teal `#3a9a8f`, rule `--muted`, feature `--gold`
  - `HpBar` (atual/máx com sobreposição do temporário; campos "Dano" e "Cura" com select de tipo de dano; pips de salvaguardas contra morte quando em 0)
  - `AbilityTile` (clique = teste de atributo, botão secundário = salvaguarda)
  - `ResourcePips`, `SlotPips`, `ConditionBadge` (com tooltip do texto da condição)
  - `ActionEconomyBar` (Ação ●, Ação Bônus ▲, Reação ⟲, barra de Movimento; clicar marca como usado)
  - `AttackCard` (acerto, dano, maestria chip, botões Atacar e Dano/Crítico)
  - `SpellRow` (círculo, escola, ícones C/R, botão Conjurar com escolha de círculo)
  - `RollToast` + `ChatLog` (cartão de rolagem com dados, descartados em cinza, nat 20 dourado, nat 1 vermelho, breakdown no hover; botões contextuais como "Rolar salvaguarda de Concentração (CD X)")
  - `DiceTray` (fórmula livre)
  - `ConnectionDot`
- **Ficha `/characters/[id]`:**
  - coluna esquerda: identidade, Inspiração Heroica, HpBar, CA (com breakdown no tooltip), Iniciativa, Deslocamento, Bônus de Proficiência, Percepção Passiva, os 6 AbilityTile
  - centro, abas:
    - **Ações**: ActionEconomyBar, ataques, características ativáveis (`Toggle`) com custo, magias de ação
    - **Magias**: pips por círculo + Pacto, banner de Concentração, lista por círculo com toggle Preparada, botão Conjurar
    - **Inventário**: tabela Item/Qtd/Peso/Equipado/Sintonizado (contador x/3)/Cargas; barra de peso vs capacidade; linha de moedas com conversão; "Adicionar" pelo compêndio (busca) ou item personalizado
    - **Características**: agrupadas por fonte, com pips de recurso e RuleText
    - **Perícias**: as 18 + salvaguardas, marca de proficiência/especialização, clique rola
    - **Efeitos**: condições ativas, seletor das 15 condições, stepper de Exaustão 0–6, efeitos ativos (toggle/remover), construtor de efeito personalizado (nome, rodadas, lista de `target/op/value` com os alvos documentados num select)
    - **Notas**
  - botões "Descanso Curto" (diálogo para escolher Dados de Vida) e "Descanso Longo" (confirmação)
  - coluna direita (se houver campanha): ChatLog + DiceTray
  - avisos (`warnings`) num banner
- **Wizard `/characters/new`** (estado local; `POST /characters/preview` com debounce de 300 ms a cada mudança; painel lateral "Prévia" com CA, PV, perícias, atributos e `issues`). Passos:
  1. Classe: cartões das 12 classes com resumo, dado de vida, atributo primário; perícias da classe; escolhas de nível 1
  2. Origem: antecedente (tabela, bônus +2/+1 ou +1/+1/+1, talento de origem e suas escolhas); espécie, linhagem e tamanho
  3. Atributos: abas Padrão (selects por atributo, sem repetir valor), Compra (contador de 27 pontos), Rolagem (botão "Rolar 6×" que chama `POST /api/dice {formula:"4d6kh3"}` seis vezes e mostra os resultados para distribuir), Manual
  4. Equipamento: A/B de classe e de antecedente, com prévia dos itens
  5. Magias: se for conjurador, truques e magias conforme as colunas
  6. Detalhes: nome, alinhamento, aparência
  7. Nível inicial 1–20: para cada nível extra, as mesmas telas do level-up
  - "Criar" só fica habilitado sem `issues` de severidade error
- **Level-up:**
  - escolhe a classe (existente ou nova, com pré-requisito de multiclasse validado pela prévia)
  - PV Fixo/Rolar (`RollPending`)
  - subclasse se o nível = `subclass_level`
  - escolhas novas do nível (choices de features com `level` == novo nível)
  - talento no Aumento no Valor de Atributo
  - magias
  - salva com `PUT build`
- **Mesa `/campaigns/[id]`:**
  - **GM:**
    - grade de cartões da party: nome, classe/nível, HpBar com dano/cura rápidos, CA, Percepção Passiva, badges de condição, indicador de Concentração, resumo de espaços, salvaguardas contra morte
    - clicar abre a ficha completa num drawer
    - painel Combate: lista por iniciativa, turno atual destacado, Rodada N, Próximo/Anterior, "Adicionar" (PJ, criatura do compêndio com quantidade, NPC rápido), edição de PV/condições dos NPCs, drawer com o bloco de estatísticas da criatura
    - ChatLog com opção de rolagem "só Mestre"
    - código de convite com botão gerar outro
  - **Jogador:** a própria ficha (seletor se tiver vários personagens na mesa) + faixa da party (summaries) + ordem de combate (versão jogador) + ChatLog
- **Compêndio:** busca por nome (normalizada sem acento) e filtros por kind, círculo, escola e classe. A página de entrada usa RuleText e, se uma ficha estiver aberta, mostra "Adicionar à ficha" (magia/item).
- **Testes vitest:** `richtext.test.ts` (parágrafos, negrito, listas, tabela, links com e sem rótulo, `{{` sem fechamento fica como texto), `format.test.ts` (dm → "1,5 m", gramas → "6,5 kg", PC → "1 PO 5 PP").
- Commit: `feat(web): ficha, wizard, mesa e compêndio`.

### M5 — Desktop (`apps/desktop`)
- `apps/desktop/package.json`: devDependency `@tauri-apps/cli@^2`; script `"tauri": "tauri"`.
- `src-tauri/`: `Cargo.toml` (tauri 2, sem plugins), `src/main.rs` mínimo, `tauri.conf.json` com:
  - `productName "RPG Board"`, `identifier "dev.rwp.rpgboard"`
  - `build.frontendDist "../../web/build"`, `build.devUrl "http://localhost:5173"`, `beforeBuildCommand "npm --prefix ../web run build"`
  - janela 1280×800, título "RPG Board"
  - `app.security.csp: null`
  - ícones: escrever `apps/desktop/icon.svg` (1024×1024: hexágono de d20 em `#c9a45c` sobre `#14110f` com "20" central) e rodar `npx --prefix apps/desktop tauri icon apps/desktop/icon.svg -o apps/desktop/src-tauri/icons`
- Pré-requisito Linux: `sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev librsvg2-dev libayatana-appindicator3-dev build-essential libssl-dev`. **O implementador não roda sudo:** pede ao usuário. Se as libs não estiverem instaladas, entrega os arquivos e verifica o app pelo navegador (ver Contingências).
- Commit: `feat(desktop): casca tauri`.

### M6 — Fechamento
- Atualizar `.specs/changes/app-fichas-v1/CHANGE.md` (Status Verifying, tabela Result com os comandos e resultados) e `verification.md` (marcar os itens).
- `CHANGELOG.md` em `[Unreleased]` → `### Added`: servidor, compêndio, ficha, wizard, mesa/combate, app desktop. `### Removed`: template Python/Databricks.
- `DIGEST.md`: trocar "(em andamento)" por "(v1 entregue)".
- Commit: `docs: fecha change app-fichas-v1`.

## Execução paralela
- M0 → M1 sequenciais, feitos pelo agente principal (o contrato de tipos precisa estar estável).
- Depois, em paralelo, com donos exclusivos de arquivos:
  - **A** `content-tool` + `spells.json` + `feats.json` + `glossary.json`
  - **B** `classes/` Bárbaro–Clérigo
  - **C** Druida–Guerreiro
  - **D** Ladino–Paladino
  - **E** `conditions/species/backgrounds/items/creatures/languages/tables.json`
  - **F** `crates/server`
  - **G** `apps/web` (a partir dos tipos gerados e da especificação de API acima)
- Integrador: `crates/content` + testes de contagem, M5, M6.
- Cada agente recebe este plano inteiro e a lista de arquivos que é dono.

## Critical files & anchors
- `crates/rules/src/content.rs`: contrato JSON de todo o conteúdo; mudar só no M1 ou com todos os donos de conteúdo avisados.
- `crates/rules/src/expr.rs`: refs (`@scale`, `@speed.walk.base`, `@slot`, `@exhaustion`) e `kh` usados pelo conteúdo e pelo wizard.
- `crates/server/src/perm.rs`: única fonte de visibilidade Mestre × Jogador.
- `docs/regras/classes/*.md`: progressões verificadas, base dos `classes/*.json`.
- `data/interim/phb2024/full.txt`: fonte do texto completo; só existe localmente (não versionado).

## Verification
Rodar na raiz `/home/rwp/code/rpg_board_ui`:
1. `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` → sem erros.
2. `cargo test --workspace`. Deve passar e incluir obrigatoriamente:
   - **rules**:
     - (a) Bárbaro 3, For 16/Des 14/Con 16, sem armadura → CA 15; com Escudo → 17; PV (fixo) 35; recurso `barbaro.furia` máx 3; prof +2
     - (b) Guerreiro 1 com Cota de Malha + Escudo + talento Defesa → CA 19
     - (c) Monge 1, Des 16/Sab 16 → CA 16; com Escudo → 15
     - (d) Mago 3/Clérigo 2 → espaços [4,3,2]; Paladino 3/Feiticeiro 1 → nível de conjurador 3 → [4,2]; Bruxo 2/Feiticeiro 3 → Pacto 2 espaços de 1º + espaços [4,2]
     - (e) Exaustão 3 → `d20_bonus −6`, deslocamento Humano 90 → 45 dm
     - (f) Envenenado + vantagem → `attack` Normal
     - (g) Fúria ativa + 10 Cortante + 3 PV temporários → perde 3 temporários e 2 PV
     - (h) dano 25 com concentração → CD 12; dano 70 → CD 30
     - (i) salvaguarda contra morte com 20 natural → PV 1, contadores zerados
     - (j) Descanso Longo zera espaços, recupera todos os Dados de Vida, Exaustão −1; Descanso Curto devolve 1 Fúria
     - (k) expr `max(1, @abl.car.mod)` com Car 8 → 1; `@scale.ladino.ataque-furtivo` no nível 5 → 3d6; crítico em `2d6+3` → 4 dados + 3; `4d6kh3` → 3 mantidos e 1 em `dropped`
     - (o) Bênção ativa → `attack` exibe `"+1d4 (Bênção)"` e a rolagem de ataque tem um termo `1d4` extra; o bônus estático não muda
     - (l) For 15 Médio → capacidade 105.000 g
     - (m) compra por pontos `[15,15,15,8,8,8]` válida; `[15,15,15,15,8,8]` erro
     - (n) multiclasse Guerreiro→Mago com Int 12 → erro
   - **content**: contagens e amostras do M2.
   - **server**:
     - register/login/me
     - username duplicado → 409
     - criar personagem válido → 201 e `hp_current == hp_max`
     - build inválido → 422 com `issues`
     - GM cria mesa, jogador entra pelo código, vincula o personagem
     - segundo jogador `GET` o personagem → só `summary`
     - segundo jogador `Damage` no personagem → 403; `Heal` com `source_character_id` próprio → 200
     - WS do dono recebe `{"type":"character"}` após `Damage` feito pelo GM
     - `PUT build` com version antiga → 409
     - combate: `AddCreature` lobo ×2 → nomes "Lobo 1/2"; jogador vê `status` e não vê `hp`
     - `Next` decrementa `rounds` de uma condição de 1 → removida
3. Web: `cd apps/web && npm ci && npm run check && npm test && npm run build` → sem erros; `build/index.html` existe.
4. E2E manual:
   - `RPG_DB=/tmp/e2e.db cargo run -p rpg_server` e abrir `http://localhost:7420` em duas janelas (uma anônima)
   - Janela 1: registrar `mestre`, criar mesa "Teste" (anotar o código)
   - Janela 2: registrar `jogador`, criar Bárbaro nível 3 pelo wizard (array padrão, Soldado, Humano). Na prévia, CA e PV batem com o caso 2(a) quando os atributos coincidem. Entrar na mesa e vincular o personagem.
   - Mestre aplica 10 de dano Cortante pelo cartão da party → a ficha do jogador atualiza em < 1 s sem recarregar
   - Jogador ativa Fúria → pip de Fúria gasto, badge de resistência
   - Mestre aplica Envenenado → badge aparece para os dois; tooltip mostra o texto da condição com os chips
   - Jogador rola Ataque → chat mostra 2 d20 (um descartado) nos dois lados
   - Inventário: adicionar Corda de Cânhamo → peso total sobe 5 kg; Descanso Longo restaura PV
   - Mestre inicia combate, adiciona 2 Lobos, rola iniciativa, avança turnos → o jogador vê "Lobo 1 · Ferido" após o Mestre causar dano
5. Desktop (se as libs existirem): `npm --prefix apps/desktop ci && npm --prefix apps/desktop run tauri build` gera `.deb`/AppImage. Abrir, apontar `/connect` para `http://localhost:7420`, logar como `jogador`, ver a mesma ficha atualizando ao vivo.
6. `docker build -t rpg-board .` conclui; `docker run -p 7420:7420 -v /tmp/rpgdata:/data rpg-board` serve a UI em `http://localhost:7420`.

## Assumptions & contingencies
- **Inferências de produto** (o usuário pode mudar):
  - jogadores da mesma mesa veem PV/CA/condições uns dos outros
  - NPCs aparecem para os jogadores só com o status (Ileso/Ferido/Sangrando/Caído)
  - jogadores podem curar e aplicar efeitos e condições em aliados a partir do próprio personagem; dano em outros é só do GM
  - registro de contas aberto (`RPG_ALLOW_REGISTRATION=true`)
  - moedas não contam no peso
  - acima da capacidade de carga → deslocamento máx. 1,5 m + aviso
- **UI só em pt-BR**, tema escuro fixo.
- **Libs do Tauri ausentes e usuário indisponível para o sudo:** entregar `apps/desktop` sem build, marcar o item 5 como pendente em `verification.md` e validar o cliente pelo navegador (o mesmo código).
- **Fetch HTTP bloqueado no webview do Tauri** (conteúdo misto): adicionar `tauri-plugin-http` e trocar o `fetch` de `client.ts` por `@tauri-apps/plugin-http` só quando `isTauri`.
- **Instalador Windows:** gerado numa máquina Windows (`npm --prefix apps/desktop run tauri build`); documentado no README, sem cross-compile.
- **Extrator de magias ≠ 390:** completar as faltantes à mão a partir da lista de `docs/regras/magias/catalogo.md` (390 verificadas), mantendo o teste de contagem.
- **`damage`/`save` extraídos por regex errados em alguma magia:** corrigir à mão no JSON. O JSON é a fonte de verdade após a extração (o tool não roda de novo sem `--force`).
- **Bloco de criatura ilegível em `text/` e `layout/`:** renderizar `pdftoppm -f N -l N -png -r 110` e ler visualmente.
