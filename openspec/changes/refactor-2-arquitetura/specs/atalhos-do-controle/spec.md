## ADDED Requirements

### Requirement: Atalho de um botão segurado dispara e fica escondido do jogo
Quando um atalho configurado com um único botão (padrão: L3 para o menu, R3 para o radar) é
segurado por 500 ms, o mod SHALL disparar o atalho uma vez, e o jogo SHALL não receber esse
botão em nenhum momento enquanto ele estiver apertado.

#### Scenario: Segurar L3
- **WHEN** o jogador segura L3 por 500 ms ou mais
- **THEN** o menu de opções abre ou fecha uma vez e o personagem não agacha

#### Scenario: Continuar segurando depois do disparo
- **WHEN** o botão continua apertado depois de o atalho disparar
- **THEN** o atalho não dispara de novo até o botão ser solto

### Requirement: Toque curto é repassado ao jogo
Quando um atalho de um único botão é solto antes de 500 ms, o mod SHALL repassar ao jogo um
toque desse botão com duração de 80 ms e SHALL não disparar o atalho.

#### Scenario: Toque curto em R3
- **WHEN** o jogador aperta e solta R3 em menos de 500 ms
- **THEN** o jogo recebe R3 apertado por 80 ms (trava a mira) e o radar não abre

### Requirement: Combinações de vários botões não são escondidas
Quando o atalho configurado tem mais de um botão, o mod SHALL deixar o jogo receber todos os
botões normalmente e SHALL disparar o atalho depois de 500 ms com todos apertados.

#### Scenario: Atalho LB+R3
- **WHEN** o atalho do radar é `LB+R3` e o jogador segura só LB
- **THEN** o jogo recebe LB sem atraso (a defesa funciona)

### Requirement: Estado do controle por índice e sempre o mais recente
O mod SHALL guardar o estado do controle separadamente por índice XInput e SHALL refletir a
soltura de um botão na leitura seguinte, sem manter um estado apertado anterior.

#### Scenario: Soltar o direcional no menu
- **WHEN** o jogador aperta e solta o direcional para baixo com o menu aberto
- **THEN** a seleção desce uma linha e para

### Requirement: Direcional com o radar visível
Com o radar expandido visível e o jogador no controle, o jogo SHALL não receber o direcional;
em menus do jogo, telas de carregamento ou com o radar fechado, o jogo SHALL receber o
direcional normalmente.

#### Scenario: Radar aberto durante o jogo
- **WHEN** o radar está visível e o jogador aperta o direcional
- **THEN** o painel do radar muda de linha ou de valor e o jogo não troca de item

#### Scenario: Radar aberto e menu do jogo aberto
- **WHEN** o radar está ligado mas o jogador abre o menu do jogo
- **THEN** o direcional navega no menu do jogo

### Requirement: Entrada com o menu de opções aberto
Com o menu de opções aberto, o jogo SHALL receber teclado, mouse e controle zerados, o cursor
SHALL ficar livre, e depois de fechar o menu o jogo SHALL voltar a receber o controle só
quando todos os botões forem soltos.

#### Scenario: Fechar o menu com Start
- **WHEN** o jogador fecha o menu de opções apertando Start
- **THEN** o menu do jogo não abre por causa desse mesmo aperto
