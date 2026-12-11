<h1 align="center">Elden Minimap</h1>

<p align="center">Um minimapa para Elden Ring no PC, desenhado com o próprio mapa do jogo.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Elden%20Ring-2.7.2.0-c9a227" alt="Elden Ring 2.7.2.0">
  <img src="https://img.shields.io/badge/carregador-me3-6e5494" alt="me3">
  <img src="https://img.shields.io/badge/jogo-offline-b33a3a" alt="Só offline">
  <img src="https://img.shields.io/badge/idioma-portugu%C3%AAs-2e7d32" alt="Português">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT-blue" alt="Licença MIT"></a>
</p>

<p align="center"><img src="assets/screenshots/minimapa.jpg" alt="O minimapa no canto superior direito da tela, em jogo" width="880"></p>

<p align="center">
  <b><a href="https://github.com/Raulvictord/elden-minimap/releases/latest">Baixar</a></b> ·
  <a href="#instalação">Instalação</a> ·
  <a href="#controles">Controles</a> ·
  <a href="#problemas-comuns">Problemas comuns</a>
</p>

O mapa fica no canto da tela, gira com a câmera e mostra graças, sinalizadores e marcadores à sua
volta. Segure **R3** para abrir um radar grande no centro da tela, com zoom até o mapa inteiro, sem
parar o jogo. Segure **L3** para mudar tudo num menu dentro do jogo.

<p align="center"><img src="assets/screenshots/closeups.jpg" alt="Recortes: o minimapa com a rosa dos ventos, o radar grande com marcadores e o painel de opções, e o menu de opções" width="880"></p>

## Recursos

- **O mapa do próprio jogo**, lido da sua instalação enquanto o jogo roda. Nada do jogo é
  distribuído junto com o mod.
- **Gira com a câmera** ou fica com o Norte para cima, com rosa dos ventos **N / L / S / O**.
- **Radar grande** semitransparente no centro da tela, de 200 m até 8 km de raio, com um painel
  de opções ao lado. Você continua andando e lutando com ele aberto.
- **Graças, sinalizadores, chefes, locais, NPCs e parceiros de co-op** (inclusive Seamless
  Co-op), seguindo as mesmas regras do mapa do jogo.
