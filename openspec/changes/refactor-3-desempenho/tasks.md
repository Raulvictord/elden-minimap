## 1. Medir antes

- [ ] 1.1 Criar o branch `refactor/3-desempenho`
- [ ] 1.2 Medição temporária: tempo de `game::update` e do `render` (média e máximo a cada 5 s no log), com e sem Map for Goblins, com o minimapa e com o radar em 8 km
- [ ] 1.3 Anotar os números na descrição do PR para comparar no fim

## 2. Snapshot sem cópia

- [ ] 2.1 `LATEST` passa a `Mutex<Option<Arc<Snapshot>>>`; `update` monta fora do mutex
- [ ] 2.2 `Minimap` guarda `Option<Arc<Snapshot>>`; remover o `snapshot.clone()` de `update`
- [ ] 2.3 Conferir que nenhuma função de desenho exige `Snapshot` por valor

## 3. Marcadores por intervalo

- [ ] 3.1 Separar `FrameState` (`Copy`) de `Markers` (graças, pontos, sinalizadores) dentro de `Snapshot`
- [ ] 3.2 Estado da task: último recálculo (instante, mapa, espaço, alcance, posição) e o `Arc<Markers>` atual
- [ ] 3.3 Regra de recálculo como função pura (`needs_refresh`) com testes: intervalo, troca de mapa, troca de espaço, alcance, deslocamento
- [ ] 3.4 Marcadores de outro espaço não são desenhados (conferir `space` do `Markers` contra o do `FrameState`)
- [ ] 3.5 Trocar o contador de chamadas de `mfg_api_points` pelo mesmo intervalo
- [ ] 3.6 `MARKER_RANGE` junto do snapshot; mudança de alcance força recálculo

## 4. Agrupar linhas

- [ ] 4.1 `POINTS`: mapa `(MapId, espaço) -> Vec<PointRow>`, montado na carga
- [ ] 4.2 `GRACES`: mapa `espaço -> Vec<Grace>`
- [ ] 4.3 Teste: os mesmos marcadores saem antes e depois do agrupamento para uma tabela pequena de exemplo

## 5. Thread de desenho

- [ ] 5.1 `poll_cursor` e `take_mouse` só com o menu aberto
- [ ] 5.2 Commit isolado removendo `feed_gamepad`, `PAD_KEYS`, `STICK_DEADZONE` e as flags `NAV_ENABLE_*` / `HAS_GAMEPAD`; testar o menu com controle logo em seguida e reverter se algo mudar
- [ ] 5.3 `draw_trail` e o losango de `Landmark` sem alocar vetor por frame

## 6. Níveis de tile (investigação)

- [ ] 6.1 Registrar no log, uma vez, os níveis distintos encontrados em `71_maptile.tpfbhd` e a faixa de x/y de cada um, e os níveis presentes no `.mtmsk`
- [ ] 6.2 Dono roda o jogo e envia o `minimap.log`
- [ ] 6.3 Decidir: se há nível de 2 m/px e de 8 m/px (ou próximos) com grade alinhada, seguir para 6.4; senão, registrar a conclusão no `design.md` e encerrar o grupo
- [ ] 6.4 `index_tiles` e `read_masks` com o nível na chave; `WindowKind` escolhe o nível; remover `downscale` se não for mais usado
- [ ] 6.5 Comparar no jogo o radar em 800 m e em 8 km com capturas de antes e depois (mesma posição)

## 7. Fechamento

- [ ] 7.1 Repetir a medição do grupo 1 e anotar a comparação; remover o código de medição
- [ ] 7.2 `cargo build --release`, `cargo clippy --release`, `cargo test` limpos
- [ ] 7.3 Atualizar o `CLAUDE.md` (invariante de texturas, frequência dos marcadores)
- [ ] 7.4 Teste no jogo pelo dono: pegar um item e ver o marcador sumir, entrar e sair de masmorra, abrir o radar e mudar o zoom até 8 km, descobrir uma graça, co-op se possível, menu com mouse e controle
