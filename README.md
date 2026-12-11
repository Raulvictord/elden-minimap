# Elden Minimap

Minimapa para Elden Ring (PC, offline), carregado pelo [me3](https://github.com/garyttierney/me3).

Baseado em **[kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap)** (MIT,
© 2026 kubilaiswf — veja `LICENSE` e `package/THIRD-PARTY-NOTICES.txt`). O mapa, a leitura
do jogo, os marcadores, os sinalizadores e o co-op vêm de lá.

Acréscimos deste projeto:

- Menu de opções dentro do jogo (**INSERT**). As mudanças valem na hora e são gravadas no
  `minimap.ini` quando você fecha o menu ou clica em "Salvar agora".
- Opacidade, zoom contínuo (20–160 m) além do atalho F8, canto da tela (inclusive inferior
  esquerdo, estilo GTA).
- Mostrar/ocultar marcadores por categoria: itens, chefes, NPCs/invasões, locais, graças,
  sinalizadores.
- Rosa dos ventos e textos em português (N / L / S / O).

## Teclas

| Tecla  | Ação                       |
| ------ | -------------------------- |
| F7     | Mostrar / ocultar          |
| F8     | Zoom: 40 / 80 / 160 m      |
| INSERT | Menu de opções             |
| F6     | Radar expandido            |

## Radar expandido

O minimapa grande no centro da tela, semitransparente, sem parar o jogo: dá para andar e lutar
com ele aberto. Zoom de 200 m até 8 km de raio (o mapa inteiro tem ~10,5 km de lado), mudando
em proporção (×1,25 por toque). Usa três texturas do mapa:

- até 800 m: 9×9 blocos (2,3 km) a 2 m/pixel em volta de você;
- acima disso: o mapa inteiro (41×41 blocos) a 8 m/pixel, montado uma vez em segundo plano
  quando o radar abre;
- enquanto a certa carrega, mostra a outra (ou a do minimapa).

Os marcadores acompanham o zoom: com o mapa inteiro na tela, todos aparecem.

## Menu de opções

Segure **L3** (ou INSERT) — mesmo visual do painel do radar, com seções Minimapa, Radar
grande, Marcadores e Esconder automaticamente.

- Controle: direcional escolhe e muda, **A** confirma, **B** ou **Start** fecha.
- Teclado: setas, Enter, Esc.
- Mouse: passar por cima escolhe; clique à esquerda/direita do valor diminui/aumenta; clique no
  nome liga/desliga; rodinha ajusta.

## Controle

- Segure **L3** por meio segundo para abrir/fechar o menu de opções (`menu_pad` no ini).
- Segure **R3** por meio segundo para abrir/fechar o radar expandido (`big_map_pad`).
- Sem conflito com o jogo: enquanto o botão está apertado o jogo não o vê. Soltando antes de
  meio segundo, a DLL repassa um toque normal (agachar / travar a mira funcionam, só que no
  soltar). Isso vale para atalhos de um botão só; combinações de vários botões não são escondidas.
- Painel ao lado do radar: **cima/baixo** escolhe a opção, **esquerda/direita** muda o valor
  (tamanho, zoom e opacidade aumentam/diminuem; as outras ligam/desligam). Com o radar visível,
  o jogo não recebe o direcional (que troca magias/itens); o resto do controle funciona normal.
  As mudanças são gravadas no `minimap.ini` ao fechar o radar.
- No menu: direcional ou analógico esquerdo navega, **A** confirma, **B** volta, **Start** fecha.
- Com o menu aberto o jogo não recebe controle, teclado nem mouse.

## Como o mouse e o controle funcionam no menu

O jogo lê teclado/mouse por DirectInput e o controle por XInput, e fica recentralizando o
cursor. Com o menu aberto, `src/input.rs` intercepta essas leituras: o jogo recebe "nada" e o
ImGui recebe o mouse e o controle. Com o menu fechado, tudo passa direto.

O `minimap.log` (ao lado da DLL) registra quais interceptações foram instaladas e como o jogo
configura o mouse — é o primeiro lugar a olhar se algo não funcionar.

## Versão do jogo

Só lê o jogo na **2.7.2.0** (e 2.7.2.1 JP). Em outra versão mostra "precisa de atualização"
por 20 s e fica fora do caminho, em vez de arriscar um crash.

## Instalar (release)

1. Baixe o `elden-minimap-vX.Y.Z.zip` da página de releases e extraia a pasta `elden-minimap`.
2. Abra o jogo com o perfil: dois cliques em `elden-minimap.me3` (me3 instalado) ou
   `me3 launch --profile caminho\para\elden-minimap.me3` (me3 portátil).

Jogue sempre offline com mods: o me3 abre o jogo sem o anti-cheat.

## Compilar e rodar

Precisa do [Rust](https://rustup.rs) (toolchain MSVC), do Visual Studio Build Tools com C++ e do
[me3](https://github.com/garyttierney/me3).

```
cargo build --release
me3 launch --profile minimap.me3
```

O `minimap.me3` carrega `target/release/elden_minimap.dll`. O `minimap.ini` e o `minimap.log`
são criados ao lado da DLL. Compile com o jogo fechado (o Windows trava a DLL enquanto ele está
aberto).

Para usar junto de outros mods, adicione a DLL ao perfil `.me3` deles:

```toml
[[natives]]
path = 'C:\caminho\para\elden-minimap\target\release\elden_minimap.dll'
```

## Publicar uma versão

O workflow `.github/workflows/release.yml` compila e publica sozinho quando recebe uma tag:

```
git tag -a v0.2.0 -m "Notas desta versão"
git push origin v0.2.0
```

A mensagem da tag vira as notas da release. O zip leva a DLL, o perfil `elden-minimap.me3`,
o README, a licença e os créditos.

## Créditos

- [kubilaiswf's Minimap](https://github.com/kubilaiswf/kubilaiswf-minimap) (MIT), o projeto
  em que este se baseia: mapa, leitura do jogo, marcadores, sinalizadores e co-op. Os créditos
  dele (fromsoftware-rs, hudhook, Map for Goblins e outros) estão no README original e em
  `package/THIRD-PARTY-NOTICES.txt`.
