## Context

Duas threads importam aqui. A task do jogo (`game::update`, em `FrameBegin`) roda dentro do
frame do jogo: tudo o que ela gasta sai do tempo de frame do Elden Ring. A thread de desenho
(hudhook, no `Present`) também está no caminho do frame. Não há medições ainda; os itens
abaixo saem da leitura do código, e a primeira tarefa é medir.

O hudhook vaza o buffer de cada envio de textura de propósito (o código dele comenta que o
vazamento é necessário), então a regra de enviar poucas texturas continua valendo.

## Goals / Non-Goals

**Goals:**
- Custo da task do jogo por frame independente do número de marcadores do mapa.
- Nenhuma cópia de vetores entre as threads.
- Nenhuma chamada ao Windows por frame que só serve com o menu aberto.

**Non-Goals:**
- Otimizar o desenho do ImGui (72 fatias do disco, rastro): é barato e não aparece como
  problema.
- Corrigir o vazamento do hudhook.
- Mudar o que o minimapa mostra.

## Decisions

**`Mutex<Option<Arc<Snapshot>>>` em vez de clonar.** A task monta o snapshot fora do mutex e
troca o `Arc`; o desenho clona o `Arc` (um incremento atômico). Alternativa: crate `arc-swap`,
sem mutex; descartada por ser dependência nova para um ganho que não se mede aqui.

**Snapshot em duas partes.** `Snapshot { frame: FrameState, markers: Arc<Markers> }`.
`FrameState` é `Copy` e refeito todo frame. `Markers` (graças, pontos, sinalizadores) é refeito
quando: passaram 250 ms, ou mudou mapa ou espaço, ou o alcance pedido pelo desenho mudou, ou
o jogador andou mais que uma fração do alcance. Entre recálculos o `Arc` anterior é reusado.
Parceiros de co-op ficam em `FrameState`: são poucos e se movem.

**250 ms como intervalo inicial.** Um item pego some do minimapa em até um quarto de segundo.
É constante nomeada; se no jogo parecer lento, baixa-se.

**Agrupar linhas na carga.** `POINTS` e `GRACES` viram mapas `(MapId, espaço) -> Vec<linha>`.
O filtro de distância continua linear dentro do grupo. Grade espacial por célula de 256 m fica
como passo seguinte só se a medição mostrar necessidade.

**Alcance pedido pelo desenho.** Hoje é o atômico global `MARKER_RANGE`. Continua atômico (é
a forma correta de o desenho falar com a task), mas passa a ficar junto do snapshot em
`game/mod.rs`, com o recálculo imediato quando muda.

**Tiles de nível menor: investigar antes de prometer.** O arquivo de máscaras usa
`id = nível*10000 + x*100 + y` e o código descarta `id >= 10000`; `index_tiles` só aceita
`"L0"`. Isso indica que o jogo tem níveis reduzidos do mapa. A confirmar no jogo: quais níveis
existem, o tamanho da grade de cada um, e se a célula (i, j) do nível n cobre as células do
nível 0 de forma alinhada. Se confirmar, `Wide` usa o nível de 2 m/px e `Whole` o de 8 m/px
(ou o mais próximo), e `downscale` sai. Se não confirmar, fica como está.

## Risks / Trade-offs

- [Marcadores com atraso de até 250 ms] → constante ajustável; mapa, espaço e alcance
  recalculam na hora.
- [Snapshot dividido aumentar a complexidade] → `Markers` é imutável depois de publicado; o
  desenho só lê.
- [`feed_gamepad` não ser sobra] → remover num commit isolado e testar o menu com controle
  logo depois; reverter é um `git revert`.
- [Níveis de tile não alinharem] → a investigação é tarefa separada, com critério de parada.

## Open Questions

- Quais níveis de tile existem em `71_maptile.tpfbhd` e como é a grade de cada um? Responder
  com um levantamento no log (nomes distintos de nível e faixa de x/y) antes de implementar.
