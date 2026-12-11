## ADDED Requirements

### Requirement: Texturas do mapa recarregadas só quando necessário
O mod SHALL pedir uma nova janela do mapa apenas quando o jogador chega perto da borda da
janela atual (`WINDOW_MARGIN`, `WIDE_WINDOW_MARGIN`), quando muda de mapa ou quando mudam os
fragmentos mostrados; SHALL não pedir por frame nem por troca de célula.

#### Scenario: Andar dentro da janela
- **WHEN** o jogador anda sem chegar à margem da janela carregada
- **THEN** nenhuma textura é enviada

#### Scenario: Novo fragmento de mapa
- **WHEN** o jogador obtém um fragmento de mapa com a opção "Mapa completo" desligada
- **THEN** a janela atual é recarregada mostrando a área revelada

### Requirement: Envio de textura só com o jogador no controle
O mod SHALL enviar texturas à GPU apenas quando o jogador está no controle (HUD visível e sem
fade); em telas de carregamento o envio SHALL esperar.

#### Scenario: Janela pronta durante um carregamento
- **WHEN** o carregador termina uma janela enquanto a tela está em fade
- **THEN** a textura é enviada só depois de o jogador voltar ao controle

### Requirement: Janelas largas só com o radar aberto
As janelas `Wide` e `Whole` SHALL ser pedidas apenas enquanto o radar expandido está aberto.

#### Scenario: Radar fechado
- **WHEN** o jogador joga só com o minimapa
- **THEN** apenas a janela `Near` é carregada

### Requirement: Cursor consultado só com o menu aberto
O mod SHALL consultar a posição do cursor e os botões do mouse no Windows apenas enquanto o
menu de opções está aberto.

#### Scenario: Menu fechado
- **WHEN** o menu de opções está fechado
- **THEN** nenhum frame chama `GetCursorPos`, `GetClientRect` ou `GetAsyncKeyState`
