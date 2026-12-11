## ADDED Requirements

### Requirement: Permissão mínima no workflow
O workflow de release SHALL conceder `contents: write` apenas ao job que publica a release, e
esse job SHALL rodar apenas para tags `v*`.

#### Scenario: Execução manual
- **WHEN** o workflow é disparado por `workflow_dispatch`
- **THEN** o zip é gerado como artefato por um job com permissão só de leitura

### Requirement: Build reproduzível
O repositório SHALL fixar a versão do toolchain Rust em `rust-toolchain.toml`, o workflow
SHALL compilar com `--locked` e SHALL referenciar actions de terceiros por SHA de commit.

#### Scenario: Nova versão estável do Rust
- **WHEN** sai uma versão estável nova do Rust
- **THEN** o build de uma tag antiga continua usando a versão fixada no repositório

### Requirement: Dependências auditadas
O workflow SHALL rodar `cargo audit` e falhar em avisos não listados como ignorados com
justificativa em `audit.toml`.

#### Scenario: Aviso de segurança novo numa dependência
- **WHEN** uma dependência do `Cargo.lock` recebe um aviso RUSTSEC não ignorado
- **THEN** o job de build falha antes de empacotar
