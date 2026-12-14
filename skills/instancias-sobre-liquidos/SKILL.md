---
name: instancias-sobre-liquidos
description: Reconstruir sólidos de Geometry Nodes parcialmente submersos, em recipientes de perfil comum, com duas vistas e a cota medida na planta.
---

# Instâncias sobre líquidos

Use após `recriar-cena-por-item`, `nos-procedurais` e `ajuste-de-instancias-em-duas-vistas`. O método acrescenta uma terceira restrição às silhuetas. Cada proposta de pose deve respeitar a altura ortográfica do conjunto em metros, mesmo quando várias peças se sobrepõem.

## Perfis e níveis

1. Confira quais instâncias têm ID próprio. Em `food_geometry-nodes_demo`, a máscara de `BEEF_CURRY` do dossiê cobre 43.252 px e o ID homônimo tem 8.064 px. O restante pertence ao ID `SOUP`, também usado pelo recheio da raita. Use o ID exportado para o lote de sólidos de cada prato e dê a cada lote seu próprio material.
2. Meça o raio externo na profundidade frontal do recipiente sem o líquido. A planta dá a curvatura do lábio e o raio interno. Varra a seção completa em torno de Y, aplique as escalas de cada prato e confira a parte que penetra o chão. A tigela da sopa usa escala 1,75 em Z.
3. Converta a planta de profundidade do conjunto para altura métrica. Em uma vista vertical descendente, a cota é `center_y - far + (far - near) * (v - 1) / 65534` para `v > 0`. A moda do histograma determina o nível do líquido. Em Food, as três cotas são 0,19893 m, 0,30813 m e 0,21451 m. Construa o sólido de líquido até o interior da cerâmica. Calcule uma vez as profundidades da colher, das tigelas e dos líquidos nas duas vistas.

## Dispersão e oclusão

1. Proponha sementes nos máximos locais da transformada de distância de cada ID. Para encontrar os centros 3D, intersecte os raios com planos paralelos ao líquido a menos de um raio do ingrediente. Restrinja tamanho e proporção pelo protótipo do dossiê e pelo grupo de aleatoriedade dos nós.
2. Para cada tentativa, rasterize as faces do mesmo sólido nas duas vistas de IDs e na planta. Nas duas primeiras, compare o ID que ficaria à frente com o da referência. Na planta, compare a nova altura com a medida, em unidades de `ortho_scale_m / largura`. Guarde também as contribuições ocultas por pixel para restaurar o estado ao mover um sólido.
3. Penalize excesso de peças e centros afastados da superfície. Comece dando peso maior ao relevo ortográfico para localizar as massas. Refine as oclusões reamostrando regiões ainda sem explicação. Termine em duas vistas e confira também IoU estrita. A tolerância de 2 px pode esconder erros de espessura em fatias.
4. Registre as poses em coordenadas de mundo. Quantize só no fim e repita os dois passes no navegador. A quantidade de peças necessária para este quadro difere do total de instâncias do grafo, que inclui peças submersas e ocultas. As duas câmeras usadas no ajuste não constituem teste independente de uma terceira órbita.

## Estimar a precisão subpixel

Para separar o erro de pose do erro de rasterização, compare o passe de IDs do navegador com uma projeção **das próprias instâncias web já quantizadas**, com os mesmos níveis e oclusões. Experimente primeiro o cálculo contínuo e depois coordenadas projetadas arredondadas a `1/n` de pixel. Em Food, no mesmo conjunto de teste da sopa, o total de divergências nas duas vistas caiu de 542 para 51 com `n = 16` no SwiftShader. A precisão varia entre adaptadores.

Reserve o arredondamento para o cálculo de cobertura do rasterizador de autoria, adotando a convenção de aresta superior e esquerda. Use um passo final curto de ajuste das poses. Preserve as coordenadas do mundo em metros e a câmera do dump ao enviar a cena ao navegador. O script de Food quantiza os centros e semi-eixos a 10 µm e as rotações a 0,1 mrad antes de cada teste nesse passo.

## Reprodução de Food

Em `bd/`, execute `python3 tools/ab10_food.py` com NumPy, SciPy, OpenCV, Node e g++ C++17. Esse comando atualiza somente o trecho das instâncias da cena JS. O navegador usa as poses salvas e dispensa a etapa de autoria. Depois de `python3 build.py`, meça o quadro 121, t = 5, com `BD_SWIFTSHADER=1`, ângulo 20° e distância 4,0898 m.
