## Context

`Config` é um struct com 27 campos públicos, lido por todo o desenho (`config.rotate`,
`config.zoom`...). O `panel::Setting` é um `enum` com um `match` por comportamento. Os dois
descrevem as mesmas opções sem ligação entre si. As teclas e combinações de controle
(`toggle_key`, `menu_pad`...) estão no ini mas não no menu.

## Goals / Non-Goals

**Goals:**
- Uma opção nova (liga/desliga ou numérica) se acrescenta em dois lugares: o campo em
  `Config` e uma linha na tabela.
- Limites, passo e texto de cada opção definidos uma vez.
- O ini gerado continua legível, com os comentários de hoje.

**Non-Goals:**
- Trocar o formato do ini ou usar `serde`/crate de ini: o formato é simples e o arquivo é
  editado à mão por jogadores.
- Pôr teclas e combinações de controle no menu (seria funcionalidade nova).
- Macro procedural para gerar o `Config`.

## Decisions

**Manter o struct `Config` com campos nomeados e descrever as opções numa tabela com funções
de acesso.** O desenho continua lendo `config.zoom` direto, com checagem do compilador. Cada
linha da tabela:

```rust
Opt {
    key: "zoom",                      // chave do ini
    label: "Zoom",                    // rótulo no menu
    comment: "Zoom: metros do centro até a borda.",
    kind: Kind::Number {
        get: |c| &mut c.zoom,
        range: ZOOM_MIN..=ZOOM_MAX,
        step: Step::Add(10.0),        // BigZoom usa Step::Mul(1.25)
        show: |v| format!("{v:.0} m"),
        ini_decimals: 0,
    },
}
```

`Kind` tem `Toggle { get }`, `Number { ... }`, `Choice { ... }` (canto), `Key { get }` e
`PadCombo { get }`. Alternativa descartada: `macro_rules!` gerando struct e tabela juntos;
economiza o campo, mas os erros de compilação ficam difíceis de ler para quem não é de Rust.

**`Setting` continua existindo como identificador** (os painéis `RADAR_PANEL` e `OPTIONS_MENU`
listam quais opções mostram), mas `label`, `value`, `toggle`, `adjust` e `has_arrows` viram
consultas à tabela. `Visible`, `Reset` e `Close` não são do ini e ficam como casos à parte.

**Ini gerado a partir da tabela, em seções.** A ordem e os comentários de hoje são mantidos
por uma lista de seções (`Minimapa`, `Marcadores`, `Teclas`, `Controle`, `Radar`) com texto
fixo de cabeçalho. Um teste compara o ini gerado com o atual, linha a linha, para garantir
que o arquivo não muda (fora a faixa da margem no comentário, se houver).

**Margem de 0 a 1000 nos dois lugares.** O limite do ini (1000) prevalece para não cortar o
valor de quem já configurou acima de 400.

**`Vec2` próprio**: `struct Vec2 { x: f32, y: f32 }` com `Add`, `Sub`, `Mul<f32>`, `length`,
`normalized() -> Option<Vec2>` e conversão de/para `[f32; 2]` (o ImGui usa arrays). Alternativa
descartada: crate `glam`, dependência grande para cinco operações.

**Idioma dos comentários.** Português nos arquivos do mod, traduzindo ao tocar. Os três
arquivos vindos do projeto original sem alteração de lógica (`archive.rs`, `formats.rs`,
`reader.rs`) ficam em inglês para facilitar comparar com a cópia em `..\referencias`.

## Risks / Trade-offs

- [Um ini existente ser lido diferente] → teste de leitura com um ini de exemplo cobrindo
  todas as chaves e teste de igualdade do ini gerado.
- [Funções de acesso (`fn(&mut Config) -> &mut f32`) parecerem estranhas para quem vem de
  TypeScript] → equivalem a um "lens"; comentário curto no topo da tabela explicando.
- [`Vec2` tocar muitas linhas de desenho] → commit separado, só mecânico, depois da tabela.
