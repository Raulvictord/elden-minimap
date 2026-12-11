## ADDED Requirements

### Requirement: Arquivos do jogo inválidos não derrubam o jogo
O mod SHALL tratar qualquer arquivo do jogo truncado, corrompido ou em formato inesperado como
erro recuperável: o erro vai para o `minimap.log` e o recurso afetado fica indisponível, sem
pânico.

#### Scenario: Faixa criptografada além do fim do arquivo
- **WHEN** o cabeçalho de um arquivo lista uma faixa AES que passa do tamanho do arquivo
- **THEN** a leitura devolve erro e o jogo continua rodando

#### Scenario: Tile com DDS truncado
- **WHEN** um tile do mapa tem um DDS menor que o cabeçalho esperado
- **THEN** a célula é desenhada com a cor de mapa vazio e os outros tiles carregam normalmente

#### Scenario: Tamanho descompactado absurdo
- **WHEN** um arquivo DCX declara um tamanho descompactado acima do teto definido
- **THEN** o arquivo é recusado sem tentar alocar esse tamanho

### Requirement: Memória do jogo lida por offsets fixos é conferida
O mod SHALL ler a cadeia de ponteiros dos sinalizadores do mapa de forma que um endereço
inválido resulte em lista vazia de sinalizadores, não em violação de acesso.

#### Scenario: Ponteiro inválido na cadeia
- **WHEN** um dos ponteiros da cadeia aponta para memória não legível
- **THEN** o minimapa não mostra sinalizadores e o jogo continua rodando

#### Scenario: Cadeia válida
- **WHEN** o jogador tem sinalizadores colocados no mapa em que está
- **THEN** eles aparecem no minimapa com o mesmo número que o jogo mostra

### Requirement: Dados de outras DLLs têm limites
O mod SHALL recusar ícones do Map for Goblins com dimensões acima do teto definido e SHALL
limitar o tamanho descompactado de cada ícone.

#### Scenario: Ícone com dimensões enormes
- **WHEN** a API do Map for Goblins devolve um ícone de 65535x65535
- **THEN** o ícone é ignorado, os demais são carregados e nada é alocado para ele

### Requirement: Ganchos sem função original apenas repassam
Um gancho de entrada SHALL nunca chamar um endereço nulo: sem a função original conhecida,
ele devolve o resultado neutro daquela API.

#### Scenario: Gancho chamado sem trampolim
- **WHEN** o desvio de uma API é executado e o trampolim correspondente não foi gravado
- **THEN** o desvio devolve o valor neutro da API sem chamar ponteiro nulo
