## 1. Proteger o comportamento atual

- [ ] 1.1 Criar o branch `refactor/4-leitura`
- [ ] 1.2 Teste com um ini de exemplo cobrindo todas as chaves (valores diferentes do padrão, sinônimos de verdadeiro/falso, comentário no fim da linha, chave desconhecida)
- [ ] 1.3 Teste guardando o texto exato do ini gerado hoje com os padrões (referência para a comparação depois da tabela)

## 2. Tabela de opções

- [ ] 2.1 Tipos `Opt`, `Kind` (`Toggle`, `Number`, `Choice`, `Key`, `PadCombo`) e `Step` (`Add`, `Mul`) em `config.rs`, com o comentário explicando as funções de acesso
- [ ] 2.2 Preencher a tabela com as opções atuais, copiando limites, passos e comentários de hoje
- [ ] 2.3 Margem de 0 a 1000 na tabela (um limite só)
- [ ] 2.4 `Config::load` percorrendo a tabela no lugar do `match`
- [ ] 2.5 `Config::save` gerando o ini por seções a partir da tabela; os testes de 1.2 e 1.3 passam
- [ ] 2.6 `Setting::label`, `value`, `adjust`, `activate` e `has_arrows` consultando a tabela; `Visible`, `Reset` e `Close` como casos à parte
- [ ] 2.7 Testes: ajuste nos limites de cada opção numérica, zoom do radar em proporção, canto em ciclo, margem acima de 400

## 3. Vec2

- [ ] 3.1 `vec2.rs` com `Vec2`, operadores, `length`, `normalized` e conversões de/para `[f32; 2]`; testes
- [ ] 3.2 Usar em `ui/view.rs` e `ui/draw.rs` (projeção, borda, seta, co-op)
- [ ] 3.3 Usar nas posições e direções do `Snapshot` e em `game/coords.rs`
- [ ] 3.4 Remover `length`, `normalize` e `distance_squared` soltos

## 4. Comentários e documentação

- [ ] 4.1 Traduzir para português os comentários dos arquivos do mod (fora `archive.rs`, `formats.rs`, `reader.rs`)
- [ ] 4.2 Corrigir comentários desatualizados encontrados no caminho (ex.: "perto e larga" para três janelas)
- [ ] 4.3 `CLAUDE.md`: tabela de arquivos final, como acrescentar uma opção (campo + linha na tabela), testes
- [ ] 4.4 README: conferir se a descrição das opções e limites continua correta

## 5. Fechamento

- [ ] 5.1 `cargo build --release`, `cargo clippy --release`, `cargo fmt --check`, `cargo test` limpos
- [ ] 5.2 Teste no jogo pelo dono: abrir o jogo com o ini antigo e conferir as opções; mudar cada tipo de opção pelo menu (controle, teclado e mouse) e pelo painel do radar; "Restaurar padrões"; fechar e conferir o `minimap.ini` gravado
