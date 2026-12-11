# Elden Minimap

Mod de minimapa para Elden Ring (PC), uma DLL em Rust carregada pelo **me3**. Desenha com
**hudhook** (Dear ImGui sobre DirectX 12) e lê o jogo com as estruturas do **fromsoftware-rs**
(crate `eldenring`, por git, numa revisão que suporta o jogo 2.7.x).

Baseado em [kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap) (MIT). A cópia
original fica em `..\referencias\kubilaiswf-minimap` (fora do git), útil para comparar.

O dono do projeto é dev TypeScript, não de jogos: responda e comente em **português**, explique
o que for específico de Rust, Windows ou do jogo.

## Arquivos

| Arquivo | O que faz |
| --- | --- |
| `src/lib.rs` | `DllMain`, confere a versão do jogo, registra a task do jogo, aplica o hudhook e depois os ganchos de entrada |
| `src/game.rs` | Lê o jogo numa task do próprio jogo (`CSTaskGroupIndex::FrameBegin`) e publica um `Snapshot` em `LATEST` |
| `src/minimap.rs` | `ImguiRenderLoop`: minimapa, radar grande, atalhos, menu de opções, envio de texturas |
| `src/panel.rs` | Painéis de opções (menu do L3 e painel do radar): `Setting`, navegação (`Nav`) e desenho (`Panel`) |
| `src/input.rs` | Ganchos de DirectInput, XInput, `SetCursorPos`/`ClipCursor`; atalhos L3/R3 segurados |
| `src/maptiles.rs` | Carrega os tiles do mapa do menu numa thread: janelas `Near` (1 m/px), `Wide` (2 m/px) e `Whole` (8 m/px) |
| `src/config.rs` | `minimap.ini`: leitura, gravação, padrões |
| `src/archive.rs`, `formats.rs`, `reader.rs` | Leitura dos arquivos criptografados do jogo (do projeto original) |
| `src/mfg.rs` | Integração com o Map for Goblins |
| `src/log.rs` | `minimap.log` ao lado da DLL (macro `log!`) |

## Compilar e testar

```powershell
cargo build --release
```

- Compile com o jogo **fechado**: o Windows trava a DLL enquanto ele roda.
- Deve compilar **sem avisos**.
- Rodar: `me3 launch --profile minimap.me3` (carrega `target/release/elden_minimap.dll`).
  O `minimap.ini` e o `minimap.log` ficam em `target/release/`.
- **Não há testes automáticos.** Tudo é validado jogando. Depois de mudar algo, peça ao dono para
  testar no jogo: minimapa, radar (segurar R3 / F6), menu (segurar L3 / Insert), toque curto em
  L3/R3 (agachar / travar a mira), mouse no menu, direcional no painel do radar.
- Quando algo de entrada falhar, o `minimap.log` é o primeiro lugar a olhar.

## Invariantes (quebram no jogo sem erro de compilação)

- **`panic = "abort"`**: um pânico derruba o jogo inteiro. Nada de `unwrap` em dados do jogo.
  Funções do crate `eldenring` que usam RVAs entram em pânico em versões desconhecidas; por isso
  `lib.rs` confere `SUPPORTED_VERSIONS` (2.7.2.0 e 2.7.2.1 JP) antes de ler qualquer coisa.
- **Leitura do jogo só na task do jogo** (`game::update`). A thread de desenho só lê o
  `Snapshot` copiado, nunca objetos vivos do jogo.
- **Offsets dos sinalizadores** (`MENU_MAP_OWNER` etc. em `game.rs`) valem só para a versão
  suportada.
- **Texturas**: o hudhook vaza o buffer de cada envio, então as janelas do mapa só são
  recarregadas perto da borda (`WINDOW_MARGIN`, `WIDE_WINDOW_MARGIN`) ou quando mudam mapa ou
  fragmentos. Não recarregue a cada frame ou a cada bloco. O envio só acontece com o jogador no
  controle (`in_control`): em telas de carregamento ele trava o jogo.
- **Entrada** (`input.rs`), cada detalhe corrigiu um problema real:
  - O jogo lê mouse por DirectInput (não exclusivo) e o controle por XInput (via Steam Input),
    e recentraliza o cursor com `SetCursorPos` a cada frame. Com o menu aberto, `SetCursorPos`
    vira no-op, `ClipCursor` solta o cursor e o jogo recebe entrada zerada.
  - O estado do controle é capturado **dentro** do gancho do XInput, **por índice** e sempre o
    mais recente. Segurar um estado "apertado" depois de soltar fez o ImGui repetir o direcional.
  - Atalhos de um botão só (L3/R3) ficam escondidos do jogo enquanto segurados; soltos antes de
    `COMBO_HOLD` viram um toque curto repassado ao jogo (`TAP_INJECT`). Combinações de vários
    botões não são escondidas (não atrapalhar a defesa no LB).
  - Com o radar visível, o jogo não recebe o direcional (`set_stripped_buttons`); em menus do
    jogo e carregamentos o direcional volta.
- **Opções** são gravadas no ini ao fechar o menu ou o radar (`save_config`). O painel do radar
  e o menu usam o mesmo `panel::Setting`: uma opção nova entra lá e aparece nos dois.
- **Textos do mod em português** (rosa dos ventos N / L / S / O).

## Regras do repositório

- Manter o crédito MIT ao kubilaiswf: `LICENSE`, `package/THIRD-PARTY-NOTICES.txt` e a seção de
  créditos do README.
- Commits e PRs **sem** `Co-Authored-By` nem outra atribuição ao Claude.
- Trabalhe num branch; a `main` fica estável.
- Releases: uma tag `v*` dispara `.github/workflows/release.yml`, que compila e publica o zip.
  Passo a passo em `build_release.md`. Não crie releases pela tela do GitHub.
- O README é para jogadores; as imagens ficam em `assets/screenshots/` e são só capturas do dono
  do projeto (nada do projeto original).
