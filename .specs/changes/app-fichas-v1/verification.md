# Verification: app-fichas-v1

Rodar na raiz `/home/rwp/code/rpg_board_ui`:

## 1. Lint/format Rust
- [ ] `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` sem erros.

## 2. `cargo test --workspace`
Casos obrigatórios:

### rules
- [ ] (a) Bárbaro 3, For 16/Des 14/Con 16, sem armadura → CA 15; com Escudo → 17; PV (fixo) 35; recurso `barbaro.furia` máx 3; prof +2
- [ ] (b) Guerreiro 1 com Cota de Malha + Escudo + talento Defesa → CA 19
- [ ] (c) Monge 1, Des 16/Sab 16 → CA 16; com Escudo → 15
- [ ] (d) Mago 3/Clérigo 2 → espaços [4,3,2]; Paladino 3/Feiticeiro 1 → nível de conjurador 3 → [4,2]; Bruxo 2/Feiticeiro 3 → Pacto 2 espaços de 1º + espaços [4,2]
- [ ] (e) Exaustão 3 → `d20_bonus −6`, deslocamento Humano 90 → 45 dm
- [ ] (f) Envenenado + vantagem → `attack` Normal
- [ ] (g) Fúria ativa + 10 Cortante + 3 PV temporários → perde 3 temporários e 2 PV
- [ ] (h) dano 25 com concentração → CD 12; dano 70 → CD 30
- [ ] (i) salvaguarda contra morte com 20 natural → PV 1, contadores zerados
- [ ] (j) Descanso Longo zera espaços, recupera todos os Dados de Vida, Exaustão −1; Descanso Curto devolve 1 Fúria
- [ ] (k) expr `max(1, @abl.car.mod)` com Car 8 → 1; `@scale.ladino.ataque-furtivo` no nível 5 → 3d6; crítico em `2d6+3` → 4 dados + 3; `4d6kh3` → 3 mantidos e 1 em `dropped`
- [ ] (o) Bênção ativa → `attack` exibe `"+1d4 (Bênção)"` e a rolagem de ataque tem um termo `1d4` extra; o bônus estático não muda
- [ ] (l) For 15 Médio → capacidade 105.000 g
- [ ] (m) compra por pontos `[15,15,15,8,8,8]` válida; `[15,15,15,15,8,8]` erro
- [ ] (n) multiclasse Guerreiro→Mago com Int 12 → erro

### content
- [ ] `validate()` vazio
- [ ] contagens: spells 390 (34/64/63/51/41/48/34/21/18/16 por círculo), feats 75, classes 12, subclasses 48, backgrounds 16, species 10, conditions 15, armas 38, armaduras + escudo 15
- [ ] amostras: Bola de Fogo = 3º, Evocação, `damage 8d6 igneo`, `per_slot 1d6`, `save des`; Acudir os Moribundos = truque, Necromancia, classes clerigo+druida, `range.dm 45`; Bárbaro nível 3 → `furias` "3", `dano-da-furia` "+2"

### server
- [ ] register/login/me
- [ ] username duplicado → 409
- [ ] criar personagem válido → 201 e `hp_current == hp_max`
- [ ] build inválido → 422 com `issues`
- [ ] GM cria mesa, jogador entra pelo código, vincula o personagem
- [ ] segundo jogador `GET` o personagem → só `summary`
- [ ] segundo jogador `Damage` no personagem → 403; `Heal` com `source_character_id` próprio → 200
- [ ] WS do dono recebe `{"type":"character"}` após `Damage` feito pelo GM
- [ ] `PUT build` com version antiga → 409
- [ ] combate: `AddCreature` lobo ×2 → nomes "Lobo 1/2"; jogador vê `status` e não vê `hp`
- [ ] `Next` decrementa `rounds` de uma condição de 1 → removida

## 3. Web
- [ ] `cd apps/web && npm ci && npm run check && npm test && npm run build` sem erros; `build/index.html` existe.

## 4. E2E manual
- [ ] `RPG_DB=/tmp/e2e.db cargo run -p rpg_server` + duas janelas (mestre/jogador), fluxo completo de criação, dano, condição, iniciativa, descanso — ver plan.md para o roteiro.

## 5. Desktop (se libs disponíveis)
- [x] `apps/desktop` criado (Tauri 2, `tauri.conf.json`, ícones gerados via `tauri icon`).
- [ ] **BLOQUEADO**: `cargo check` em `apps/desktop/src-tauri` falha (`glib-2.0` não encontrado via pkg-config) — faltam `libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev librsvg2-dev libayatana-appindicator3-dev build-essential libssl-dev` no Linux local; instalação requer `sudo`, que o agente não executa. `npm --prefix apps/desktop run tauri build` gera `.deb`/AppImage depois que essas libs forem instaladas pelo usuário; validar o cliente pelo navegador (`apps/web`) enquanto isso.

## 6. Docker
- [ ] `docker build -t rpg-board .` conclui; `docker run -p 7420:7420 -v /tmp/rpgdata:/data rpg-board` serve a UI em `http://localhost:7420`.
