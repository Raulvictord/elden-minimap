## Why

Com `panic = "abort"` e código rodando dentro do processo do jogo, um índice fora do limite ou
um ponteiro errado fecha o Elden Ring. Hoje há pontos assim em dados que o mod não controla:
arquivos do jogo (que outros mods trocam), memória do jogo lida por offsets fixos e dados
vindos da DLL do Map for Goblins.

## What Changes

- Leitores de arquivo (`archive`, `formats`, `maptiles`, `mfg`) sem indexação direta e com
  teto nas alocações cujo tamanho vem do arquivo.
- Sinalizadores do mapa (`game.rs::placed_beacons`) lidos com leitura segura de memória: um
  offset errado vira "nenhum sinalizador", não violação de acesso.
- `minimap.ini` gravado em arquivo temporário e renomeado, para uma queda no meio da gravação
  não truncar as opções.
- Ganchos de entrada com trampolim tipado no lugar de `AtomicUsize` + `transmute` em cada
  chamada; remoção do gancho `SetCooperativeLevel`, que só escreve no log.
- Workflow de release: permissão de escrita só no passo que publica, toolchain fixado,
  actions fixadas por SHA, `cargo audit`.

O jogador não vê diferença em uso normal; a diferença aparece quando algo está errado (o
recurso afetado some em vez de o jogo fechar).

## Capabilities

### New Capabilities
- `robustez-de-dados`: como o mod reage a dados inválidos de arquivos, da memória do jogo e
  de outras DLLs.
- `configuracao-ini`: garantias de gravação do `minimap.ini`.
- `pipeline-de-release`: garantias do workflow que compila e publica o zip.

### Modified Capabilities

Nenhuma.

## Impact

- `src/archive.rs`, `src/formats.rs`, `src/reader.rs`, `src/maptiles.rs`, `src/mfg.rs`,
  `src/game.rs` (sinalizadores), `src/config.rs` (gravação), `src/input.rs` (trampolins).
- `Cargo.toml`: features extras do crate `windows` para a leitura segura de memória.
- `.github/workflows/release.yml`, novo `rust-toolchain.toml`.
- Depende de `refactor-0-rede-de-protecao` (testes dos leitores e log de erros).
