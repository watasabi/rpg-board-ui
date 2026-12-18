<a name="readme-top"></a>

<div align="center">
  <img src="docs/assets/banner.svg" alt="RPG Board" width="100%">
  <p align="center">
    <br />
    <img src="https://img.shields.io/badge/Rust-2024-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/SvelteKit-5-FF3E00?style=for-the-badge&logo=svelte&logoColor=white" alt="SvelteKit">
    <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white" alt="Tauri">
    <img src="https://img.shields.io/badge/d20-nat 20-c9a45c?style=for-the-badge" alt="d20">
    <img src="https://img.shields.io/badge/Status-Development-yellow?style=for-the-badge" alt="Status">
  </p>
</div>

<details>
  <summary>Tabela de Conteúdos</summary>
  <ol>
    <li><a href="#sobre-o-projeto">Sobre o Projeto</a></li>
    <li><a href="#capturas-de-tela">Capturas de Tela</a></li>
    <li><a href="#organizacao-e-estrutura">Organização e Estrutura</a></li>
    <li><a href="#como-tudo-conversa">Como Tudo Conversa</a></li>
    <li><a href="#rodando-o-servidor">Rodando o Servidor</a></li>
    <li><a href="#conectando-pelo-navegador">Conectando pelo Navegador</a></li>
    <li><a href="#app-desktop">App Desktop</a></li>
    <li><a href="#como-jogar-em-lanvpn-passo-a-passo">Como Jogar em LAN/VPN (passo a passo)</a></li>
    <li><a href="#convencao-de-commits">Convenção de Commits</a></li>
    <li><a href="#autor">Autor</a></li>
  </ol>
</details>

---

<a name="sobre-o-projeto"></a>

## Sobre o Projeto

`rpg-board-ui` é um app de fichas para mesas de **D&D 5e (regras 2024, tradução pt-BR)**, com três pilares:

<table>
<tr>
<td width="33%" valign="top">

### 📜 Criação Assistida
Wizard que guia classe, origem, atributos, equipamento, magias e detalhes, com validações derivadas das regras — da escolha da raça ao nível 20.

</td>
<td width="33%" valign="top">

### 🎒 Gestão do Kit
Inventário, peso, capacidade de carga, moedas, armas com propriedades e maestria, itens mágicos e sintonia.

</td>
<td width="33%" valign="top">

### ⚔️ Ficha Viva
PV, condições, efeitos ativos, Concentração, espaços de magia, recursos de classe e rastreador de combate — ao vivo, para Mestre e Jogadores ao mesmo tempo.

</td>
</tr>
</table>

O servidor é a única autoridade de regras: calcula todos os derivados e faz todas as rolagens. O cliente (web ou desktop) só renderiza e envia comandos.

O compêndio embutido cobre o **PHB 2024 completo** (13 classes, 87 subclasses, 37 espécies, 218 talentos e 534 magias) mais conteúdo extra de ambientação (Eberron, Ravenloft, Forgotten Realms e uma conversão temática de World of Warcraft — Tauren, Draenei, Worgen, Dracthyr e companhia).

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="capturas-de-tela"></a>

## 📸 Capturas de Tela

<table>
<tr>
<td width="50%">
<p align="center"><b>Criação de personagem</b></p>
<img src="docs/assets/screenshot-wizard.png" alt="Wizard de criação de personagem — seleção de classe" width="100%">
</td>
<td width="50%">
<p align="center"><b>Subir de nível</b></p>
<img src="docs/assets/screenshot-levelup.png" alt="Tela de subir de nível — escolha de subclasse e características novas" width="100%">
</td>
</tr>
<tr>
<td width="50%">
<p align="center"><b>Ficha do personagem</b></p>
<img src="docs/assets/screenshot-sheet.png" alt="Ficha de personagem (Bárbaro Tauren)" width="100%">
</td>
<td width="50%">
<p align="center"><b>Compêndio</b></p>
<img src="docs/assets/screenshot-compendium.png" alt="Entrada do compêndio para a espécie Dracthyr" width="100%">
</td>
</tr>
<tr>
<td colspan="2">
<p align="center"><b>Tela do Mestre — party, combate e chat</b></p>
<img src="docs/assets/screenshot-gm.png" alt="Tela do Mestre: party, rastreador de combate e chat" width="100%">
</td>
</tr>
</table>

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="organizacao-e-estrutura"></a>

## 📂 Organização e Estrutura

