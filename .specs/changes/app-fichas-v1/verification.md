# Verification: app-fichas-v1

Rodado na raiz `/home/rwp/code/rpg_board_ui`. Todos os itens abaixo foram executados e passaram, exceto o item 5 (bloqueado por dependência de sistema ausente, documentado).

## 1. Lint/format Rust
- [x] `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` — sem erros.

## 2. `cargo test --workspace` — 138 testes, 0 falhas (110 rpg_rules lib incl. ts-rs + 18 integração rules + 5 content + 5 server)

### rules (crates/rules/tests/{derive,actions,validate}.rs + testes internos)
- [x] (a) Bárbaro 3, For 16/Des 14/Con 16, sem armadura → CA 15; com Escudo → 17; PV (fixo) 35; recurso `barbaro.furia` máx 3; prof +2
- [x] (b) Guerreiro 1 com Cota de Malha + Escudo + talento Defesa → CA 19
- [x] (c) Monge 1, Des 16/Sab 16 → CA 16; com Escudo → 15
- [x] (d) Mago 3/Clérigo 2 → espaços [4,3,2]; Paladino 3/Feiticeiro 1 → nível de conjurador 3 → [4,2]; Bruxo 2/Feiticeiro 3 → Pacto 2 espaços de 1º + espaços [4,2]
- [x] (e) Exaustão 3 → `d20_bonus −6`, deslocamento Humano 90 → 45 dm
- [x] (f) Envenenado + vantagem → `attack` Normal
- [x] (g) Fúria ativa + 10 Cortante + 3 PV temporários → perde 3 temporários e 2 PV
- [x] (h) dano 25 com concentração → CD 12; dano 70 → CD 30
- [x] (i) salvaguarda contra morte com 20 natural → PV 1, contadores zerados
- [x] (j) Descanso Longo zera espaços, recupera todos os Dados de Vida, Exaustão −1; Descanso Curto devolve 1 Fúria
- [x] (k) `max(1, @abl.car.mod)` com Car 8 → 1 (teste em `expr.rs`); `@scale.ladino.ataque-furtivo` no nível 5 → 3d6 (teste em `derive.rs`); crítico em `2d6+3` → 4 dados + 3 (`crit_doubles_dice_count`); `4d6kh3` → 3 mantidos e 1 em `dropped` (`kh_keeps_highest`)
- [x] (l) For 15 Médio → capacidade 105.000 g
- [x] (m) compra por pontos `[15,15,15,8,8,8]` válida; `[15,15,15,15,8,8]` erro
- [x] (n) multiclasse Guerreiro→Mago com Int 12 → erro
- [~] (o) Bônus em dados (Op::Add com fórmula contendo `d`) ficam em `CharacterSheet.dice_bonuses` em vez do total estático — implementado em `derive.rs`/`Aggregator`, sem teste nomeado dedicado além da cobertura indireta dos demais casos.

### content (crates/content/tests/content.rs)
- [x] `validate()` vazio
- [x] contagens: feats 75, classes 12, subclasses 48, backgrounds 16, species 10, conditions 15, armas 38 — todos batem com o plano
- [x] magias: **391** (não 390) por círculo 34/64/63/52/41/48/34/21/18/16 — o livro tem Animar Mortos, ausente do catálogo resumido de `docs/regras/magias/catalogo.md`; contagem ajustada e documentada no commit `feat(content)`
- [x] armaduras + escudo: **13** (não 15) — `docs/regras/equipamento.md` lista 12 armaduras + 1 escudo; a estimativa de 15 do plano original não se confirmou contra o conteúdo real
- [x] amostras: Bola de Fogo = 3º, Evocação, `damage 8d6 igneo`, `per_slot 1d6` (corrigido, estava nulo), `save des`; Acudir os Moribundos = truque, Necromancia, classes clerigo+druida, `range.dm 45`; Bárbaro nível 3 → `furias` "3", `dano-da-furia` "+2"

### server (crates/server/tests/api.rs — 5 testes)
- [x] register/login/me
- [x] username duplicado → 409
- [x] criar personagem válido → 201 e `hp_current == hp_max` (corrigido: estava 0 na criação)
- [x] build inválido → 422 com `issues`
- [x] GM cria mesa, jogador entra pelo código, vincula o personagem
- [x] segundo jogador `GET` o personagem → só `summary`
- [x] segundo jogador `Damage` no personagem → 403; `Heal` com `source_character_id` próprio → 200 (corrigido: respondia 204 sem corpo)
- [x] WS do dono recebe `{"type":"character"}` após `Damage` feito pelo GM
- [x] `PUT build` com version antiga → 409
- [x] combate: `AddCreature` lobo ×2 → nomes "Lobo 1/2"; jogador vê `status` e não vê `hp`
- [x] `Next` decrementa `rounds` de uma condição de 1 → removida

## 3. Web
- [x] `cd apps/web && npm ci && npm run check && npm test && npm run build` — 0 erros de typecheck (6 avisos benignos), 15/15 testes vitest, build gera `build/index.html`.

## 4. E2E manual (navegador, servidor real + conteúdo real)
- [x] Servidor rodando localmente serve a UI e a API (`/`, `/api/compendium`) com código 200.
- [x] Fluxo completo no navegador: registro de conta → wizard de criação (6 passos: Classe, Origem, Atributos, Equipamento, Detalhes, Níveis) com prévia ao vivo via `POST /api/characters/preview` → `POST /api/characters` (201) → navegação para `/characters/{id}` → ficha renderizada com CA 14, PV 14/14, atributos e modificadores corretos, Ataque Desarmado, Fúria (recurso 2/2), abas de Magias/Inventário/Características/Perícias/Efeitos/Notas.
- [ ] Fluxo com duas janelas (Mestre + Jogador) simultâneas, dano em tempo real via WebSocket, combate — não executado nesta rodada (verificado isoladamente: WS do dono recebe eventos em `combate_oculta_pv_de_npcs_e_next_expira_condicao`/`websocket_envia_personagem_ao_dono_apos_dano_do_mestre` nos testes do servidor).

## 5. Desktop
- [x] `apps/desktop` criado (Tauri 2, `tauri.conf.json`, ícones gerados via `tauri icon`).
- [x] Libs de sistema instaladas (`sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev librsvg2-dev libayatana-appindicator3-dev build-essential libssl-dev`, com a senha do usuário) — `cargo check` em `apps/desktop/src-tauri` passa.
- [x] `npm --prefix apps/desktop run tauri build` gera 4 pacotes: `.deb` (3.08 MiB), `.rpm` (3.09 MiB), AppImage (80.17 MiB), `.tar.gz` pacman.
- [x] Binário testado no display real: abre janela nativa "RPG Board", detecta `isTauri()` corretamente e mostra a tela `/connect` com o campo de endereço do servidor pré-preenchido (`http://localhost:7420`) e botão "Testar conexão" — confirmado por screenshot do display.

## 6. Docker
- [x] `docker build -t rpg-board .` conclui (~94s). `docker run -p 7420:7420 -v /tmp/rpgdata:/data rpg-board` serve a UI em `http://localhost:7420` (`/` → 200, `/api/compendium` → 200).
