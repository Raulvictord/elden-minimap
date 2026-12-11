## Why

O mod faz por frame trabalho que não precisa ser por frame, parte dele na thread principal do
jogo:

- A task do jogo percorre todas as linhas de `WorldMapPointParam` e consulta flags de evento
  a cada frame. Com o Map for Goblins são milhares de linhas.
- O `Snapshot` (com os vetores de graças, pontos, sinalizadores e parceiros) é clonado duas
  vezes por frame na thread de desenho, a primeira com o mutex `LATEST` preso, o que pode
  fazer a thread do jogo esperar.
- O cursor do Windows é consultado todo frame mesmo com o menu fechado.
- Abrir o radar com zoom aberto decodifica os 1.681 tiles do mapa em resolução cheia para
  depois reduzir cada um 8 vezes.

## What Changes

- `Snapshot` publicado como `Arc`: a thread de desenho pega uma referência, sem copiar.
- `Snapshot` dividido em parte rápida (posição, câmera, fade, HUD: todo frame) e marcadores
  (graças, pontos, sinalizadores: recalculados algumas vezes por segundo, ou na hora quando
  mudam mapa, espaço ou alcance).
- Linhas de pontos e graças agrupadas por mapa e espaço na carga, para o filtro por frame não
  percorrer tudo.
- Cursor consultado só com o menu aberto.
- Remoção de `feed_gamepad` e das flags de navegação do ImGui, se o teste no jogo confirmar
  que são sobras (a janela do menu usa `NO_NAV` e a navegação é do `Nav`).
- Investigação dos tiles de nível menor do jogo (L1 em diante) para as janelas `Wide` e
  `Whole`; implementação só se existirem e alinharem com o nível 0.

Mudança visível ao jogador: um marcador pode levar até cerca de 250 ms para aparecer ou sumir
depois de o estado do jogo mudar (hoje é no frame seguinte). O radar com zoom aberto deve
abrir mais rápido se a investigação dos tiles der certo.

## Capabilities

### New Capabilities
- `snapshot-do-jogo`: como o estado do jogo chega à thread de desenho e com que frequência
  cada parte é atualizada.
- `janelas-do-mapa`: quando as texturas do mapa são carregadas e enviadas.

### Modified Capabilities

Nenhuma.

## Impact

- `src/game/` (snapshot, marcadores), `src/ui/` (consumo do snapshot, menu), `src/input/`
  (cursor), `src/assets/maptiles.rs` (níveis de tile, se confirmado).
- Nenhuma dependência nova; nenhuma mudança no ini.
- Depende de `refactor-2-arquitetura` (caminhos de arquivo e `MapWindows`).