```text
.
├── crates/
│   ├── rules/           # rpg_rules — domínio puro: tipos, ficha, motor de derivados, efeitos, dados, ações
│   ├── content/          # rpg_content — carrega content/ embutido, valida referências, expõe o Compendium
│   ├── content-tool/      # content-tool (bin) — normalização de texto do PDF + extratores de conteúdo
│   └── server/           # rpg_server (bin rpg-board-server) — axum, sqlx (SQLite), auth, REST, WebSocket
├── content/              # JSON versionado com o conteúdo do livro (fonte de verdade das regras no app)
├── apps/
│   ├── web/              # SvelteKit 2 + Svelte 5 + TS, adapter-static (SPA)
│   └── desktop/           # Tauri 2 — app desktop: mesma UI web + servidor embutido
├── dist/windows/          # instaladores Windows prontos (ver "App Desktop")
├── docs/                 # regras resumidas do PHB 2024 pt-BR e documentos de domínio
├── .specs/changes/        # changes rastreadas (skill proj-specs-changes)
└── data/raw/              # dados brutos não versionados (fonte do PDF, etc.)
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="como-tudo-conversa"></a>

## 🎲 Como Tudo Conversa

O servidor é a única fonte de verdade; toda rolagem e todo derivado de ficha nasce lá. Os clientes (web e desktop) são só visualizações conectadas por REST + WebSocket, então uma mesa inteira vê a mesma informação em tempo real.

```mermaid
flowchart LR
    subgraph Mestre
        M[App — web ou desktop]
    end
    subgraph Jogadores
        J1[App — web ou desktop]
        J2[App — web ou desktop]
    end
    S((rpg-board-server))
    DB[(SQLite)]

    M <-->|REST + WebSocket| S
    J1 <-->|REST + WebSocket| S
    J2 <-->|REST + WebSocket| S
    S <--> DB
    S -. rolagens, dano, condições, combate .-> M
    S -. rolagens, dano, condições, combate .-> J1
    S -. rolagens, dano, condições, combate .-> J2
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="rodando-o-servidor"></a>

## ⚙️ Rodando o Servidor

Requer Rust (edition 2024) e `cargo`.

```bash
cargo run -p rpg_server
```

Variáveis de ambiente (todas têm padrão):

| Variável | Padrão | Descrição |
|---|---|---|
| `RPG_BIND` | `0.0.0.0:7420` | endereço:porta de escuta |
| `RPG_DB` | `./rpg-board.db` | arquivo SQLite |
| `RPG_WEB_DIR` | `./apps/web/build` | build estático do cliente web servido pelo backend |
| `RPG_ALLOW_REGISTRATION` | `true` | permite autocadastro de contas |
| `RUST_LOG` | `info` | nível de log (`tracing`) |

O servidor cria o banco e roda as migrações automaticamente na subida.

Para produção, deixe o servidor rodando numa máquina sempre ligada (estilo servidor de Minecraft) e acesse pela VPN/LAN:

```bash
docker build -t rpg-board .
docker run -p 7420:7420 -v /caminho/dados:/data rpg-board
```

