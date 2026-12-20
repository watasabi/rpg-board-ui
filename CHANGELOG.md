# Changelog

Todas as mudanças notáveis neste projeto serão documentadas neste arquivo.

O formato é baseado no [Keep a Changelog](https://keepachangelog.com/pt-BR/1.0.0/), e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Added
- App de fichas D&D 2024 (pt-BR) v1 — servidor Rust (axum + SQLite + WebSocket), cliente SvelteKit (web e desktop via Tauri 2):
  - `rpg_rules`: motor de regras puro (atributos, CA, PV, perícias, conjuração, recursos, ataques, dano, descansos, rolagens, validação de build).
  - Compêndio PHB 2024 pt-BR estruturado em JSON: 12 classes (48 subclasses), 391 magias, 75 talentos, 15 condições, 10 espécies, 16 antecedentes, 176 itens, 9 criaturas, glossário e idiomas.
  - Servidor: autenticação usuário/senha, personagens (criação assistida com prévia ao vivo, edição, inventário), campanhas/mesas com convite por código, chat com rolagens, rastreador de combate, WebSocket para atualização em tempo real entre Mestre e Jogadores.
  - Cliente web: wizard de criação de personagem, ficha completa (ações, magias, inventário, características, perícias, efeitos), mesa do Mestre e do Jogador, compêndio navegável, tooltips aninhados estilo BG3.
  - App desktop (Tauri 2): mesma UI web, conecta a um servidor remoto configurável.
  - `Dockerfile` multi-stage para implantação do servidor.

- App desktop com servidor embutido: cria personagens e mesas sem conta nem configuração; **Abrir sala** aceita jogadores da LAN/VPN e **Conectar** entra na mesa de outra pessoa.
- Painel **Histórico** na mesa, abaixo do chat, com dano, cura e condições de cada personagem e horário; chat e histórico rolam até a mensagem nova e permitem carregar as anteriores.
- Botão **Levar personagem para esta mesa**: no app conectado à sala de outra pessoa, leva um personagem deste PC com inventário, dinheiro, diário, PV e recursos gastos. As duas fichas ficam ligadas: vale a que mudou por último, e o app pergunta se as duas mudaram.
- Tela inicial com gestão: editar, subir de nível e excluir personagens; o Mestre exclui a mesa e o jogador pode sair dela.
- Idiomas: escolha de dois além do Comum na criação (regras de 2024), e a ficha reúne também os de classe e talento, que eram descartados.
- Aba **Sobre** na ficha: aparência, alinhamento, espécie, antecedente, idiomas, ferramentas e maestrias escolhidos na criação.

### Fixed
- Editar personagem travava em "Carregando ficha…". A edição agora cobre todas as classes de um multiclasse, e a ficha avisa quais escolhas faltam (magias, idiomas, invocações…) com atalho para completar.
- App desktop sem servidor configurado mostrava `Unexpected token '<'` nas abas.
- Endereço de servidor digitado sem `http://` era aceito e quebrava as chamadas.
- Lista de personagens vazia após o login e desatualizada após criar um personagem.
- Ficha vinculada, desvinculada ou excluída só aparecia para a mesa depois de recarregar a tela.
- Jogador não tinha o botão de rolar a própria iniciativa, e o Mestre via controles de NPC nos personagens em combate.
- Ações simultâneas na mesa podiam falhar com "erro interno" e se perder.
- Dano, cura e condições não atualizavam ao vivo a ficha aberta nas telas dos outros participantes.
- Texto da barra de PV aparecia cortado.
- Bruxo não conseguia escolher magias na criação nem ao subir de nível (círculo máximo aparecia como 0).
- Artífice só oferecia 9 das 82 magias da sua lista, e nenhum truque.
- Invocações Místicas do Bruxo seguem a quantidade e o nível mínimo das regras de 2024 (antes, sempre uma), e as novas aparecem ao subir de nível.
- Bárbaro e Guerreiro não podiam escolher maestrias em arma.
- Campo de mensagem do chat vazava para fora do painel.

### Removed
- Template Python/Databricks (UV workspace, Ruff, estrutura de notebooks/queries/models) — substituído pelo workspace Rust + SvelteKit acima.
