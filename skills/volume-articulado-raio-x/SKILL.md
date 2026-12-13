---
name: volume-articulado-raio-x
description: Use ao recriar um corpo orgânico com parte interna oclusa nas máscaras de ID e visível por Raycast no material. Constrói um volume fechado a partir das vistas do dossiê.
---

# Volume articulado com efeito de raio X

Use depois de mapear itens e estudar os nós de material. Exemplo executável em `tools/ab7_arm.py` e `scenes/skeleton-arm-xray.js`. O exemplo conserva a pose de um único quadro.

## Recuperar a superfície externa

1. Leia as profundidades de 16 bits e as bases ortográficas do dossiê. No centro de cada voxel, desconte o centro do item e projete o deslocamento nos eixos de cada vista. Em uma imagem quadrada de lado `N`, o centro em índices de pixel é `(N-1)/2`. Inverta o sinal da coordenada vertical.
2. Converta a amostra positiva `D` em distância assinada `far + (near-far)*(D-1)/65534`. Zero elimina a coluna. A primeira superfície elimina o espaço entre ela e o observador. Na vista seguinte, só projete o volume restante. Use uma tolerância menor que um voxel no teste de profundidade e amostre antes de suavizar. Interpolar entre duas superfícies distantes cria pontes falsas entre os dedos.
3. Inspecione as componentes conectadas. Se o item forma um sólido único sem cavidades internas, conserve a maior e preencha os vazios fechados. Aplique uma leve suavização gaussiana ao campo e extraia a isossuperfície com marching cubes.
4. Se os dedos pedirem maior densidade que o braço, simplifique por erro quadrático em coordenadas de inversão esférica. Com polo externo `p` perto dos dedos, use `p + k*(x-p)/|x-p|²`. Aplique exatamente a mesma função depois de simplificar para voltar ao espaço original.
5. Suavize com Taubin antes de arredondar as posições. Verifique a malha quantizada. Cada aresta precisa de uma única ocorrência em cada direção. Confira triângulos de área nula e a característica de Euler esperada. Valide os IDs nas duas câmeras.

## Recuperar o interior

1. Verifique em `ids.json` quais objetos estão presentes mesmo com área nula. Um osso ocluso pela pele pode participar da cor via um nó Raycast. O placar de silhueta só considera itens com área de referência.
2. Posicione as articulações no eixo medial dos volumes. Confira o afastamento entre a superfície externa e os anéis dos ossos, incluindo cada extremidade. Corrija os pontos que atravessam a pele antes de ajustar o material. Meça também a contagem de pixels desses IDs internos em cada vista.
3. Use a mesma lista de articulações e raios para construir a malha interna e os parâmetros do shader. Lance o raio da superfície no sentido oposto ao observador. Para cada segmento, projete seu eixo no plano perpendicular ao raio, procure a posição axial mais próxima e estime a profundidade de entrada na seção correspondente. Use essa distância e a obliquidade da seção para variar a absorção.
4. Compare a atenuação no meio e nas bordas de cada osso, a largura dos vãos nas juntas e a reflexão da pele. Uma faixa suave de dispersão em torno da seção ajuda a representar tecido translúcido. Confirme a mudança da leitura interna ao orbitar.
