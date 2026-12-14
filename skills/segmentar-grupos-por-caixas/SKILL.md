---
name: segmentar-grupos-por-caixas
description: Separar as malhas de um conjunto monocromático quando o dossiê reúne muitos objetos num mesmo mapa de profundidade. Recuperar caixas locais e perfis de revolução.
---
# Separar peças de um conjunto monocromático

Use depois de `casco-visual-dossier` se a cor do material não separar os objetos.
Em Raycast Line um mesmo grupo inclui fiação, juntas e peças de revolução.
A caixa global de uma mangueira pode abranger vários objetos vizinhos.

1. Confira como a caixa foi exportada. Se é o envelope das oito quinas
   transformadas da caixa local, seja R a matriz do quaternion em Y-up.
   O centro em mundo é a média dos extremos. Resolva
   `abs(R) @ h = (max - min) / 2` por mínimos quadrados. Os semieixos h já
   incluem a escala. Se o sistema for mal condicionado, houver um semieixo
   negativo ou o exportador tiver usado extremos dos vértices, meça as
   extensões no dossiê. Uma caixa com rotação de 45° pode perder um grau de liberdade.
2. Intersecte todos os campos de profundidade na base métrica do grupo.
   Onde houver chapas com duas profundidades coincidentes, reinsira os pontos
   de apoio das vistas ortográficas antes de fechar falhas subvoxel.
   Elimine as ilhas de ruído, extraia uma isosuperfície e simplifique.
3. Para cada centroide de triângulo p calcule `u = (p - centro) @ R`.
   O maior componente de `abs(u) - h` mede a violação da caixa. Prefira
   a caixa menor entre as compatíveis. Para um encaixe cilíndrico,
   teste também raio interno e externo. Para conjuntos concêntricos,
   substitua o encaixe por perfis de revolução com profundidade e verso.
4. Nos empates entre nomes compatíveis, projete o centroide nas câmeras
   calibradas para votar no rótulo. Subdivida só os triângulos ambíguos
   sem alterar a superfície. Um voto de outra peça pode indicar oclusão.
   Mantenha a geometria independente do passe de IDs e use uma única malha
   por conjunto nas duas poses.
5. Meça IoU por nome nas duas vistas. Se uma peça em segundo plano perdeu
   área, levante quais vizinhos ganharam os pixels. Examine a espessura das
   bordas e o raio dos furos antes de alterar o miolo. Para reduzir o erro
   de quantização, ajuste a espessura por normal no sólido inteiro.
   Confira também IoU sem a dilatação de dois pixels dos objetos finos.

## Verificação

Em `bd/`, regenere as malhas com `python3 tools/ab10_raycast.py`.
Rode `BD_SWIFTSHADER=1 python3 tools/ab10_measure.py --capture --id raycast-line`.
As primeiras malhas perderam cabos finos e soldaram as ranhuras do ocular.
Repor os apoios e reconstruir a abertura e suas lâminas em eixos locais
recuperou a separação das peças, inclusive na órbita. Os interiores de
peças em contato ainda são aproximados quando as seis vistas ocultam a junção.

Para a luz de contato, reúna os sólidos em uma estrutura de interseção
de raios. Desloque a origem alguns milímetros ao longo da normal para
evitar autointerseção. Amostre direções em uma esfera de Fibonacci,
pondere o bloqueio pelo cosseno positivo e pela distância, e consulte
separadamente a direção do sol. Em Raycast Line, dois bytes por vértice
guardam esses termos nos canais UV das placas. As estrias usam a UV
original do perfil. Confira o alinhamento dos dados após a descompressão.
A variação da luz com a normal e a borda de tinta são calculadas no WGSL.
