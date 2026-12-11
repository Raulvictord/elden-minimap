## 1. Módulos compartilhados

- [ ] 1.1 Criar o branch `refactor/2-arquitetura`
- [ ] 1.2 `pad.rs`: máscaras XInput com nome e a tabela `PAD_BUTTONS`; trocar os números mágicos em `config.rs`, `minimap.rs`, `panel.rs` e `input.rs`
- [ ] 1.3 `ui/theme.rs`: cores (`PALE_GOLD`, `BRIGHT_GOLD`, `BACKGROUND`, `BLACK`) e texto com sombra, hoje duplicados em `minimap.rs` e `panel.rs`
- [ ] 1.4 `world.rs`: mover `MapId` de `maptiles.rs`; criar `Location { position, space, map }`

## 2. assets/

- [ ] 2.1 Mover `reader.rs`, `archive.rs`, `formats.rs`, `maptiles.rs` e `keys/` para `src/assets/` sem alterar conteúdo
- [ ] 2.2 Ajustar os `include_str!` das chaves e os `use`

## 3. game/

- [ ] 3.1 `game/mod.rs`: `Snapshot`, tipos públicos, `update`, `read`
- [ ] 3.2 `game/coords.rs`: `locate` (devolvendo `Location`), `legacy_conversion`, `conversions`
- [ ] 3.3 `game/markers.rs`: graças, `PointRow`, `visible_points`, `point_kind`; macro para as 8 repetições de `text_idN`
- [ ] 3.4 `game/beacons.rs`: offsets, `MarkerSlot`, `placed_beacons`
- [ ] 3.5 `game/mfg.rs`: mover `mfg.rs` e `mfg_api_points`; `MFG_ICON_COUNT` junto

## 4. ui/

- [ ] 4.1 `ui/trail.rs`: `Trail` com `push(posição, espaço)` e iteração; teste de teleporte e de troca de espaço
- [ ] 4.2 `ui/map_windows.rs`: `MapWindows` com os três vetores de hoje, `request_if_needed`, `upload` e `best_for(zoom)`; teste da decisão de recarregar (margem, fragmentos, troca de mapa)
- [ ] 4.3 `ui/view.rs`: `View` com layout e projeção; remover `active_zoom` / `active_opacity` do `Minimap`
- [ ] 4.4 `ui/draw.rs`: funções `draw_*` recebendo `&View`
- [ ] 4.5 `ui/menu.rs`: `MenuState` (aberto, foco, cursor, mouse do DirectInput, espera de soltura) e `options_window`
- [ ] 4.6 `ui/panel.rs`: mover `panel.rs`
- [ ] 4.7 `ui/mod.rs`: o que sobra do `Minimap` (orquestração e `ImguiRenderLoop`)

## 5. input/

- [ ] 5.1 Escrever os testes dos requisitos de `atalhos-do-controle` contra o `filter_for_game` atual, passando `now` como parâmetro
- [ ] 5.2 `input/combos.rs`: struct `Combos` puro; o `static` fica em `xinput.rs`
- [ ] 5.3 `input/hooks.rs`: `Trampoline`, `hook`, `install`
- [ ] 5.4 `input/cursor.rs`: `SetCursorPos`, `ClipCursor`, `poll_cursor`, `center_cursor`, janela
- [ ] 5.5 `input/dinput.rs`: layouts, tipos de dispositivo, `GetDeviceState`, `GetDeviceData`, conversão do DualShock
- [ ] 5.6 `input/xinput.rs`: gancho, capturas por índice, leitura direta
- [ ] 5.7 `input/mod.rs`: só a API usada pela `ui`
- [ ] 5.8 Teste no jogo só de entrada antes de seguir: toque curto e segurar L3/R3, direcional no painel do radar, mouse e controle no menu, fechar com Start

## 6. Fechamento

- [ ] 6.1 `cargo build --release`, `cargo clippy --release`, `cargo test` limpos
- [ ] 6.2 Atualizar a tabela de arquivos do `CLAUDE.md`
- [ ] 6.3 Teste no jogo completo pelo dono (checklist do `CLAUDE.md`), conferindo o `minimap.log`
