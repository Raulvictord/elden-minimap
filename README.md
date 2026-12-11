# Elden Minimap

Um minimapa para **Elden Ring no PC**, no canto da tela, desenhado com o próprio mapa do jogo.

- Gira com a câmera (ou fica com o Norte para cima), com rosa dos ventos **N / L / S / O**.
- **Radar grande** no centro da tela, sem pausar o jogo, com zoom até o mapa inteiro.
- Mostra **graças, sinalizadores, chefes, locais, NPCs e parceiros de co-op**, e os **itens do
  Map for Goblins** se você usar esse mod.
- **Menu de opções dentro do jogo**, que funciona com controle, teclado e mouse.
- Some sozinho em menus, telas de carregamento e cavernas.

Baseado em [kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap).

> **Jogue só offline com mods.** Veja [Segurança e jogo online](#segurança-e-jogo-online).

---

## O que você precisa

- **Elden Ring na Steam, versão 2.7.2.0** (ou 2.7.2.1, versão japonesa). Em outra versão o mod
  não lê o jogo: mostra "precisa de atualização" por 20 segundos e sai do caminho, sem travar.
  Depois de uma atualização do jogo, espere uma versão nova do mod.
- **[me3](https://github.com/garyttierney/me3/releases)**, o carregador de mods. Pode ser o
  instalador do Windows ou a versão portátil (zip).

## Instalação

### 1. Antes de tudo

1. **Faça backup do seu save.** O mod não altera o save, mas é boa prática antes de usar
   qualquer mod. Copie a pasta `%APPDATA%\EldenRing` para outro lugar.
2. Baixe o `elden-minimap-vX.Y.Z.zip` na página de **Releases** e extraia. Sai uma pasta
   `elden-minimap` com:
   - `elden-minimap.dll`, o mod;
   - `elden-minimap.me3`, um perfil do me3 para usar o minimapa sozinho.

### 2. Qual me3 você tem?

| | me3 instalado | me3 portátil |
| --- | --- | --- |
| Como você baixou | o instalador (`.exe`) | o zip `me3-windows-amd64.zip` |
| Como você abre o jogo com mods | dois cliques num arquivo `.me3` | dois cliques no `launch-eldenring-mods.bat` |
| Onde ele fica | o instalador cuida; você não mexe na pasta | uma pasta sua com `bin\me3.exe`, `eldenring-default.me3` e `launch-eldenring-mods.bat` |

Siga só a seção do seu.

### 3a. me3 instalado

**Só com o minimapa:** deixe a pasta `elden-minimap` onde quiser e dê dois cliques em
`elden-minimap.me3`. Pronto.

**Junto com outros mods:** abra no Bloco de Notas o arquivo `.me3` que você já usa para abrir o
jogo com os outros mods e adicione no final, com o caminho de onde você extraiu:

```toml
[[natives]]
path = 'C:\caminho\para\elden-minimap\elden-minimap.dll'
```

Salve e continue abrindo o jogo por esse perfil, como sempre.

### 3b. me3 portátil

O me3 portátil não abre arquivos `.me3` com dois cliques. O jeito mais simples é colocar o
minimapa no perfil padrão dele, o mesmo que o `launch-eldenring-mods.bat` usa. Assim funciona
sozinho **e** junto com os mods que você já tem nesse perfil.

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

Se preferir abrir só o minimapa, sem mexer no perfil padrão, use o terminal (com os caminhos
da sua máquina):

```powershell
& "C:\caminho\me3-windows-amd64\bin\me3.exe" launch --profile "C:\caminho\elden-minimap\elden-minimap.me3"
```

### Cuidados ao editar um perfil `.me3`

- Se o perfil tiver uma linha **`natives = []`**, apague essa linha. O me3 não aceita as duas
  formas no mesmo arquivo.
- Se essa linha já listar outras DLLs, ponha o minimapa **dentro dos colchetes** em vez de
  criar o bloco `[[natives]]`:

  ```toml
  natives = [ { path = 'outro-mod.dll' }, { path = 'C:\caminho\para\elden-minimap\elden-minimap.dll' } ]
  ```

- O caminho da DLL pode ser absoluto (`C:\...`) ou relativo à pasta onde está o arquivo `.me3`.

O me3 sempre abre o jogo **sem o anti-cheat**, então ele fica offline. Para jogar online,
abra pela Steam normalmente.

## Primeira gameplay? Evite spoiler

Por padrão a opção **Mapa completo** vem **ligada**: o minimapa mostra o mapa inteiro, mesmo as
regiões cujo fragmento de mapa você ainda não pegou. Se é sua primeira vez no jogo, abra o menu
(segure **L3**), desligue **Mapa completo** e o mapa vai aparecer conforme você encontrar os
fragmentos, como no mapa do próprio jogo.

Os marcadores já seguem as regras do jogo: graças só aparecem depois de descobertas, e locais e
chefes só quando o mapa do jogo também os mostraria.

## Controles

| Ação                         | Controle                  | Teclado |
| ---------------------------- | ------------------------- | ------- |
| Menu de opções               | segurar **L3** (½ segundo) | INSERT  |
| Radar grande                 | segurar **R3** (½ segundo) | F6      |
| Mostrar / ocultar o minimapa | (pelo menu)               | F7      |
| Zoom do minimapa (40/80/160 m) | (pelo menu)             | F8      |

Um **toque rápido** em L3 ou R3 continua indo para o jogo (agachar e travar a mira funcionam
normalmente, só que no soltar do botão). Só segurando por meio segundo é que abre o menu ou o
radar.

### No menu de opções

- **Controle:** direcional para cima/baixo escolhe, esquerda/direita muda o valor, **A**
  confirma, **B** ou **Start** fecha.
- **Teclado:** setas, Enter e Esc.
- **Mouse:** passe por cima para escolher, clique à esquerda/direita do valor para diminuir ou
  aumentar, clique no nome para ligar/desligar, use a rodinha para ajustar.
- Enquanto o menu está aberto, o personagem não se mexe.

### No radar grande

- Fica no centro da tela, semitransparente. Você continua andando e lutando com ele aberto.
- Um **painel ao lado** tem as opções principais: **cima/baixo** escolhe, **esquerda/direita**
  muda (tamanho, zoom e opacidade aumentam ou diminuem; as outras ligam ou desligam).
- Com o radar aberto, o direcional fica com o painel (o jogo não troca magias e itens). O
  resto do controle funciona normal.
- Zoom de 200 m até 8 km: no máximo, o mapa inteiro aparece. Na primeira vez que você abre o
  radar, o mapa inteiro leva alguns segundos para carregar.

## Opções

Tudo pode ser mudado pelo menu dentro do jogo:

- **Minimapa:** mostrar, girar com a câmera, rosa dos ventos, mapa completo, rastro do caminho,
  zoom, tamanho, opacidade, canto da tela (inclusive inferior esquerdo, estilo GTA) e distância
  do canto.
- **Radar grande:** zoom, tamanho e opacidade.
- **Marcadores:** itens, chefes, NPCs/invasões, locais, graças, sinalizadores e co-op, cada um
  pode ser ligado ou desligado.
- **Esconder automaticamente:** em lutas contra chefes e em cavernas, catacumbas e túneis.

As opções ficam salvas no `minimap.ini`, criado ao lado da DLL no primeiro uso. Elas são
gravadas quando você **fecha o menu ou o radar**. O que estiver aberto quando o jogo fechar não é
salvo, e mostrar/ocultar (F7) sempre volta como visível.

As **teclas e atalhos do controle** só mudam pelo `minimap.ini` (edite com o jogo fechado):

```ini
toggle_key = F7       ; mostrar/ocultar
zoom_key = F8         ; zoom do minimapa
menu_key = Insert     ; menu de opções
big_map_key = F6      ; radar grande
menu_pad = L3         ; botão(ões) do controle para o menu
big_map_pad = R3      ; botão(ões) do controle para o radar
```

Teclas aceitas: F1–F12, A–Z, 0–9, Insert, Delete, Home, End, PageUp, PageDown,
Keypad0–Keypad9, ou `none`. Botões do controle: A, B, X, Y, LB, RB, L3, R3, Back, Start, Up,
Down, Left, Right, unidos por `+` (ex.: `LB+R3`), ou `none`. Com um botão só, o toque rápido
continua indo para o jogo; com vários, o jogo também recebe os botões.

## Com o Map for Goblins

Se você usa o [Map for Goblins](https://www.nexusmods.com/eldenring/mods/3091) ou o
[Map for Goblins DLL](https://www.nexusmods.com/eldenring/mods/10062), os marcadores de itens
dele aparecem no minimapa e somem depois que você pega o item. Com a versão DLL, aparecem os
ícones dele, e esconder uma categoria no menu dele esconde aqui também. Sem esse mod, o jogo
quase não tem marcadores de item.

## Problemas comuns

**O minimapa não aparece.** Veja se o `minimap.ini` foi criado ao lado da DLL.
- Se **não** foi, a DLL não carregou: confira o caminho no seu perfil `.me3`.
- Se foi, confira a versão do jogo (precisa ser 2.7.2.0).

**Uma tecla não faz nada, ou faz duas coisas.** Outro mod usa a mesma tecla. Troque no
`minimap.ini`.

**O mapa fica em branco em alguns lugares.** Lugares que o mapa do jogo não mostra, como a Mesa
Redonda, aparecem com o disco vazio (só a bússola e os marcadores). Mods que mudam áreas do jogo
de lugar também podem te levar a pontos que o mapa do menu não cobre. Em cavernas, catacumbas e
túneis o minimapa some de propósito (opção "Em cavernas e catacumbas" no menu).

**Algo estranho com mouse ou controle no menu.** O `minimap.log`, ao lado da DLL, registra o que
o mod instalou ao abrir o jogo. Ele ajuda a entender o problema.

## Segurança e jogo online

- O me3 abre o jogo **sem o anti-cheat (EasyAntiCheat)**, então o jogo não se conecta aos
  servidores enquanto o mod está ativo.
- O mod **não altera o seu save**: só lê o que o jogo mostra (posição, câmera, marcadores) e
  desenha por cima.
- Para jogar online, abra o jogo **pela Steam**, como sempre, e não pelo me3.
- Nenhum mod pode garantir risco zero: a FromSoftware não apoia mods oficialmente. Faça backup
  do save e não use, nem offline, mods que alterem itens, atributos ou progresso no save que
  você leva para o online.

---

## Para desenvolvedores

### Compilar

Precisa do [Rust](https://rustup.rs) (toolchain MSVC), do Visual Studio Build Tools com
"Desenvolvimento para desktop com C++" e do [me3](https://github.com/garyttierney/me3).

```
cargo build --release
me3 launch --profile minimap.me3
```

O `minimap.me3` da raiz do repositório carrega `target/release/elden_minimap.dll`. O
`minimap.ini` e o `minimap.log` são criados ao lado da DLL. Compile com o jogo fechado: o Windows
trava a DLL enquanto ele está aberto.

### Publicar uma versão

O workflow `.github/workflows/release.yml` compila e publica a release quando recebe uma tag
`v*`. Passo a passo em [build_release.md](build_release.md).

### Como funciona

- A DLL é carregada pelo me3 e desenha com [hudhook](https://github.com/veeenu/hudhook)
  (Dear ImGui sobre DirectX 12). As estruturas do jogo vêm do
  [fromsoftware-rs](https://github.com/vswarte/fromsoftware-rs).
- O mapa vem dos tiles do mapa do menu, lidos dos arquivos do próprio jogo enquanto ele roda:
  em volta do jogador (1 m/pixel), uma área larga para o radar (2 m/pixel) e o mapa inteiro
  (8 m/pixel).
- O jogo lê teclado e mouse por DirectInput e o controle por XInput, e recentraliza o cursor.
  Com o menu aberto, `src/input.rs` intercepta essas leituras para o jogo não receber nada e o
  menu receber mouse e controle. Com tudo fechado, só os atalhos L3/R3 são filtrados.

## Créditos

- [kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap) (MIT,
  © 2026 kubilaiswf), em que este mod se baseia: o mapa, a leitura do jogo, os marcadores, os
  sinalizadores e o co-op vêm de lá.
- Os créditos do projeto original (fromsoftware-rs, hudhook, Map for Goblins, SoulsFormats,
  UXM, Smithbox e outros) estão no README dele e em `package/THIRD-PARTY-NOTICES.txt`.

Licença MIT, veja [LICENSE](LICENSE).
