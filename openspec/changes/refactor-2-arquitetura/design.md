## Context

O código funciona e cada detalhe de `input.rs` corrigiu um problema real visto no jogo. O
risco desta change é quebrar entrada ao mover código, e entrada só se valida jogando. Por
isso a regra é mover sem reescrever, um submódulo por commit.

## Goals / Non-Goals

**Goals:**
- Cada arquivo com um assunto só e menos de umas 400 linhas.
- Estado da thread de desenho agrupado por função, não num struct único.
- Atalhos do controle testáveis sem o jogo.

**Non-Goals:**
- Mudar comportamento, desempenho ou o formato do ini (`refactor-3` e `refactor-4`).
- Unificar a definição das opções (`refactor-4`).
- Trocar os `static` de entrada por injeção de dependência: os ganchos são funções
  `extern "system"` chamadas pelo jogo e precisam de estado global.

## Decisions

**Árvore alvo:**

```
src/
  lib.rs            DllMain, versão do jogo, inicialização
  log.rs  config.rs
  pad.rs            máscaras XInput com nome (UP, A, L3...) e a tabela de nomes do ini
  world.rs          MapId, Location, Space
  game/
    mod.rs          Snapshot, update, LATEST
    coords.rs       locate, conversões de masmorra para o mapa
    markers.rs      graças, pontos do mapa, point_kind
    beacons.rs      offsets e leitura dos sinalizadores
    mfg.rs          API do Map for Goblins
  input/
    mod.rs          API pública para a ui (suprimir, ler controle, ler mouse)
    hooks.rs        Trampoline, criação dos ganchos, install
    dinput.rs       ganchos e layouts do DirectInput
    xinput.rs       gancho do XInput, capturas por índice
    cursor.rs       SetCursorPos, ClipCursor, poll_cursor
    combos.rs       máquina de estados dos atalhos (pura)
  ui/
    mod.rs          Minimap: ImguiRenderLoop, atalhos de teclado, visibilidade
    view.rs         View: centro, raio, escala, base da câmera, projeção mundo -> tela
    draw.rs         mapa, rastro, marcadores, sinalizadores, co-op, seta, moldura
    map_windows.rs  MapWindows: pedidos ao carregador, texturas, escolha da janela
    trail.rs        Trail
    menu.rs         MenuState: janela de opções, mouse e teclado no menu
    panel.rs        Setting, Nav, Panel
    theme.rs        cores e desenho de texto com sombra
  assets/
    reader.rs  archive.rs  formats.rs  maptiles.rs  keys/
```

**`View` substitui os parâmetros repetidos.** Hoje cada `draw_*` recebe `center, radius, s`,
recalcula `pixels_per_meter` e repete a conta de projeção. `View` é montada uma vez por frame
com centro, raio, escala, zoom, opacidade e base da câmera, e oferece `project(posição)` e
`clamp_to_rim(offset, borda)`. `active_zoom` e `active_opacity` deixam de ser campos mutáveis
do `Minimap`.

**`combos.rs` puro.** `Combos::filter(index, botões, now) -> botões para o jogo` com o estado
num struct; o `static` com mutex fica em `xinput.rs` e só chama. Alternativa descartada:
abstrair o relógio com um trait, mais código para o mesmo resultado.

**`MapId` sai de `maptiles.rs` para `world.rs`.** É conceito do jogo usado por todos os
módulos; hoje `game.rs` depende de `maptiles.rs` só por isso.

**Ordem dos commits (do menos para o mais arriscado):** `pad.rs` e `theme.rs`; `world.rs`;
`assets/`; `game/`; `ui/` (trail, map_windows, view, draw, menu, nesta ordem); `input/` por
último, um submódulo por commit, com teste no jogo depois de `input/`.

## Risks / Trade-offs

- [Mover `input.rs` quebrar um detalhe de entrada] → mover sem alterar lógica, commits
  pequenos, testes de `combos.rs` escritos antes de mover, teste no jogo com o checklist
  completo de entrada.
- [Diffs grandes difíceis de revisar] → commits de "só mover" separados de commits que mudam
  assinatura (`Location`, `View`).
- [Comparar com o projeto original fica mais difícil] → `assets/` mantém os mesmos nomes de
  arquivo e conteúdo, só muda de pasta.
