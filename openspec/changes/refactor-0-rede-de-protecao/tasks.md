## 1. Formatação e avisos

- [ ] 1.1 Criar o branch `refactor/0-rede-de-protecao`
- [ ] 1.2 Rodar `cargo fmt` e commitar sozinho (sem nenhuma outra mudança no commit)
- [ ] 1.3 Corrigir os 10 avisos do `cargo clippy --release` (`collapsible_if`, `type_complexity`, `chunks_exact` etc.)
- [ ] 1.4 Remover sobras triviais: `window_slot` (só chama `kind.index()`), `let _ = position` em `input::install`, linhas em branco duplicadas

## 2. Lints no Cargo.toml

- [ ] 2.1 Adicionar `[lints.clippy]` com `unwrap_used = "deny"` e `undocumented_unsafe_blocks = "warn"`
- [ ] 2.2 Trocar os `lock().unwrap()` por uma função auxiliar que não entra em pânico (com `panic = "abort"` o mutex nunca fica envenenado)
- [ ] 2.3 Comentar com `SAFETY` os blocos `unsafe` que ainda não têm (a maioria em `input.rs`)

## 3. Log e pânico

- [ ] 3.1 Em `lib.rs::init`, criar o log antes de `supported_game()` e de registrar a task
- [ ] 3.2 Prefixar cada linha do log com o tempo decorrido desde o carregamento
- [ ] 3.3 Instalar `std::panic::set_hook` gravando mensagem e local no log
- [ ] 3.4 Registrar no log a falha de `CSTaskImp::wait_for_instance` e de `current_exe`
- [ ] 3.5 Registrar o erro de `maptiles::serve` em vez de descartar
- [ ] 3.6 Registrar falhas de `load_png`, `load_texture` / `replace_texture` (uma vez por tipo, não por frame)
- [ ] 3.7 Registrar chaves do ini com valor inválido ou nome desconhecido

## 4. Testes do comportamento atual

- [ ] 4.1 Confirmar que `cargo test` roda com o crate sendo `cdylib` (se não ligar, acrescentar `rlib` ao `crate-type`)
- [ ] 4.2 `config`: gravar e reler; valores fora do limite são limitados; `set_pad_combo`, `set_key`, `pad_combo_name`
- [ ] 4.3 `panel`: `Nav::step` (mover, repetir ao segurar, pular títulos), `Setting::adjust` nos limites
- [ ] 4.4 `maptiles`: `map_pixel` / `from_game_map`, `attribute`, `index_tiles` com nomes válidos e inválidos, `downscale`
- [ ] 4.5 `reader` / `formats`: leituras fora do fim, `read_binder` com cabeçalho inválido
- [ ] 4.6 `mfg`: `decode_lossless2` nos formatos 3 e 5 e com dados truncados
- [ ] 4.7 `game`: `point_kind`; `locate` para blocos do mundo aberto (escalas 0, 1 e 2)

## 5. Fechamento

- [ ] 5.1 `cargo build --release`, `cargo clippy --release`, `cargo fmt --check` e `cargo test` limpos
- [ ] 5.2 Atualizar o `CLAUDE.md` (seção "Compilar e testar": existem testes da lógica pura)
- [ ] 5.3 Teste no jogo pelo dono: minimapa, radar, menu, toque curto em L3/R3, mouse no menu; conferir que o `minimap.log` tem tempos e nenhum erro novo
