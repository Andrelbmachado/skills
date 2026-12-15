---
name: galhos-por-eixo-e-paralaxe
description: Reconstruir árvores sem folhas, raízes e outros ramos finos com perfis métricos do dossiê e duas vistas em perspectiva. Inclui focos incandescentes com tamanho e orientação por paralaxe.
---

# Eixos 3D para ramos finos

Faça o inventário de `recriar-cena-por-item` e confira as poses antes do ajuste. Em `forest`, a caixa da árvore cobre o quadro inteiro. O F-score a 2 px da caixa é 0,869 na câmera por causa da densidade dos galhos. A IoU estrita é 0,447. Meça sempre as duas métricas.

## Do tronco às pontas

1. Obtenha o volume do tronco pela interseção dos intervalos de profundidade das vistas opostas e recorte pela vista de cima. Use a escala e a convenção de `perfis-com-profundidade`. Uma abertura morfológica de um voxel antes da esqueletização separa o tronco dos galhos sem interior amostrado.
2. Em cada ponto do esqueleto, estime o raio pela distância até a superfície. Uma floresta geradora mínima liga as estações. Simplifique as curvas com erro relativo, interpolando em conjunto o eixo XYZ e o raio. Preserve todas as bifurcações. Fora das vistas de avaliação, conserve o que as ortográficas sustentam.
3. Para galhos mais finos que um voxel, reúna os pontos das seis vistas no mundo. Avance cada medida para dentro por parte do raio estimado, na direção oposta à normal. Agrupe amostras coincidentes. Forme candidatos ligando só vizinhos no espaço 3D. O comprimento típico usado aqui é de 21 a 81 mm.
4. Construa troncos de cone com duas seções e duas tampas. Projete as arestas dos anéis e das faces laterais em ambas as vistas. Um teste barato usa o menor afastamento até o fundo ao longo do eixo para iniciar o raio. Depois, rasterize o contorno convexo por linha. Mantenha uma contagem de cobertura por pixel. O ganho de cada ramo vem da área nova que ele cobre, descontados os excessos nas duas vistas. Reavalie os candidatos após cada inclusão.
5. Compare as regiões perdidas. Se forem pontas, estenda os eixos com leve variação angular e redução de diâmetro. Quando restar uma única medida de profundidade em um galho, busque a direção de maior continuidade nas imediações da sua projeção. A outra vista permite escolher entre as inclinações possíveis do eixo em 3D. Imponha um limite físico ao comprimento. O passo das imagens de profundidade é uma boa escala para limitar os deslocamentos.
6. Reduza o número de lados dos ramos pequenos e refaça o ajuste local de extremidades e raios com essa seção. Em `forest`, as pontas e os ramos com uma só medida elevaram a IoU estrita de 0,810 e 0,815 para 0,862 e 0,867 mesmo após trocar os hexágonos por triângulos nos ramos de até 16 mm de raio. O método aproxima a cobertura da copa e pode deixar lacunas entre os eixos em vistas novas.

## Cubos quentes entre os ramos

Separe os focos de emissão como em `fagulhas-por-inercia`. Quando os IDs dão uma segunda vista, ache a menor distância entre os raios dos centroides das ilhas. Confira a área em metros quadrados e oclusões antes de fixar pares. Um único foco pode conter duas partículas. No quadro 105, a ilha 11 corresponde a duas ilhas distintas na órbita.

O ponto médio do segmento mínimo inicia o centro do cubo. Ajuste orientação e dimensões por interseção raio-caixa nas duas vistas, penalizando desvios das proporções do protótipo. Para o rastro, use a velocidade relativa inferida durante a exposição. O efeito aditivo de faísca do motor se ancora no mesmo centro 3D que a malha emissiva.

## Repetir

Em `bd/`, com Python 3, NumPy, SciPy, scikit-image, OpenCV e compilador C++17, rode `python3 tools/ab11_forest.py`. O programa atualiza as medidas em `scenes/forest.js`. Recompile com `python3 build.py` e meça o quadro 105 em `t=3.4667` com distância de órbita 3,1044 m.
