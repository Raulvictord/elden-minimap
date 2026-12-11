## Why

A refatoração completa (changes `refactor-1` a `refactor-4`) vai mover e reescrever quase todo
o código, e hoje nada avisa quando algo quebra: não há testes, um pânico fecha o jogo sem
deixar rastro no `minimap.log`, e erros do carregador de tiles são descartados. Esta change
cria a rede de proteção antes de mexer em comportamento.

## What Changes

- Um commit só de `cargo fmt` (hoje há 50 trechos fora do padrão) e outro corrigindo os 10
  avisos do `cargo clippy`.
- Tabela `[lints]` no `Cargo.toml` para o compilador cobrar os invariantes do projeto
  (`clippy::unwrap_used`, `clippy::undocumented_unsafe_blocks`).
- Gancho de pânico que grava mensagem e arquivo:linha no `minimap.log` antes do aborto.
- Log criado antes de qualquer outra coisa em `init`, com o tempo decorrido em cada linha.
- Erros hoje descartados passam a ir para o log: carregador de tiles, envio de textura,
  PNGs embutidos, chaves inválidas do ini.
- Testes unitários da lógica pura, descrevendo o comportamento atual.

O jogador não vê diferença: nenhum comportamento do mod muda.

## Capabilities

### New Capabilities
- `diagnostico`: o que o mod registra no `minimap.log` (pânicos, início, falhas).
- `verificacao-automatica`: o que `cargo build`, `cargo clippy`, `cargo fmt` e `cargo test`
  garantem sem abrir o jogo.

### Modified Capabilities

Nenhuma.

## Impact

- Todos os arquivos de `src/` (formatação); `src/log.rs` e `src/lib.rs` (log e pânico);
  `src/maptiles.rs`, `src/minimap.rs`, `src/config.rs` (erros registrados).
- `Cargo.toml` (`[lints]`).
- `CLAUDE.md`: a frase "Não há testes automáticos" deixa de valer.
- Nenhuma dependência nova.
