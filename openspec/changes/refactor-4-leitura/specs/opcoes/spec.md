## ADDED Requirements

### Requirement: Opção definida uma vez
Cada opção do mod SHALL ter a chave do ini, o rótulo, os limites, o passo e o formato do valor
definidos num único lugar, usado pela leitura do ini, pela gravação do ini, pelo menu de
opções e pelo painel do radar.

#### Scenario: Opção nova de ligar/desligar
- **WHEN** uma opção é acrescentada à tabela e listada num painel
- **THEN** ela é lida do ini, gravada no ini com seu comentário e aparece no painel, sem
  outro código específico para ela

### Requirement: Mesmos limites no ini e no menu
O valor de uma opção numérica SHALL obedecer aos mesmos limites quando vem do `minimap.ini` e
quando é ajustado pelo menu ou pelo painel do radar.

#### Scenario: Margem acima de 400
- **WHEN** o ini tem `margin = 600` e o jogador ajusta a margem pelo menu em um passo
- **THEN** o valor muda em um passo a partir de 600, sem ser cortado para 400

#### Scenario: Valor fora do limite no ini
- **WHEN** o ini tem um valor numérico fora dos limites da opção
- **THEN** o valor usado é o limite mais próximo

### Requirement: Ini existente continua válido
O mod SHALL ler um `minimap.ini` gravado por versões anteriores com o mesmo resultado: mesmas
chaves, mesmos nomes de valores, mesmos sinônimos de verdadeiro e falso.

#### Scenario: Ini da versão anterior
- **WHEN** o mod carrega um ini gravado antes desta mudança
- **THEN** todas as opções ficam com os mesmos valores que tinham

#### Scenario: Chave desconhecida ou valor inválido
- **WHEN** o ini tem uma chave que o mod não conhece ou um valor que não pode ser interpretado
- **THEN** a linha é ignorada, as demais opções são carregadas e o padrão vale para a opção
  inválida

### Requirement: Opções gravadas ao fechar
O mod SHALL gravar as opções no `minimap.ini` ao fechar o menu de opções e ao fechar o radar
expandido, regenerando os comentários do arquivo.

#### Scenario: Mudar o zoom do radar pelo painel
- **WHEN** o jogador muda o zoom no painel do radar e fecha o radar
- **THEN** o `minimap.ini` passa a ter o novo `big_map_zoom`

### Requirement: Opção compartilhada entre menu e painel do radar
Uma opção listada no menu de opções e no painel do radar SHALL mostrar o mesmo valor e reagir
do mesmo jeito aos ajustes nos dois lugares.

#### Scenario: Desligar itens pelo painel do radar
- **WHEN** o jogador desliga "Itens" no painel do radar e depois abre o menu de opções
- **THEN** "Itens" aparece como "Não" no menu

### Requirement: Textos em português
Os rótulos das opções, os valores mostrados e os comentários do ini SHALL estar em português.

#### Scenario: Valor de ligar/desligar
- **WHEN** uma opção de ligar/desligar é mostrada num painel
- **THEN** o valor aparece como "Sim" ou "Não"
