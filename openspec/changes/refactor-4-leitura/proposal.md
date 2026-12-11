## Why

Acrescentar uma opção hoje mexe em 10 lugares: em `config.rs` o campo, o padrão, o `match` de
leitura, o texto do ini e os argumentos do `format!`; em `panel.rs` o `enum`, o rótulo, o
valor, o ajuste e as setas. Os limites são escritos duas vezes e já divergem: a margem aceita
até 1000 no ini e até 400 no painel, então um valor do ini é cortado no primeiro ajuste pelo
menu. Além disso, a aritmética de pontos (`[a[0] - b[0], a[1] - b[1]]`) se repete por todo o
desenho e os comentários misturam inglês (do projeto original) e português.

## What Changes

- Tabela única de opções: cada opção descrita uma vez (chave do ini, rótulo, tipo, limites,
  passo, formato do valor, comentário do ini). `config` e `panel` passam a ler dessa tabela.
- Limites iguais no ini e no menu; a margem passa a aceitar de 0 a 1000 nos dois.
- Tipo `Vec2` pequeno e interno (sem dependência nova) para posições e direções.
- Comentários em português nos arquivos do mod; `CLAUDE.md` atualizado com a estrutura final.

O `minimap.ini` continua com as mesmas chaves e valores: um ini existente é lido igual. A
única mudança visível é a margem poder passar de 400 pelo menu.

## Capabilities

### New Capabilities
- `opcoes`: definição das opções do mod, seus limites, e como aparecem no ini, no menu e no
  painel do radar.

### Modified Capabilities

Nenhuma.

## Impact

- `src/config.rs`, `src/ui/panel.rs`, `src/ui/menu.rs`; `src/ui/view.rs` e `src/ui/draw.rs`
  (`Vec2`); `src/game/` (posições).
- Comentários em todos os arquivos tocados; `CLAUDE.md`.
- Nenhuma dependência nova.
- Depende de `refactor-2-arquitetura`; independente de `refactor-3-desempenho` (pode vir
  antes ou depois dela).