> 💡 **Jogando em LAN/Radmin VPN?** Passo a passo completo (Mestre e Jogador) na seção
> [Como Jogar em LAN/VPN](#como-jogar-em-lanvpn-passo-a-passo).

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="conectando-pelo-navegador"></a>

## 🌐 Conectando pelo Navegador

Com o servidor de pé, basta abrir `http://<host-do-servidor>:7420` — o próprio backend serve a UI web (SPA) a partir de `RPG_WEB_DIR`.

Para desenvolvimento local do cliente, com hot-reload:

```bash
cd apps/web
npm ci
npm run dev   # proxy de /api para http://localhost:7420
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="app-desktop"></a>

## 🖥️ App Desktop

O app desktop (Tauri 2) traz a UI web e o servidor juntos: abriu, já dá para criar personagens e mesas, sem conta nem configuração. Os dados ficam em `%APPDATA%\dev.rwp.rpgboard\rpg-board.db`.

- **Abrir sala** (tela da mesa ou **Conectar**): libera a porta `7420` para jogadores da sua LAN/VPN até você fechar o app. Antes disso, nada fica exposto na rede.
- **Conectar**: entra na mesa de outra pessoa pelo endereço dela. Lá valem a conta e os personagens daquele servidor; **Voltar para este PC** retorna aos seus.

<a name="baixar-windows"></a>

### ⬇️ Baixar (Windows)

Instaladores prontos, gerados pelo CI (`.github/workflows/windows-desktop.yml`) numa máquina Windows real — nada de cross-compile:

| Arquivo | Formato |
|---|---|
| [`dist/windows/RPG-Board_0.1.0_x64-setup.exe`](dist/windows/RPG-Board_0.1.0_x64-setup.exe) | instalador NSIS |
| [`dist/windows/RPG-Board_0.1.0_x64_en-US.msi`](dist/windows/RPG-Board_0.1.0_x64_en-US.msi) | instalador MSI |

Baixe pelo link acima (botão "Download raw file" na página do GitHub), instale e abra o app.

### Build local (Linux)

Requer as libs do WebKitGTK:

```bash
sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev \
  librsvg2-dev libayatana-appindicator3-dev build-essential libssl-dev

npm --prefix apps/desktop ci
npm --prefix apps/desktop run tauri build
```

### Gerando um novo instalador Windows

Sem máquina Windows à mão, dispare o workflow do GitHub Actions (builda nativo em `windows-latest`):

```bash
gh workflow run windows-desktop.yml
gh run watch --exit-status $(gh run list --workflow=windows-desktop.yml --limit 1 --json databaseId -q '.[0].databaseId')
gh run download --name rpg-board-windows -D dist/windows
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="como-jogar-em-lanvpn-passo-a-passo"></a>

## 🗺️ Como Jogar em LAN/VPN (passo a passo)

Cenário típico de mesa: uma pessoa hospeda o servidor na própria máquina, todo mundo entra
numa VPN tipo **Radmin VPN** (ou Hamachi, Tailscale, ZeroTier — qualquer uma que dê um IP
de LAN virtual) e os demais conectam por esse IP. Ninguém precisa abrir porta no roteador.

#### 🧙 Quem hospeda (Mestre)

1. Instala e abre o **Radmin VPN** (ou similar), cria uma rede e entra nela. Anota o **IP da
   VPN** da sua máquina (ex.: `25.10.20.30`) — aparece na própria janela do Radmin.
2. Abre o app desktop, cria a mesa e clica em **Abrir sala** na tela dela. Se o Windows perguntar
   sobre o firewall, permite.
3. **Copia o código de convite** e o endereço da rede da VPN, que aparecem na mesma tela.
4. Passa pros jogadores: o **endereço** (ex.: `http://25.10.20.30:7420`) e o **código da mesa**.

> Para deixar a mesa disponível com o app fechado, use o servidor dedicado
> ([Rodando o Servidor](#rodando-o-servidor)).

#### 🎲 Quem entra (Jogador)

1. Instala o **Radmin VPN**, entra na mesma rede que o Mestre te passou (ele cria a rede e
   te manda o convite/ID dela pelo próprio Radmin).
2. Baixa e instala o app desktop (seção [⬇️ Baixar (Windows)](#-baixar-windows)
   acima) — ou, se preferir não instalar nada, abre o navegador direto no passo 4.
3. Abre o app → tela **Conectar** → digita `http://<IP-da-VPN-do-Mestre>:7420`
   (ex.: `http://25.10.20.30:7420`) → **Conectar**.
   - Pelo navegador, é o mesmo endereço direto na barra de URL, sem instalar nada.
4. Registra sua conta (ou loga, se já tiver uma nesse servidor) e cria seu personagem
   pelo wizard, ou usa um que já tenha.
5. Na tela inicial, **Entrar com código** → cola o código que o Mestre passou → escolhe
   qual personagem vincular à mesa.
6. Pronto — a partir daqui, dano, condições, PV e o rastreador de combate do Mestre
   aparecem ao vivo na sua ficha, sem precisar recarregar a página.

> ⚠️ Se a conexão falhar: confira se os dois estão na **mesma rede do Radmin** (não só
> "ligados ao Radmin" — precisa ser a mesma sala/rede virtual), se a sala está
> aberta (no servidor dedicado, se o `RPG_BIND` é `0.0.0.0`) e se o firewall do Windows
> de quem hospeda não está bloqueando a porta `7420` na primeira conexão (ele costuma
> perguntar "permitir no firewall?" — aceita).

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="convencao-de-commits"></a>

## 📝 Convenção de Commits

Este projeto segue o padrão **Conventional Commits**. Todas as mensagens de commit devem seguir o formato:

```
<tipo>(<escopo opcional>): <descrição>
```

### Tipos permitidos

| Tipo | Descrição |
|------|-----------|
| `feat` | Nova funcionalidade |
| `fix` | Correção de bug |
| `docs` | Alterações na documentação |
| `style` | Formatação (sem alteração de lógica) |
| `refactor` | Refatoração de código |
| `perf` | Melhoria de performance |
| `test` | Adição ou correção de testes |
| `chore` | Tarefas de manutenção |
| `infra` | Mudanças de infraestrutura |
| `imp` | Melhorias gerais |
| `breaking` | Mudança com quebra de compatibilidade |

### Exemplos

```bash
git commit -m "feat(rules): motor de regras e tipos da ficha"
git commit -m "fix(server): corrige expiração de token"
git commit -m "docs: atualiza README com instruções de deploy"
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<a name="autor"></a>

## 👤 Autor

| Nome | Email |
|------|-------|
| **Rodrigo Watanabe Pisaia** | rodrigo.watanabe0107@gmail.com |

<div align="center">
<img src="docs/assets/d20-icon.svg" alt="d20" width="64">
<br>
<sub>que seus ataques sejam sempre com vantagem</sub>
</div>

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>
