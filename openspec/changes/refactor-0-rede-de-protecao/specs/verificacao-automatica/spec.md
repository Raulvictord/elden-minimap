## ADDED Requirements

### Requirement: Build, formatação e lints limpos
O projeto SHALL compilar com `cargo build --release` sem avisos, passar em `cargo fmt --check`
e passar em `cargo clippy --release` sem avisos.

#### Scenario: Conferência antes de entregar uma mudança
- **WHEN** os três comandos são rodados na raiz do repositório
- **THEN** nenhum deles emite aviso ou diferença

### Requirement: Invariantes cobrados pelo compilador
O `Cargo.toml` SHALL configurar lints que recusem `unwrap` fora de testes e blocos `unsafe`
sem comentário `SAFETY`.

#### Scenario: `unwrap` novo em código do mod
- **WHEN** alguém adiciona `.unwrap()` fora de `#[cfg(test)]`
- **THEN** `cargo clippy` acusa a linha

### Requirement: Testes da lógica pura
O projeto SHALL ter testes unitários, rodados com `cargo test` sem o jogo aberto, para a lógica
que não depende de memória do jogo: leitura e gravação do ini, navegação dos painéis,
conversões de coordenadas do mapa, leitores de formatos de arquivo e classificação de ícones.

#### Scenario: Ini gravado e relido
- **WHEN** um `Config` com valores diferentes do padrão é gravado e lido de volta
- **THEN** o `Config` lido é igual ao gravado

#### Scenario: Coordenadas do mapa do jogo
- **WHEN** uma posição passa por `from_game_map` e depois por `map_pixel`
- **THEN** o resultado corresponde ao ponto original do mapa (com o eixo Y invertido)

#### Scenario: Dados truncados num leitor
- **WHEN** `Reader`, `read_binder` ou `decode_lossless2` recebem dados mais curtos que o esperado
- **THEN** devolvem erro (ou `None`) sem entrar em pânico
