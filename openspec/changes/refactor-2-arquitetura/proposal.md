## Why

Três arquivos concentram responsabilidades demais: `minimap.rs` (1.440 linhas, um `Minimap`
com cerca de 35 campos misturando desenho, texturas, menu, mouse, rastro e câmera), `game.rs`
(706 linhas com coordenadas, parâmetros, memória crua e Map for Goblins) e `input.rs` (780
linhas e cerca de 20 `static` soltos). Achar onde mexer e entender o que uma mudança afeta
custa caro, e a máquina de estados dos atalhos, a parte mais delicada do mod, não tem como
ser testada porque lê o relógio e estado global diretamente.

## What Changes

- `src/` reorganizado em quatro pastas: `game/`, `input/`, `ui/` e `assets/`, mais os
  módulos compartilhados `pad.rs` (constantes XInput) e `world.rs` (`MapId`, `Location`).
- `Minimap` vira um orquestrador que compõe `MapWindows`, `Trail`, `MenuState` e `View`.
- Os `static` de entrada ficam agrupados por assunto (mouse, cursor, controle, atalhos).
- A máquina de estados dos atalhos (`filter_for_game`) passa a receber o instante atual
  como parâmetro e ganha testes.
- `locate` devolve uma struct `Location` no lugar da tupla `(posição, espaço, mapa)`.
- Constantes XInput (hoje repetidas em 4 arquivos) e cores (em 2) definidas uma vez.

O jogador não vê diferença: o comportamento do mod é o mesmo. As regras dos atalhos do
controle, hoje só descritas no `CLAUDE.md`, ficam registradas como requisitos e testes.

## Capabilities

### New Capabilities
- `atalhos-do-controle`: o que o jogo e o mod recebem do controle (segurar, toque curto,
  combinações, direcional com o radar aberto, entrada com o menu aberto).

### Modified Capabilities

Nenhuma.

## Impact

- Todos os arquivos de `src/` mudam de lugar ou são divididos; `lib.rs` atualiza os `mod`.
- `CLAUDE.md`: tabela de arquivos.
- Nenhuma dependência nova, nenhuma mudança no ini.
- Depende de `refactor-0` (testes) e `refactor-1` (trampolins tipados já em `input.rs`).
