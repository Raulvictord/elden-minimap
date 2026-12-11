# Como o Elden Minimap funciona

Um guia do zero: primeiro os conceitos de base (como um jogo roda, o que é uma DLL, o que é
"hookar" uma função), depois como o mod entra no jogo, e por fim como cada parte do código
funciona. Sempre que der, a comparação é com o mundo TypeScript/JavaScript.

**Sumário**

1. [A base: como um jogo roda no PC](#1-a-base-como-um-jogo-roda-no-pc)
2. [DLL: código que entra em outro programa](#2-dll-código-que-entra-em-outro-programa)
3. [Memória de um processo: ponteiros, structs e offsets](#3-memória-de-um-processo-ponteiros-structs-e-offsets)
4. [Hook: trocar uma função do jogo pela sua](#4-hook-trocar-uma-função-do-jogo-pela-sua)
5. [Overlay: desenhar por cima do jogo](#5-overlay-desenhar-por-cima-do-jogo)
6. [Injeção e carregamento: como a DLL entra no jogo](#6-injeção-e-carregamento-como-a-dll-entra-no-jogo)
7. [A inicialização do mod, passo a passo](#7-a-inicialização-do-mod-passo-a-passo)
8. [As quatro linhas de execução (threads)](#8-as-quatro-linhas-de-execução-threads)
9. [O código, arquivo por arquivo](#9-o-código-arquivo-por-arquivo)
10. [A vida de um frame](#10-a-vida-de-um-frame)
11. [Rust para quem vem de TypeScript](#11-rust-para-quem-vem-de-typescript)
12. [Glossário](#12-glossário)
13. [Como estudar o código daqui para frente](#13-como-estudar-o-código-daqui-para-frente)

---

## 1. A base: como um jogo roda no PC

### Processo

Quando você abre o Elden Ring, o Windows cria um **processo**: um programa em execução, com a
própria memória (RAM) e uma ou mais **threads** (linhas de execução que rodam ao mesmo tempo).
É parecido com um processo do Node: cada um tem sua memória, e um não enxerga o do outro.

### O loop do jogo

Um jogo é, no fundo, um laço infinito que roda dezenas de vezes por segundo. Cada volta é um
**frame**:

```
loop {
    ler entrada      // teclado, mouse, controle
    atualizar mundo  // física, inimigos, câmera, posição do personagem
    desenhar         // mandar a cena para a placa de vídeo (GPU)
    apresentar       // mostrar a imagem pronta na tela  ← "Present"
}
```

O Elden Ring roda a 60 frames por segundo, então esse laço dá 60 voltas por segundo. É a mesma
ideia do `requestAnimationFrame` no navegador, só que o jogo controla tudo.

### DirectX 12 e o Present

O jogo não desenha pixel por pixel: ele manda comandos para a **GPU** por uma API gráfica, no
caso o **DirectX 12** (da Microsoft). A imagem é montada fora da tela, num buffer, e no fim do
frame o jogo chama uma função chamada **`Present`**, que troca esse buffer pela imagem que está
na tela. O conjunto de buffers que se alternam se chama **swap chain**.

Guarde o `Present`: é o ponto exato onde o nosso minimapa entra (seção 5).

### Entrada

O jogo lê o teclado e o mouse pelo **DirectInput** e o controle pelo **XInput**, duas APIs do
Windows. Ele não usa os "eventos" de teclado da janela como um site usaria `keydown`. Isso vai
importar muito no menu do mod (seção 9.5).

---

## 2. DLL: código que entra em outro programa

Uma **DLL** (Dynamic-Link Library) é um arquivo de código compilado que **não roda sozinho**:
ela é carregada para dentro de um processo que já existe. O próprio Elden Ring carrega várias:
`d3d12.dll` (DirectX), `xinput1_4.dll` (controle), `steam_api64.dll` (Steam) e outras.

A comparação com JavaScript: é como um módulo que alguém faz `import()` em tempo de execução.
Mas com uma diferença enorme: depois de carregada, a DLL **vive dentro da memória do jogo** e pode
ler e mexer em tudo que o jogo tem, como se fosse parte dele.

O nosso mod é exatamente isso: o arquivo `elden_minimap.dll`, gerado pelo `cargo build`
(`crate-type = ["cdylib"]` no `Cargo.toml` diz ao Rust para gerar uma DLL em vez de um `.exe`).

### DllMain: o "construtor" da DLL

Quando o Windows carrega uma DLL, ele chama uma função dela chamada **`DllMain`**, avisando
"acabei de te carregar" (`DLL_PROCESS_ATTACH`). É o ponto de entrada, o equivalente ao código de
topo de um módulo.

Detalhe importante: enquanto o `DllMain` roda, o Windows segura um bloqueio interno (o
*loader lock*). Fazer trabalho pesado ali pode travar o jogo inteiro. Por isso o nosso `DllMain`
só faz uma coisa: cria uma thread nova e retorna na hora. Todo o resto acontece nessa thread.

```rust
// src/lib.rs
pub unsafe extern "system" fn DllMain(module: usize, reason: u32, _reserved: usize) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        std::thread::spawn(move || init(module)); // trabalho de verdade fica aqui
    }
    1 // "TRUE": carreguei sem problema
}
```

---

## 3. Memória de um processo: ponteiros, structs e offsets

### Endereços e ponteiros

A memória de um processo é uma fileira gigante de bytes, cada um com um **endereço** (um
número, como `0x7ff6a1b20000`). Um **ponteiro** é uma variável que guarda um endereço: "o que eu
quero está ali". Em JavaScript todo objeto é uma referência; em Rust e C você vê e manipula esse
endereço diretamente.

### Structs e offsets

O jogo guarda seus dados em **structs**: blocos de memória com campos em posições fixas. Por
exemplo, um personagem pode ter a vida a partir do byte 0x138 do seu struct. Essa distância a
partir do começo do struct é o **offset**.

```
endereço do personagem: 0x2000
+0x000  ponteiro para a "tabela de funções" (vtable)
+0x138  vida atual
+0x13C  vida máxima
...
```

Ninguém da FromSoftware publica esses layouts. A comunidade descobre por **engenharia reversa**
e publica em projetos como o [fromsoftware-rs](https://github.com/vswarte/fromsoftware-rs), que o
nosso mod usa: ele descreve em Rust os structs do jogo (`WorldChrMan`, `CSCamera`, `PlayerIns`
etc.).

### Por que a versão do jogo importa

Quando o jogo é atualizado, os structs podem mudar de tamanho e os offsets mudam. Ler o campo
errado devolve lixo ou derruba o jogo. Por isso o mod confere a versão do `eldenring.exe` antes
de ler qualquer coisa e só aceita as que conhece (2.7.2.0 e 2.7.2.1 JP).

### Singletons: como achar os objetos do jogo

O jogo tem objetos únicos ("singletons") que são a raiz de tudo: o gerenciador de personagens
(`WorldChrMan`), a câmera (`CSCamera`), os parâmetros (`SoloParamRepository`), as flags de evento
(`CSEventFlagMan`). Os jogos da FromSoftware trazem dentro do `.exe` uma tabela com o **nome** de
cada singleton e onde ele fica (um sistema de reflexão do motor deles, chamado DLRF). O
fromsoftware-rs lê essa tabela, então o código só precisa pedir pelo nome:

```rust
let camera = unsafe { CSCamera::instance() }.ok()?; // "me dá a câmera do jogo"
```

---

## 4. Hook: trocar uma função do jogo pela sua

**Hookar** (ou "fazer um gancho em") uma função é fazer com que, quando o jogo chamar essa
função, ele caia primeiro no **seu** código. Você decide se chama a original, o que faz antes e
depois, e o que devolve.

Em JavaScript isso se chama *monkey-patching*:

```js
const original = window.fetch;
window.fetch = async (...args) => {
  console.log("vai buscar", args[0]); // antes
  const resposta = await original(...args); // a função original
  return resposta; // podia até trocar a resposta
};
```

Em código nativo não existe "atribuir outra função à propriedade", então o truque é outro: a
biblioteca **MinHook** (que o hudhook já traz) sobrescreve os primeiros bytes da função original
com um **salto** para a sua função (o *detour*). Os bytes que ela tirou dali vão para um pedaço
de memória chamado **trampolim**. Chamar o trampolim é chamar a função original.

```
o jogo chama Present ──► [salto] ──► nosso código ──► trampolim ──► Present original
```

No nosso `input.rs` você vê exatamente esse padrão:

```rust
unsafe extern "system" fn set_cursor_pos(x: i32, y: i32) -> i32 {
    if suppressed() {
        return 1;               // menu aberto: finge que moveu e não faz nada
    }
    let original: SetCursorPosFn = unsafe { std::mem::transmute(ORIG_SET_CURSOR_POS.load(...)) };
    unsafe { original(x, y) }   // menu fechado: chama a função original (pelo trampolim)
}
```

### vtable: hookar objetos COM

O DirectX e o DirectInput não são funções soltas: são objetos **COM**, e cada objeto tem uma
**vtable**, uma tabela de ponteiros para as funções dele (como os métodos de uma classe). Para
hookar `GetDeviceState` do DirectInput, o mod:

1. cria um dispositivo de mouse **seu**, só para descobrir onde fica a vtable;
2. lê o endereço da função na posição certa da tabela (posição 9 = `GetDeviceState`);
3. hooka esse endereço. Como todos os dispositivos daquele tipo usam o mesmo código, o hook pega
   também os dispositivos do jogo.

---

## 5. Overlay: desenhar por cima do jogo

O minimapa não é desenhado "pelo jogo": é desenhado **por nós, por cima da imagem do jogo**, no
último instante antes de ela ir para a tela. Isso se chama **overlay**.

Quem faz o trabalho pesado é a biblioteca **[hudhook](https://github.com/veeenu/hudhook)**. Ela
hooka funções do DirectX 12:

- **`Present`**: a cada frame, antes de chamar o `Present` original, ela desenha a nossa
  interface sobre a imagem pronta do jogo;
- **`ExecuteCommandLists`**: para descobrir a fila de comandos da GPU que o jogo usa e mandar os
  nossos desenhos pela mesma fila;
- **`ResizeBuffers`**: para se ajustar quando a resolução muda.

Ela também troca o **procedimento de janela** do jogo (`SetWindowLongPtrW` com `GWLP_WNDPROC`),
que é a função que recebe as mensagens do Windows (teclas, cliques, movimento do mouse). Assim o
menu recebe teclado e mouse.

### Dear ImGui: interface "modo imediato"

Para desenhar, o hudhook usa o **[Dear ImGui](https://github.com/ocornut/imgui)**, uma biblioteca
de interface muito usada em jogos e ferramentas. Ela é de **modo imediato**: você não cria
componentes que ficam guardados; **a cada frame** você descreve tudo de novo ("desenha um círculo
aqui, um texto ali, um botão lá"), e ela desenha.

É como se o `render()` de um componente React rodasse 60 vezes por segundo sem virtual DOM: o
que você chamou neste frame é o que aparece neste frame. O nosso código implementa o trait
`ImguiRenderLoop` do hudhook, e o hudhook chama os métodos dele em cada frame (seção 9.3).

---

## 6. Injeção e carregamento: como a DLL entra no jogo

**Injetar** uma DLL é fazer um processo que não pediu por ela carregá-la. Existem vários jeitos;
o nosso projeto usa o **[me3](https://github.com/garyttierney/me3)**, o carregador de mods mais
usado hoje para os jogos da FromSoftware.

### O que o me3 faz

Em linhas gerais:

1. Você roda o me3 com um **perfil** (`.me3`), um arquivo de configuração no formato TOML:

   ```toml
   profileVersion = "v1"

   [[supports]]
   game = "eldenring"

   [[natives]]                                  # "natives" = DLLs para carregar
   path = 'target/release/elden_minimap.dll'
   ```

2. O me3 abre o `eldenring.exe` **diretamente**. Pela Steam, o jogo normalmente começa por um
   inicializador que liga o anti-cheat (EasyAntiCheat); o me3 pula esse inicializador. Por isso o
   jogo fica **offline** com mods: sem anti-cheat, ele não se conecta aos servidores.
3. O me3 coloca dentro do processo do jogo a DLL dele (o `me3_mod_host.dll`, que você viu na
   pasta `bin`), e é ela que carrega as DLLs listadas em `[[natives]]`, uma a uma.
4. Ao ser carregada, a nossa DLL recebe o `DllMain` (seção 2) e começa a trabalhar.

Os outros mods do seu perfil (pastas de arquivos, outras DLLs) entram pelo mesmo caminho, por
isso o mod funciona junto com eles: basta listar a DLL no mesmo perfil.

### Por que nada disso mexe na instalação do jogo

O me3 não altera arquivos na pasta do jogo: ele só carrega coisas na memória quando abre o jogo.
Aberto pela Steam, o jogo roda limpo, com o anti-cheat. Foi isso que conferimos quando você
perguntou sobre ban: a pasta `Game` só tinha os arquivos oficiais.

---

## 7. A inicialização do mod, passo a passo

Tudo começa em `src/lib.rs`. Depois do `DllMain`, a thread nova roda `init`:

```
init(module)
 ├─ 1. supported_game()        lê a versão do eldenring.exe (recurso de versão do .exe)
 ├─ 2. se a versão é conhecida:
 │     ├─ espera o sistema de tarefas do jogo existir   (CSTaskImp::wait_for_instance)
 │     └─ registra game::update para rodar todo frame    (run_recurring, FrameBegin)
 ├─ 3. descobre a pasta do jogo e a pasta da DLL
 ├─ 4. cria o minimap.log e lê o minimap.ini
 ├─ 5. Hudhook::builder().with::<ImguiDx12Hooks>(Minimap::new(...)).apply()
 │        └─ instala os hooks do DirectX: daqui para frente, todo frame chama o Minimap
 └─ 6. input::install()        instala os hooks de mouse, teclado e controle
```

Alguns porquês:

- **Por que esperar o `CSTaskImp`?** O jogo tem um sistema de tarefas que roda funções em pontos
  fixos de cada frame. Registrando o `game::update` ali (no começo do frame, `FrameBegin`), a
  leitura dos dados acontece **na própria thread do jogo**, quando nada está mudando no meio. Ler
  de outra thread seria ler dados enquanto o jogo escreve neles.
- **Por que conferir a versão antes?** O projeto compila com `panic = "abort"`: se algo der
  pânico (o equivalente a uma exceção não tratada), o jogo inteiro fecha. Algumas funções do
  fromsoftware-rs entram em pânico em versões desconhecidas. Então, em versão desconhecida, o mod
  nem tenta ler o jogo: só mostra "precisa de atualização" por 20 segundos.

---

## 8. As quatro linhas de execução (threads)

Depois de iniciado, o mod trabalha em quatro lugares ao mesmo tempo:

```
 thread do JOGO (task FrameBegin)          thread de DESENHO (hook do Present)
 ─────────────────────────────────         ───────────────────────────────────────
 game::update()                            Minimap::before_render()
   lê posição, câmera, marcadores            entrada do menu, envia texturas à GPU
   monta um Snapshot ───────► LATEST ──────► Minimap::render()
                            (Mutex)          lê o Snapshot, desenha minimapa/radar/menu
                                                   │ pede janelas do mapa
                                                   ▼
 ganchos de ENTRADA (threads do jogo)      thread do CARREGADOR de mapa (maptiles)
 ─────────────────────────────────         ───────────────────────────────────────
 XInputGetState, GetDeviceState...         recebe pedidos por um canal, lê os arquivos
   detectam L3/R3, zeram a entrada           do jogo, monta a imagem e devolve
   quando o menu está aberto                 pelo outro canal ◄─── poll() no before_render
```

Como threads diferentes não podem mexer no mesmo dado ao mesmo tempo sem proteção, a troca de
informação passa por:

- **`Mutex`** (uma trava): o `LATEST` em `game.rs` guarda o último `Snapshot`. A thread do jogo
  escreve, a de desenho copia. Só uma entra por vez.
- **Canais** (`channel`): o desenho manda pedidos de "janela do mapa" para o carregador, e o
  carregador manda as imagens prontas de volta. Parecido com `postMessage` entre um Web Worker e
  a página.
- **Atômicos** (`AtomicBool`, `AtomicU32`...): números e flags que podem ser lidos e escritos de
  várias threads sem trava, como "o menu está aberto?" (`SUPPRESS` em `input.rs`).

A regra de ouro: **a thread de desenho nunca toca nos objetos vivos do jogo.** Ela só usa a cópia
(o `Snapshot`).

---

## 9. O código, arquivo por arquivo

```
src/
├─ lib.rs        entrada da DLL e inicialização                      (seção 7)
├─ game.rs       leitura do jogo → Snapshot                          (9.1)
├─ maptiles.rs   imagens do mapa, em segundo plano                   (9.2)
├─ archive.rs    abre os arquivos criptografados do jogo             (9.2)
├─ formats.rs    descompressão (Oodle) e texturas (TPF/DDS)          (9.2)
├─ reader.rs     leitor de bytes com checagem de limites             (9.2)
├─ minimap.rs    o render loop: desenha tudo, atalhos, menu          (9.3, 9.4)
├─ input.rs      ganchos de mouse/teclado/controle, atalhos L3/R3    (9.5)
├─ panel.rs      painéis de opções (menu do L3 e painel do radar)    (9.6)
├─ config.rs     minimap.ini                                         (9.7)
├─ mfg.rs        integração com o Map for Goblins                    (9.8)
└─ log.rs        minimap.log                                         (9.7)
```

### 9.1 `game.rs`: ler o jogo

Roda na thread do jogo, uma vez por frame (`update`), e produz um **`Snapshot`**: uma fotografia
simples dos dados que o desenho precisa.

```rust
pub struct Snapshot {
    pub position: [f32; 2],        // onde o jogador está no mapa (metros)
    pub map: Option<MapId>,        // superfície, subterrâneo ou Terra das Sombras
    pub facing: [f32; 2],          // para onde o personagem olha
    pub camera_forward: [f32; 2],  // para onde a câmera olha
    pub fade: f32,                 // tela escurecendo (carregamentos)
    pub hud_visible: bool,         // algum menu do jogo aberto?
    pub boss_fight: bool,          // barra de vida de chefe na tela?
    pub in_cave: bool,             // caverna/catacumba (sem mapa próprio)
    pub graces: Vec<[f32; 2]>,     // graças descobertas por perto
    pub beacons: Vec<Beacon>,      // sinalizadores que você colocou
    pub points: Vec<MapPoint>,     // marcadores do mapa (locais, chefes, itens...)
    pub coop: Vec<CoopPlayer>,     // parceiros de co-op
    pub fragments: u32,            // fragmentos de mapa que você tem
    // ...
}
```

De onde vem cada coisa:

- **Posição**: o mundo do Elden Ring é dividido em **blocos** (como `m60_42_36_00`: área 60, grade
  42×36). A posição do personagem é guardada **relativa ao bloco**. A função `locate` converte
  para coordenadas do mapa inteiro, em metros. Dentro de masmorras "legadas" (castelos, Leyndell),
  o jogo usa coordenadas próprias; a conversão usa uma tabela do próprio jogo
  (`WorldMapLegacyConvParam`), a mesma que o mapa do jogo usa.
- **Câmera e direção**: da matriz da câmera (`CSCamera`) e da matriz de física do personagem.
- **Graças**: a tabela de graças do jogo (`BonfireWarpParam`) diz onde cada uma fica; uma
  **event flag** (um bit que o jogo liga quando algo acontece) diz se você já a descobriu.
- **Marcadores**: a tabela `WorldMapPointParam` é a lista de ícones do mapa do jogo. Cada linha
  tem flags que dizem quando o ícone aparece; o mod aplica **as mesmas regras** do mapa do jogo,
  por isso não mostra spoiler. O Map for Goblins funciona adicionando linhas nessa tabela, e é por
  isso que os itens dele aparecem.
- **Sinalizadores**: não estão num singleton com estrutura conhecida, então são lidos seguindo
  uma **cadeia de ponteiros** com offsets fixos (`MENU_MAP_OWNER`, `OWNER_MAP_VIEW`...), cada
  passo conferindo se o ponteiro não é nulo. É a parte mais dependente da versão do jogo.
- **Co-op**: os outros jogadores não têm posição de bloco preenchida, então a posição deles é
  calculada pela diferença das posições de física em relação a você.
- **Esconder o minimapa**: `fade` (`CSFade`, a tela escurecendo), `hud_visible` (`CSFeManImp`,
  o estado do HUD) e `boss_fight` (barra de chefe visível).

### 9.2 `maptiles.rs` + `archive.rs` + `formats.rs`: as imagens do mapa

O mod **não traz nenhuma imagem do mapa**: ele lê as imagens do mapa do menu direto dos arquivos
do jogo, enquanto o jogo roda.

O mapa do menu é uma grade de **41 × 41 blocos de 256 × 256 pixels**, a 1 pixel por metro. Cada
bloco existe em várias versões (uma para cada combinação de fragmentos de mapa), e um arquivo de
máscara (`.mtmsk`) diz qual versão mostrar conforme os fragmentos que você tem. É assim que a
opção "Mapa completo" desligada esconde o que você ainda não revelou.

O caminho de um bloco, do disco até a tela:

```
Data0.bhd / Data0.bdt ...  arquivos do jogo (dezenas de GB, empacotados e criptografados)
   │ archive.rs: o índice (.bhd) é "decifrado" com a chave pública RSA do jogo (src/keys/*.pem),
   │             o arquivo é achado pelo hash do caminho, e trechos com AES-128 são decifrados
   ▼
71_maptile.tpfbdt          o pacote com todos os blocos do mapa
   │ formats.rs: cada bloco está comprimido (DCX/Kraken); quem descomprime é o Oodle,
   │             usando a DLL do próprio jogo (oo2core_6_win64.dll)
   ▼
TPF → DDS                  um contêiner de texturas → uma textura comprimida para GPU (BC7/DXT1)
   │ maptiles.rs: o crate texture2ddecoder transforma em pixels RGBA
   ▼
"janela" de blocos         os blocos em volta do jogador, costurados numa imagem só
   │ canal → before_render: render_context.load_texture / replace_texture
   ▼
textura na GPU             que o minimapa desenha
```

Há três tipos de janela (`WindowKind`):

| Tipo | Blocos | Resolução | Usada em |
| --- | --- | --- | --- |
| `Near` | 3 × 3 (768 m) | 1 m/pixel | minimapa |
| `Wide` | 9 × 9 (2,3 km) | 2 m/pixel | radar até 800 m |
| `Whole` | 41 × 41 (o mapa todo) | 8 m/pixel | radar acima de 800 m |

O carregador roda numa thread própria (`Loader::spawn`), porque decodificar texturas é pesado e
travaria o desenho. Um detalhe de engenharia: o hudhook não libera a memória usada para enviar
cada textura, então o mod só pede uma janela nova quando o jogador chega **perto da borda** da
atual (`WINDOW_MARGIN`), e não a cada passo.

### 9.3 `minimap.rs`: o render loop

O `Minimap` implementa o trait `ImguiRenderLoop` do hudhook. "Trait" em Rust é parecido com
uma `interface` do TypeScript: o hudhook chama estes métodos, e nós os implementamos.

| Método | Quando o hudhook chama | O que o mod faz |
| --- | --- | --- |
| `initialize` | uma vez, no primeiro frame | carrega a fonte (Georgia) e as imagens (moldura, seta, ícones) |
| `before_render` | todo frame, antes de desenhar | escala da fonte, cursor, entrada do menu e controle, envia texturas novas do mapa |
| `render` | todo frame | atalhos de teclado, menu, lê o `Snapshot`, decide o que mostrar e desenha |
| `before_wnd_proc` | a cada mensagem da janela | guarda a janela do jogo (para converter a posição do mouse) |
| `message_filter` | a cada mensagem da janela | com o menu aberto, impede que teclado e mouse cheguem ao jogo |

O `render`, resumido:

```
render(ui)
 ├─ teclas: F7 (mostrar), F8 (zoom), Insert (menu), F6 (radar)
 ├─ se o menu está aberto: options_window(ui)
 ├─ snapshot = game::LATEST (cópia)
 ├─ update(snapshot)      câmera, pedidos de janela do mapa, rastro
 ├─ seta: gira suavemente até a direção do personagem
 ├─ alpha: aparece/some suavemente (menus, carregamento, cavernas, chefes)
 ├─ zoom e opacidade ativos: os do minimapa ou os do radar
 └─ draw(ui, snapshot)    desenha tudo
```

### 9.4 A matemática do minimapa

O desenho todo gira em torno de uma ideia: **transformar uma posição do mundo numa posição da
tela**. Três passos:

1. **Relativo ao jogador**: `d = ponto − posição do jogador` (em metros).
2. **Girar pela câmera**: o mapa gira com a câmera, então o que a câmera olha fica "para cima".
   Com os vetores "direita" (`r`) e "frente" (`f`) da câmera no chão:

   ```rust
   fn to_screen(&self, [dx, dz]: [f32; 2]) -> [f32; 2] {
       let [rx, rz] = self.camera_right;
       let [fx, fz] = self.camera_forward;
       [dx * rx + dz * rz, -(dx * fx + dz * fz)]   // x da tela, y da tela (y cresce para baixo)
   }
   ```

   É uma rotação 2D escrita com produtos escalares: quanto do deslocamento vai na direção
   "direita" da câmera vira x da tela, e quanto vai na direção "frente" vira y (com sinal trocado,
   porque na tela o y cresce para baixo). Com "Girar com a câmera" desligado, os vetores ficam
   fixos em Leste e Norte.
3. **Escalar**: `pixels por metro = raio do disco / zoom`. Zoom de 80 m num disco de 96 pixels de
   raio dá 1,2 pixels por metro.

**O disco do mapa** é desenhado como um leque de 72 triângulos finos saindo do centro
(`draw_map`). Para cada ponta de triângulo, o código faz a conta **ao contrário** (`to_world`:
tela → mundo) e descobre qual ponto da textura do mapa vai ali (as coordenadas UV). Assim a
imagem gira e dá zoom sem precisar recriar a textura, e o leque recorta o mapa num círculo.

Por cima do disco, em ordem: escurecimento da borda, rastro, marcadores, graças, sinalizadores
(os que estão longe ficam presos na borda, apontando a direção), co-op, letras N/L/S/O (em
`bearing`, que aplica o mesmo `to_screen` a uma direção), a seta do personagem e a moldura.

**O radar grande** é o mesmo desenho com outros números: centro da tela em vez do canto, raio
maior, zoom de 200 m a 8 km, a janela `Wide` ou `Whole` em vez da `Near`, um aro dourado no lugar
da moldura e o painel ao lado.

### 9.5 `input.rs`: mouse, teclado e controle

Esta foi a parte que mais deu trabalho, porque o jogo **luta** pela entrada:

- ele lê mouse e teclado pelo **DirectInput**, e não pelas mensagens da janela que o hudhook
  repassa ao ImGui;
- ele **recentraliza o cursor** a cada frame (`SetCursorPos`), para a câmera girar com o mouse;
- ele lê o controle pelo **XInput** (no seu caso, um controle de PlayStation que a Steam converte
  para XInput).

Os ganchos instalados por `install()`:

| Função hookada | O que o mod faz nela |
| --- | --- |
| `SetCursorPos` | com o menu aberto, vira "não faz nada" (o cursor fica livre) |
| `ClipCursor` | com o menu aberto, solta o cursor da área da janela |
| `GetDeviceState` / `GetDeviceData` (DirectInput) | com o menu aberto, o jogo recebe tudo zerado; o movimento e os cliques do mouse vão para o menu |
| `SetCooperativeLevel` (DirectInput) | só registra no log como o jogo configura o mouse |
| `XInputGetState` (+ a versão Ex) | guarda o estado do controle, detecta L3/R3 segurados, esconde botões do jogo quando preciso |

A chave é o `SUPPRESS`: um booleano atômico que diz "o jogo não deve receber entrada agora".
Todos os ganchos olham para ele.

**Os atalhos L3/R3** (`filter_for_game`) rodam **dentro do gancho do XInput**, a cada leitura do
jogo. Para um atalho de um botão só:

```
apertou L3          → o jogo NÃO vê o L3 (o mod segura o botão)
  soltou antes de ½ s → o mod "repassa" um L3 por 80 ms: o jogo agacha normalmente
  segurou ½ s         → dispara o atalho (abre o menu); o jogo nunca vê esse L3
```

**O direcional do radar**: com o radar visível, `set_stripped_buttons` tira o direcional do
estado que o jogo recebe, para ele não trocar magias e itens enquanto você mexe no painel.

**O mouse no menu**: o `before_render` lê a posição real do cursor do Windows (`GetCursorPos`),
converte para a resolução do jogo e entrega ao ImGui. Se o cursor estiver preso, usa o movimento
que o DirectInput ia entregar ao jogo.

Duas lições que viraram regra, porque cada uma foi um bug de verdade:

1. **Guardar o estado do controle por índice e sempre o mais recente.** Quando o mod "segurava"
   um estado apertado depois de você soltar, o ImGui achava que o botão continuava apertado e
   repetia a navegação: um toque andava várias opções.
2. **Ler o controle de dentro do gancho**, e não chamando o XInput por conta própria. Na primeira
   versão o mod lia o controle sozinho e não enxergava nada; capturando o estado que o próprio
   jogo recebe (que, no seu caso, chega convertido pela Steam), funcionou.

### 9.6 `panel.rs`: os painéis de opções

O menu do L3 e o painel do radar são **o mesmo código**, alimentado por dados:

- **`Setting`**: um `enum` com cada opção (Tamanho, Zoom, Itens, Chefes...). Cada uma sabe seu
  nome (`label`), como mostrar o valor (`value`), o que fazer com esquerda/direita (`adjust`) e
  com A/Enter/clique (`activate`).
- **`Entry`**: uma linha da lista, que é um título de seção (`Header`) ou uma opção (`Item`). As
  listas `OPTIONS_MENU` e `RADAR_PANEL` são só arrays dessas linhas.
- **`Nav`**: a navegação pelo controle. Recebe os botões de cada frame e devolve eventos
  (`NavEvent::Adjust`, `Activate`, `Back`), cuidando da repetição ao segurar.
- **`Panel`**: mede (`measure`) e desenha (`draw`) o painel no estilo dourado, e devolve o
  retângulo de cada linha. O menu usa esses retângulos para colocar botões invisíveis do ImGui
  (`invisible_button`) por cima de cada linha, e é assim que o mouse funciona.

Para criar uma opção nova, você adiciona um valor ao `enum Setting`, preenche os `match` de
`label`/`value`/`adjust` e coloca o item na lista. Ela aparece no menu (e no radar, se quiser),
com controle, teclado e mouse funcionando.

### 9.7 `config.rs` e `log.rs`

- **`config.rs`**: o struct `Config` com todas as opções e os valores padrão. `load` lê o
  `minimap.ini` linha a linha (`chave = valor`, ignorando comentários com `;`), e `save` reescreve
  o arquivo inteiro com comentários em português. As opções são gravadas quando você fecha o menu
  ou o radar.
- **`log.rs`**: um arquivo `minimap.log` recriado a cada vez que o jogo abre, com a macro `log!`
  (como um `console.log` que escreve em arquivo). Registra a inicialização, os ganchos instalados,
  os dispositivos detectados, abrir e fechar do menu e do radar, e erros.

### 9.8 `mfg.rs`: Map for Goblins

Integração com o mod Map for Goblins. A versão DLL dele (a partir da 2.1.6) expõe uma pequena
API para outros mods lerem os marcadores. O `mfg.rs` procura a DLL dele no processo, chama essa
API e carrega os ícones dele num "atlas" (uma textura com vários ícones lado a lado). Sem o mod,
tudo isso simplesmente não faz nada.

---

## 10. A vida de um frame

Juntando tudo, o que acontece em ~16 milissegundos (1/60 de segundo), com o minimapa aberto:

```
1. Thread do jogo, início do frame (FrameBegin)
   └─ game::update() → lê posição, câmera, marcadores → LATEST = Snapshot novo

2. O jogo lê a entrada
   └─ XInputGetState → nosso gancho: guarda o estado, confere L3/R3, tira o direcional se preciso

3. O jogo atualiza o mundo e monta a imagem na GPU

4. O jogo chama Present → cai no hudhook
   ├─ before_render: escala da fonte, entrada do menu/controle, recebe janelas do mapa prontas
   │                 e as envia à GPU
   ├─ render: copia o Snapshot, atualiza a câmera e o rastro, pede janelas novas se preciso,
   │          desenha o disco do mapa, marcadores, letras, seta, moldura (e menu/radar)
   ├─ o ImGui transforma tudo isso em triângulos e o hudhook manda para a GPU
   └─ chama o Present original → a imagem com o minimapa vai para a tela

5. Em paralelo, se foi pedida uma janela nova, o carregador lê e decodifica os blocos
   e devolve a imagem pelo canal (ela entra num frame seguinte)
```

---

## 11. Rust para quem vem de TypeScript

Algumas coisas que aparecem o tempo todo no código:

| Rust | O que é | Parecido em TypeScript |
| --- | --- | --- |
| `struct` | um tipo com campos | `interface` + objeto |
| `enum` com dados | um valor que é uma de várias formas | união discriminada (`type A = {kind: "x"} \| ...`) |
| `match` | "switch" que obriga a tratar todos os casos | `switch` com checagem exaustiva |
| `Option<T>` | um valor que pode não existir (`Some(x)` ou `None`) | `T \| undefined` |
| `Result<T, E>` | sucesso (`Ok`) ou erro (`Err`) | `try/catch`, mas como valor de retorno |
| `?` no fim de uma expressão | "se for `None`/`Err`, retorna já" | um `if (!x) return` automático |
| `trait` | conjunto de métodos que um tipo implementa | `interface` com métodos |
| `&` / `&mut` | empréstimo de leitura / de escrita | passar a referência de um objeto |
| `unsafe` | trecho onde o compilador não consegue garantir a segurança da memória | (não existe; JS é sempre "seguro") |
| `Mutex`, `Atomic*` | dados compartilhados entre threads | (JS tem uma thread só; o mais próximo são Workers) |
| `cargo` | gerenciador de pacotes e build | `npm` |
| `Cargo.toml` | dependências e configuração | `package.json` |
| crate | um pacote | pacote do npm |

**Sobre o `unsafe`**: o Rust normalmente impede erros de memória em tempo de compilação. Mas
para ler a memória do jogo, seguir ponteiros e hookar funções, não há como o compilador provar
que está tudo certo. Esses trechos ficam marcados como `unsafe`, quase sempre com um comentário
`// SAFETY:` explicando por que aquilo é seguro. É exatamente onde mora o risco de derrubar o
jogo, e é onde vale ler com mais atenção.

---

## 12. Glossário

| Termo | Significado |
| --- | --- |
| **Processo** | um programa em execução, com memória própria |
| **Thread** | uma linha de execução dentro de um processo; várias rodam ao mesmo tempo |
| **Frame** | uma volta do loop do jogo; 60 por segundo no Elden Ring |
| **GPU** | a placa de vídeo |
| **DirectX 12** | a API gráfica que o jogo usa para falar com a GPU |
| **Present** | a função que mostra o frame pronto na tela; onde o overlay entra |
| **Swap chain** | os buffers de imagem que se alternam na tela |
| **DLL** | biblioteca de código carregada para dentro de um processo |
| **DllMain** | a função que o Windows chama ao carregar uma DLL |
| **Injeção** | fazer um processo carregar uma DLL que ele não pediu |
| **me3** | o carregador de mods que injeta as DLLs listadas no perfil |
| **Hook / detour** | desviar uma função para o seu código antes (ou no lugar) da original |
| **Trampolim** | o caminho para chamar a função original depois de hookada |
| **MinHook** | a biblioteca que faz os hooks |
| **vtable** | a tabela de funções de um objeto (COM/C++) |
| **COM** | o modelo de objetos do Windows usado pelo DirectX e pelo DirectInput |
| **Overlay** | interface desenhada por cima do jogo |
| **hudhook** | a biblioteca que hooka o DirectX e roda o ImGui |
| **Dear ImGui** | biblioteca de interface em modo imediato |
| **Ponteiro** | uma variável que guarda um endereço de memória |
| **Offset** | a distância de um campo a partir do começo de um struct |
| **Singleton** | um objeto único do jogo (câmera, personagens, parâmetros...) |
| **DLRF** | o sistema de reflexão do motor da FromSoftware que lista os singletons por nome |
| **Param** | as tabelas de dados do jogo (graças, ícones do mapa, conversões...) |
| **Event flag** | um bit que o jogo liga quando algo acontece (achou uma graça, matou um chefe) |
| **Bloco (block)** | um pedaço do mundo, como `m60_42_36_00` |
| **Textura** | uma imagem carregada na GPU |
| **UV** | coordenadas dentro de uma textura (de 0 a 1) |
| **BC7 / DXT1** | formatos de textura comprimida para GPU |
| **Oodle / Kraken** | a compressão que o jogo usa nos arquivos |
| **EasyAntiCheat (EAC)** | o anti-cheat; desligado quando o jogo abre pelo me3 |

---

## 13. Como estudar o código daqui para frente

Uma ordem de leitura que vai do mais simples ao mais delicado:

1. **`config.rs`**: Rust "comum", sem nada de jogo. Bom para se acostumar com `struct`,
   `match`, `Option` e leitura de arquivo.
2. **`panel.rs`**: interface com dados e ImGui, sem `unsafe`. Tente adicionar uma opção nova.
3. **`lib.rs`**: a inicialização inteira em ~120 linhas.
4. **`minimap.rs`**: comece por `render` e `draw`, depois `to_screen` e `draw_map`.
5. **`game.rs`**: leitura do jogo; aqui aparecem os singletons, params e event flags.
6. **`maptiles.rs`**, depois `archive.rs` e `formats.rs`: formatos de arquivo e threads.
7. **`input.rs`**: por último. É a parte mais "baixo nível", com ganchos, vtables e atômicos.

Experimentos para entender mexendo (sempre num branch, compilando sem avisos e testando no jogo):

- Mudar a cor de um tipo de marcador em `draw_points` (`minimap.rs`) e ver no jogo.
- Adicionar ao menu uma opção "Tamanho da seta" (`panel.rs` + `config.rs` + `draw_arrow`).
- Escrever no `minimap.log` a posição do jogador a cada 5 segundos (`log!` em `render`) e andar
  pelo mapa olhando os números mudarem.
- Trocar as letras N/L/S/O por N/E/S/W numa opção de idioma.

E sempre que uma mudança não funcionar no jogo sem dar erro de compilação, confira as
**invariantes** no `CLAUDE.md` do projeto: quase todo problema cai numa delas.
