---
name: pigmentos-e-bancos-de-areia
description: Reconstruir uma paisagem com água turquesa, sombras e conjuntos de ilhas sob um plano de névoa que cobre os dois passes de ID.
---

# Pigmentos e bancos de areia

Em `blender-3.3-splash` o plano `separator` aparece em todos os pixels dos dois passes de ID. O dossiê registra 5.861 pixels desse mesmo plano, 1,13% da imagem. Isso ocorre porque a névoa tem alfa 0,1 e a medição por ID ignora a transmitância. Reproduza tamanho, orientação, altura e transparência e mantenha o plano em todos os passes. O placar por ID só confirma a cobertura do plano.

## Recuperar o relevo

1. Calcule a distância focal em pixels com sensor e lente do dump. Quando a resolução muda de 2350 × 1000 para 960 × 540, o ajuste horizontal AUTO conserva o campo horizontal. Compare projeções de fachadas do fundo e do primeiro plano com as máscaras do dossiê.
2. Intersecte as seis vistas ortográficas em uma grade métrica para cada conjunto. Use a planta com tolerância menor para preservar as águas dos telhados e os furos dos cais. Limite o fundo dos sólidos submersos alguns metros abaixo do mar. Em grupos esparsos use uma grade fina local ou modele as peças menores que um passo por seções de revolução. A máscara de um casco pode incluir a esteira da embarcação.
3. Para cópias da coleção sem origem registrada, teste o centro da caixa conjunta como pivô no espaço local. Aplique a escala e a rotação de cada Empty e verifique se as fachadas chegam ao cais. Divida a superfície dos grupos entre as caixas de seus integrantes. Dê preferência à caixa menor quando duas peças estiverem encaixadas.

## Luz estática

- Para aprender a iluminação sem HDRI, rasterize a malha de autoria com teste de profundidade. Em cada fragmento visível, guarde os três índices de vértices e os pesos baricêntricos corrigidos pela perspectiva. A matriz esparsa de pesos relaciona a luz nos vértices às amostras de cor. Exclua contaminação de outros materiais onde a delimitação do dossiê é confiável.
- Minimize a diferença de cor com duas penalidades quadráticas. Uma reduz o salto de intensidade entre vizinhos pela matriz laplaciana das arestas. A outra aproxima a luz nas faces ocultas da resposta provável do material na direção da sua normal. Para regiões pouco visíveis, esta segunda penalidade impede cores indefinidas. Use relaxação de Jacobi amortecida com limite de gama e quantize cada nó a uma chave de paleta entre os três pontos da rampa de seu pigmento. Faça as juntas, granulação, folhagem e facetas no shader em coordenadas de mundo.
- Para as águas rasas, trace linhas centrais com meia largura. Intersecte os raios com o nível do mar, oriente elipses pela tangente local e ajuste uma intensidade por canal para cada elipse. Use a grade de superfície para interpolar o perfil e aplique o ruído das correntes e os reflexos de alta frequência no shader. Projete os vértices 3D das ilhas na direção da lâmpada sobre a mesma grade para as sombras de contato. Ao girar a câmera a sombra acompanha a ilha.
- A calibração vale para uma luz fixa. Não recupera o HDRI nem a iluminação exata de faces ocultas. Confira a prancha visual mesmo com IoU igual a 1.

Em `bd/`, execute `python3 tools/ab14_33.py --inventario` para a tabela e `python3 tools/ab14_33.py --proxy` para testar as caixas. Refaça os sólidos com `python3 tools/ab14_33.py`, compile com `python3 build.py` e meça as duas vistas no mesmo build. No Chromium por software faça a medição final em série.
