## 1. Leitores de arquivo

- [ ] 1.1 Criar o branch `refactor/1-seguranca` a partir da main já com a `refactor-0`
- [ ] 1.2 `archive.rs`: conferir as faixas AES contra o tamanho lido; somas com `checked_add` em `read_raw` e `read_at`
- [ ] 1.3 `maptiles.rs::decode_tile`: trocar `dds.0[0x94..]` e `dds.0[0x80..]` por leituras conferidas
- [ ] 1.4 `formats.rs::decompress_dcx`: teto para `raw_len`
- [ ] 1.5 `reader.rs`: `checked_add` em `bytes`; teste para `at + len` estourando
- [ ] 1.6 Testes com dados truncados e com tamanhos absurdos para cada leitor

## 2. Map for Goblins

- [ ] 2.1 `decode_lossless2`: recusar dimensões acima do teto antes de alocar
- [ ] 2.2 Limitar a descompactação zlib (`take`) ao tamanho esperado
- [ ] 2.3 Testes: ícone enorme, zlib maior que o declarado

## 3. Sinalizadores

- [ ] 3.1 Ligar no crate `windows` as features de `ReadProcessMemory` e `GetCurrentProcess`
- [ ] 3.2 Função `read_checked<T>(endereço) -> Option<T>` e usar em `follow` e na leitura dos slots
- [ ] 3.3 Corrigir o comentário dos offsets (cita a versão 1.17.1; valem para a 2.7.2)

## 4. Ini

- [ ] 4.1 `Config::save`: gravar em `minimap.ini.tmp` e renomear
- [ ] 4.2 Teste: gravação com sucesso não deixa `.tmp`; falha no rename mantém o arquivo antigo

## 5. Ganchos de entrada

- [ ] 5.1 Tipo `Trampoline<F>` com `set` e `get() -> Option<F>`
- [ ] 5.2 Trocar `ORIG_*` por `Trampoline` em DirectInput, cursor e XInput; cada desvio devolve o valor neutro sem trampolim
- [ ] 5.3 Remover o gancho `SetCooperativeLevel` (ou pôr atrás de `debug_input`, conforme decisão do dono)
- [ ] 5.4 Cache de tipo de dispositivo (`DEVICE_TYPES`): limitar o tamanho e reconsultar quando o tamanho do estado não bater com o tipo guardado

## 6. Release

- [ ] 6.1 `rust-toolchain.toml` com a versão estável atual
- [ ] 6.2 `release.yml`: job `build` (`contents: read`) e job `release` (`contents: write`, só em tags)
- [ ] 6.3 Fixar `actions/checkout` e `actions/upload-artifact` por SHA
- [ ] 6.4 Passo `cargo audit` e `audit.toml` com o RUSTSEC do `rsa` ignorado e justificado
- [ ] 6.5 Rodar o workflow à mão (`workflow_dispatch`) e conferir o zip e o `SHA256SUMS.txt`

## 7. Fechamento

- [ ] 7.1 `cargo build --release`, `cargo clippy --release`, `cargo test` limpos
- [ ] 7.2 Teste no jogo pelo dono: sinalizadores (colocar, remover, trocar de mapa), ícones do Map for Goblins, mouse e controle no menu, toque curto em L3/R3, salvar opções e reabrir o jogo
