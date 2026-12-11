## ADDED Requirements

### Requirement: Pânico registrado no log
O mod SHALL gravar no `minimap.log` a mensagem e o local (arquivo e linha) de um pânico antes
de o processo abortar.

#### Scenario: Pânico numa thread do mod
- **WHEN** código do mod entra em pânico em qualquer thread
- **THEN** o `minimap.log` termina com uma linha contendo a mensagem do pânico e arquivo:linha

### Requirement: Log disponível desde o início
O mod SHALL criar o `minimap.log` antes de conferir a versão do jogo e de registrar a task do
jogo, e SHALL prefixar cada linha com o tempo decorrido desde o carregamento da DLL.

#### Scenario: Jogo em versão não suportada
- **WHEN** a DLL é carregada num jogo fora de `SUPPORTED_VERSIONS`
- **THEN** o `minimap.log` existe e diz que a versão não é suportada

#### Scenario: Task do jogo não registrada
- **WHEN** a espera pela instância de `CSTaskImp` falha
- **THEN** o `minimap.log` registra a falha em vez de o mod sair em silêncio

### Requirement: Falhas de carregamento registradas
O mod SHALL registrar no `minimap.log` o motivo quando não conseguir ler os arquivos do mapa,
enviar uma textura, decodificar um PNG embutido ou interpretar uma linha do `minimap.ini`.

#### Scenario: Arquivos do mapa ilegíveis
- **WHEN** o carregador de tiles não consegue abrir ou decodificar os arquivos do jogo
- **THEN** o `minimap.log` contém o erro e o minimapa continua funcionando como bússola

#### Scenario: Valor inválido no ini
- **WHEN** o `minimap.ini` tem uma chave conhecida com valor que não pode ser interpretado
- **THEN** o padrão é mantido e o `minimap.log` cita a chave e o valor ignorado
