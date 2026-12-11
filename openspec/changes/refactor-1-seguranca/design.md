## Context

Pontos encontrados na leitura do código:

- `archive.rs::read_all` faz `data[start..end]` com faixas lidas do cabeçalho do arquivo.
- `maptiles.rs::decode_tile` faz `dds.0[0x94..]` sem conferir o tamanho.
- `formats.rs::decompress_dcx` aloca `raw_len` bytes, valor de 32 bits lido do arquivo.
- `mfg.rs::decode_lossless2` faz `Vec::with_capacity(width * height * 4)` com dimensões de
  16 bits vindas de outra DLL (até 17 GB) e descompacta zlib sem limite.
- `game.rs::follow` segue ponteiros por offsets fixos e só confere nulo.
- `config.rs::save` usa `std::fs::write` direto no arquivo final.
- `input.rs` guarda cada função original num `AtomicUsize` e faz `transmute` a cada chamada;
  transmutar 0 para ponteiro de função é comportamento indefinido.
- `release.yml` dá `contents: write` ao workflow inteiro e usa `rustup update stable`.

## Goals / Non-Goals

**Goals:**
- Nenhum dado externo (arquivo, memória do jogo, outra DLL) consegue causar pânico ou
  violação de acesso no código do mod.
- Builds de release reproduzíveis e com o mínimo de permissão.

**Non-Goals:**
- Proteger contra um atacante com acesso à máquina: quem troca arquivos do jogo já pode
  carregar qualquer DLL.
- Mudar os offsets dos sinalizadores ou suportar outras versões do jogo.
- Reorganizar módulos (isso é `refactor-2-arquitetura`).

## Decisions

**Leitura segura da memória do jogo com `ReadProcessMemory` no próprio processo.**
Ela devolve erro em vez de falhar quando o endereço não é legível. Alternativas: `VirtualQuery`
antes de cada leitura (mais chamadas e ainda sujeita a corrida) e SEH (`__try`), que o Rust
não tem nativamente. São 4 leituras por atualização dos sinalizadores, custo desprezível.
Vale só para a cadeia de offsets fixos; as estruturas do crate `eldenring` continuam como estão.

**Tetos de tamanho como constantes nomeadas.** Tile descompactado: o tamanho de um DDS
256x256 com folga. Ícone do Map for Goblins: 512x512. Acima disso o item é recusado com erro.

**`Trampoline<F>` genérico** guardando o endereço num `AtomicUsize`, com `get() -> Option<F>`.
O `transmute` fica num lugar só e o zero vira `None`. Os ganchos passam a repassar a chamada
sem tocar em nada quando o trampolim não existe.

**Remover o gancho `SetCooperativeLevel`.** Ele só registra no log como o jogo configura cada
dispositivo; serviu para investigar e hoje é um gancho a mais na vtable. Se o dono preferir
manter o diagnóstico, alternativa é deixá-lo atrás de uma opção `debug_input` no ini.

**Gravação do ini:** escrever `minimap.ini.tmp` e renomear por cima (`std::fs::rename`
substitui no Windows). Se o rename falhar, o erro vai para o log e para a mensagem do menu.

**CI:** separar em dois jobs (`build` com `contents: read`, `release` com `contents: write` e
só em tags), `rust-toolchain.toml` com a versão fixa, actions por SHA de commit.
O `cargo audit` deve acusar o RUSTSEC-2023-0071 no crate `rsa` (canal lateral de tempo com
chave privada). O mod só faz exponenciação com chave pública em dados públicos, então o aviso
é ignorado no `audit.toml` com essa justificativa.

## Risks / Trade-offs

- [`ReadProcessMemory` mais lenta que leitura direta] → só na cadeia dos sinalizadores; medir
  no jogo se necessário, e a `refactor-3` reduz a frequência dessa leitura.
- [Teto de tamanho recusar um arquivo legítimo de outro mod de mapa] → o teto tem folga e a
  recusa vai para o log com o tamanho pedido.
- [Toolchain fixado envelhece] → atualizar a versão é uma linha, feita de propósito.
- [Remover `SetCooperativeLevel` tira informação do log] → reversível; ver a alternativa acima.
