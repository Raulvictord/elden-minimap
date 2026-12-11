## ADDED Requirements

### Requirement: Gravação do ini não perde opções
O mod SHALL gravar o `minimap.ini` escrevendo um arquivo temporário ao lado dele e renomeando
por cima, de modo que o arquivo final contenha sempre uma versão completa das opções.

#### Scenario: Processo encerrado durante a gravação
- **WHEN** o jogo fecha no meio da gravação das opções
- **THEN** o `minimap.ini` continua com o conteúdo completo anterior

#### Scenario: Falha ao gravar
- **WHEN** o arquivo temporário não pode ser criado ou renomeado
- **THEN** o erro aparece no rodapé do menu e no `minimap.log`, e o ini anterior é mantido
