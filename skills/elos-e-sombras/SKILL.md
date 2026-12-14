---
name: elos-e-sombras
description: Recuperar dimensões locais de malhas repetidas a partir das caixas de várias poses, verificar o estado da simulação e gerar penumbras de elos em superfícies planas.
---

# Elos e sombras

Use depois de `recriar-cena-por-item` em um quadro fixo com várias cópias da mesma peça em rotações diferentes. O exemplo está em `scenes/compound_collision_chain.js`.

## Uma caixa local para várias poses

No dump, confira se a caixa mundo vem dos oito cantos transformados da caixa local. Separe peças pelo material, número de vértices, filhos, escala e modificadores. Para cada peça, use a matriz de rotação R do quaternion WXYZ em Y-up, a translação p e a escala s. Faça A = R × diag(s).

- Calcule a média dos centros locais resolvendo `A c = (máx + mín)/2 − p` para cada cópia. Se os centros divergirem, verifique o pivô, a ordem do quaternion e o agrupamento.
- Empilhe `abs(A) d = máx − mín` e resolva por mínimos quadrados para obter as três dimensões locais. O valor absoluto é elemento a elemento. Confira o posto, o condicionamento e o resíduo. Se o dump vier dos vértices já girados de uma forma curva, a equação dos oito cantos pode falhar.
- Em 42 elos, as dimensões são 111,14 × 61,73 × 12,34 mm. O raio do arame é metade da espessura. O raio do caminho é metade da largura menos o raio do arame. Afaste cada centro dos semicírculos por metade da diferença entre comprimento e largura. Some o deslocamento do pivô antes de aplicar a pose. Compartilhe uma única malha com todas as instâncias.

## Identificar estados diferentes de uma simulação

Compare o ID de cada grupo do dossiê com a união dos pixels dos seus objetos em cada captura frontal. Registre separadamente as contagens do inventário, dos IDs com pixels e dos IDs acima do limiar de área de `item_score.py`. Arestas parentadas com dois vértices e zero triângulos devem continuar sem faces.

Em `compound_collision_chain`, o quadro 121 de Cycles, os perfis do dossiê e as caixas do dump exibem correntes estendidas. Os IDs de referência têm quase todos os elos móveis sem pixels e um deles no ponto de fixação superior. Compare as coordenadas dos retângulos na imagem e no dossiê. Preserve os mesmos sólidos e poses nos dois passes e registre a discrepância no resultado oficial.

## Projetar penumbras de arames

Modele a linha central em segmentos 3D usando as arestas de colisão como guia. Em cada plano receptor, amostre um disco no raio da luz pontual e projete as duas pontas de cada segmento ao longo dos raios da fonte. Corrija a largura projetada pela razão de distâncias e pelo ângulo do plano entre o segmento e a fonte. Una as sombras de todos os segmentos antes de acumular cada amostra.

Guarde a fração de luz bloqueada por par de fonte e plano em canais de uma grade calculada na construção da cena. No shader, faça interpolação bilinear pelo ponto de superfície no mundo e aplique a visibilidade apenas na parcela direta daquela fonte. Uma órbita não exige recalcular as sombras. Uma mudança de pose ou de luz exige recalcular a grade. Meça separadamente o tempo de construção quando ele for importante.