- **[Map for Goblins](https://www.nexusmods.com/eldenring/mods/3091)**: os itens marcados por ele
  aparecem e somem depois que você pega.
- **Menu de opções no jogo** com controle, teclado e mouse. Cada categoria de marcador pode ser
  ligada ou desligada.
- **Fica fora do caminho**: some em menus, telas de carregamento e cavernas, e opcionalmente em
  lutas contra chefes.
- **Sem conflito com o controle**: um toque rápido em L3/R3 continua agachando e travando a mira.

<p align="center">
  <img src="assets/screenshots/radar.jpg" alt="O radar grande no centro da tela, com o mapa inteiro, os marcadores e o painel de opções ao lado" width="430">
  <img src="assets/screenshots/menu.jpg" alt="O menu de opções aberto no jogo" width="430">
</p>
<p align="center"><sub>À esquerda, o radar grande (segure R3). À direita, o menu de opções (segure L3).</sub></p>

## Instalação

Você precisa do **Elden Ring 2.7.2.0** (Steam) e do **[me3](https://github.com/garyttierney/me3/releases)**,
o carregador de mods, instalado ou portátil.

1. **Faça backup do save**: copie a pasta `%APPDATA%\EldenRing` para outro lugar.
2. **Baixe** o `elden-minimap-vX.Y.Z.zip` em
   [Releases](https://github.com/Raulvictord/elden-minimap/releases/latest) e extraia. Sai uma
   pasta `elden-minimap` com o `elden-minimap.dll` e o perfil `elden-minimap.me3`.
3. **Abra o jogo** do jeito do seu me3:

| | me3 instalado | me3 portátil |
| --- | --- | --- |
| Como você baixou | o instalador (`.exe`) | o zip `me3-windows-amd64.zip` |
| Como você abre o jogo com mods | dois cliques num arquivo `.me3` | dois cliques no `launch-eldenring-mods.bat` |
| **Só o minimapa** | dois cliques em `elden-minimap.me3` | veja abaixo |
| **Com outros mods** | adicione a DLL ao seu perfil `.me3` | veja abaixo |

> **Só offline.** O me3 abre o jogo sem o anti-cheat. Para jogar online, abra pela Steam
> normalmente, como sempre.

<details>
<summary><b>me3 instalado: junto com outros mods</b></summary>

Abra no Bloco de Notas o arquivo `.me3` que você já usa para abrir o jogo com os outros mods e
adicione no final, com o caminho de onde você extraiu:

```toml
[[natives]]
path = 'C:\caminho\para\elden-minimap\elden-minimap.dll'
```

Salve e continue abrindo o jogo por esse perfil.

</details>

<details>
<summary><b>me3 portátil: só o minimapa ou com outros mods</b></summary>

O me3 portátil não abre arquivos `.me3` com dois cliques. O jeito mais simples é pôr o minimapa
no perfil padrão dele, o mesmo que o `launch-eldenring-mods.bat` usa. Assim funciona sozinho
**e** junto com os mods que já estão nesse perfil.

1. Mova a pasta `elden-minimap` para **dentro da pasta do me3**, ao lado de `bin`:

   ```
   me3-windows-amd64\
     bin\
     elden-minimap\
       elden-minimap.dll
     eldenring-default.me3
     launch-eldenring-mods.bat
   ```

2. Abra o `eldenring-default.me3` no Bloco de Notas e adicione no final:

   ```toml
   [[natives]]
   path = 'elden-minimap/elden-minimap.dll'
   ```

3. Salve e dê dois cliques no `launch-eldenring-mods.bat`.

Para abrir só o minimapa sem mexer no perfil padrão, use o terminal:

```powershell
& "C:\caminho\me3-windows-amd64\bin\me3.exe" launch --profile "C:\caminho\elden-minimap\elden-minimap.me3"
```

</details>

<details>
<summary><b>Cuidados ao editar um perfil <code>.me3</code></b></summary>

- Se o perfil tiver uma linha **`natives = []`**, apague essa linha. O me3 não aceita as duas
  formas no mesmo arquivo.
- Se essa linha já listar outras DLLs, ponha o minimapa **dentro dos colchetes** em vez de criar o
  bloco `[[natives]]`:

  ```toml
  natives = [ { path = 'outro-mod.dll' }, { path = 'C:\caminho\para\elden-minimap\elden-minimap.dll' } ]
  ```

- O caminho da DLL pode ser absoluto (`C:\...`) ou relativo à pasta onde está o arquivo `.me3`.

</details>

> **Primeira gameplay?** A opção **Mapa completo** vem ligada e mostra o mapa inteiro desde o
> início. Para evitar spoiler, segure **L3** e desligue-a: o mapa passa a aparecer conforme você
> pega os fragmentos, como no mapa do jogo. Os marcadores já seguem as regras do jogo (graças só
> depois de descobertas, por exemplo).

## Controles

| Ação | Controle | Teclado |
| --- | --- | --- |
| Menu de opções | segurar **L3** (½ segundo) | **Insert** |
| Radar grande | segurar **R3** (½ segundo) | **F6** |
| Mostrar / ocultar o minimapa | pelo menu | **F7** |
| Zoom do minimapa (40 / 80 / 160 m) | pelo menu | **F8** |

- **No menu:** direcional para cima/baixo escolhe, esquerda/direita muda o valor, **A** confirma,
  **B** ou **Start** fecha. Também funciona com as setas, Enter e Esc, ou com o mouse (clique e
  rodinha). O personagem não se mexe com o menu aberto.
- **No radar:** o painel ao lado usa o direcional (cima/baixo escolhe, esquerda/direita muda). O
  jogo não recebe o direcional enquanto isso; o resto do controle funciona normal.
- **Toque rápido** em L3 ou R3 continua indo para o jogo (agachar, travar a mira), só que no
  soltar do botão.

## Opções

Tudo muda pelo menu do jogo e fica salvo no `minimap.ini`, criado ao lado da DLL, quando você
fecha o menu ou o radar.

| Seção | Opções |
| --- | --- |
| **Minimapa** | mostrar, girar com a câmera, rosa dos ventos, mapa completo, rastro, zoom (20 a 160 m), tamanho, opacidade, canto da tela (inclusive inferior esquerdo, estilo GTA) e distância do canto |
| **Radar grande** | zoom (200 m a 8 km), tamanho e opacidade |
| **Marcadores** | itens, chefes, NPCs/invasões, locais, graças, sinalizadores e co-op |
| **Esconder automaticamente** | em lutas contra chefes, em cavernas e catacumbas |

<details>
<summary><b>Mudar teclas e botões do controle</b></summary>

Teclas e atalhos só mudam pelo `minimap.ini` (edite com o jogo fechado):

```ini
toggle_key = F7       ; mostrar/ocultar
zoom_key = F8         ; zoom do minimapa
menu_key = Insert     ; menu de opções
big_map_key = F6      ; radar grande
menu_pad = L3         ; botão(ões) do controle para o menu
big_map_pad = R3      ; botão(ões) do controle para o radar
```

- **Teclas:** F1–F12, A–Z, 0–9, Insert, Delete, Home, End, PageUp, PageDown, Keypad0–Keypad9, ou
  `none`.
- **Botões:** A, B, X, Y, LB, RB, L3, R3, Back, Start, Up, Down, Left, Right, unidos por `+`
  (ex.: `LB+R3`), ou `none`. Com um botão só, o toque rápido continua indo para o jogo; com
  vários, o jogo também recebe os botões.

</details>

## Problemas comuns

<details>
<summary><b>O minimapa não aparece</b></summary>

Veja se o `minimap.ini` foi criado ao lado da DLL.

- Se **não** foi, a DLL não carregou: confira o caminho no seu perfil `.me3`.
- Se foi, confira a versão do jogo. O mod só lê a **2.7.2.0** (e 2.7.2.1 japonesa). Em outra
  versão ele mostra "precisa de atualização" por 20 segundos e sai do caminho, sem travar o jogo.

</details>

<details>
<summary><b>Uma tecla não faz nada, ou faz duas coisas</b></summary>

Outro mod usa a mesma tecla. Troque no `minimap.ini`.

</details>

<details>
<summary><b>O mapa fica em branco em alguns lugares</b></summary>

Lugares que o mapa do jogo não mostra, como a Mesa Redonda, aparecem com o disco vazio (só a
bússola e os marcadores). Mods que mudam áreas do jogo de lugar também podem te levar a pontos que
o mapa não cobre. Em cavernas, catacumbas e túneis o minimapa some de propósito (opção "Em
cavernas e catacumbas" no menu).

</details>

<details>
<summary><b>Algo estranho com mouse ou controle</b></summary>

O `minimap.log`, ao lado da DLL, registra o que o mod instalou ao abrir o jogo. Ele ajuda a
entender o problema.

</details>

<details>
<summary><b>Segurança e jogo online</b></summary>

- O me3 abre o jogo **sem o anti-cheat (EasyAntiCheat)**, então o jogo não se conecta aos
  servidores enquanto o mod está ativo.
- O mod **não altera o seu save**: só lê o que o jogo mostra (posição, câmera, marcadores) e
  desenha por cima.
- Para jogar online, abra o jogo **pela Steam**, não pelo me3.
- Nenhum mod pode garantir risco zero: a FromSoftware não apoia mods oficialmente. Faça backup
  do save e não use, nem offline, mods que alterem itens, atributos ou progresso no save que você
  leva para o online.

</details>

## Para desenvolvedores

<details>
<summary><b>Compilar</b></summary>

Precisa do [Rust](https://rustup.rs) (toolchain MSVC), do Visual Studio Build Tools com
"Desenvolvimento para desktop com C++" e do [me3](https://github.com/garyttierney/me3).

```
cargo build --release
me3 launch --profile minimap.me3
```

O `minimap.me3` da raiz do repositório carrega `target/release/elden_minimap.dll`. O
`minimap.ini` e o `minimap.log` são criados ao lado da DLL. Compile com o jogo fechado: o Windows
trava a DLL enquanto ele está aberto.

Para publicar uma versão, envie uma tag `v*`: o GitHub Actions compila e cria a release. Passo a
passo em [build_release.md](build_release.md).

</details>

<details>
<summary><b>Como funciona</b></summary>

- A DLL é carregada pelo me3 e desenha com [hudhook](https://github.com/veeenu/hudhook)
  (Dear ImGui sobre DirectX 12). As estruturas do jogo vêm do
  [fromsoftware-rs](https://github.com/vswarte/fromsoftware-rs).
- O mapa vem dos tiles do mapa do menu, lidos dos arquivos do próprio jogo enquanto ele roda: em
  volta do jogador (1 m/pixel), uma área larga para o radar (2 m/pixel) e o mapa inteiro
  (8 m/pixel).
- O jogo lê teclado e mouse por DirectInput e o controle por XInput, e recentraliza o cursor. Com
  o menu aberto, `src/input.rs` intercepta essas leituras para o jogo não receber nada e o menu
  receber mouse e controle. Com tudo fechado, só os atalhos L3/R3 são filtrados.

</details>

## Créditos

- [kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap) (MIT, © 2026
  kubilaiswf), em que este mod se baseia: o mapa, a leitura do jogo, os marcadores, os
  sinalizadores e o co-op vêm de lá.
- Os créditos do projeto original (fromsoftware-rs, hudhook, Map for Goblins, SoulsFormats, UXM,
  Smithbox e outros) estão no README dele e em `package/THIRD-PARTY-NOTICES.txt`.

## Licença

MIT, veja [LICENSE](LICENSE).
