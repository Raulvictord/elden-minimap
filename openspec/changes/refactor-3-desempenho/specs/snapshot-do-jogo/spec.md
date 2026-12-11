## ADDED Requirements

### Requirement: Estado do jogo compartilhado sem cópia
A thread de desenho SHALL obter o estado do jogo por referência compartilhada, sem copiar os
vetores de marcadores, e SHALL segurar o mutex de troca apenas pelo tempo de obter a referência.

#### Scenario: Frame de desenho com milhares de marcadores
- **WHEN** o snapshot atual tem milhares de pontos e a thread de desenho começa um frame
- **THEN** nenhum vetor do snapshot é copiado e a task do jogo não espera pela thread de desenho

### Requirement: Estado por frame sempre atual
A posição, a direção do jogador, a câmera, o fade, o estado do HUD e os parceiros de co-op
SHALL ser atualizados a cada execução da task do jogo.

#### Scenario: Jogador girando a câmera
- **WHEN** a câmera gira com o minimapa em modo de rotação
- **THEN** o mapa acompanha no frame seguinte, sem degraus

### Requirement: Marcadores recalculados por intervalo ou por mudança
As listas de graças, pontos do mapa e sinalizadores SHALL ser recalculadas no máximo a cada
250 ms, e imediatamente quando o mapa, o espaço ou o alcance pedido mudarem. Entre
recálculos a task do jogo SHALL não percorrer as linhas de parâmetros.

#### Scenario: Item pego
- **WHEN** o jogador pega um item marcado no mapa
- **THEN** o marcador some do minimapa em até 250 ms

#### Scenario: Abrir o radar expandido
- **WHEN** o radar abre e o alcance pedido aumenta
- **THEN** os marcadores do alcance novo aparecem no recálculo seguinte, sem esperar o intervalo

#### Scenario: Entrar numa masmorra
- **WHEN** o espaço do jogador muda
- **THEN** os marcadores do espaço anterior deixam de ser desenhados no mesmo frame

### Requirement: Leitura do jogo só na task do jogo
Objetos vivos do jogo SHALL ser lidos apenas na task do jogo; a thread de desenho SHALL usar
somente o snapshot publicado.

#### Scenario: Thread de desenho durante um carregamento
- **WHEN** o jogo está numa tela de carregamento e a thread de desenho roda
- **THEN** ela não acessa nenhum singleton do jogo
