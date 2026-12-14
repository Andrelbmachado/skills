---
name: tracos-em-planos-articulados
description: Use em demos Grease Pencil com traços 2D sobre peças 3D e duas vistas calibradas. Trata a paralaxe do desenho e o diagnóstico de cores espúrias no ID pass.
---

# Traços em planos articulados

Em `greasepencil-bike`, a mão passa na frente da manopla, o pé cobre a coroa e um adesivo contorna a lateral do cesto. Uma folha única para toda a ciclista erra a oclusão das peças quando a câmera gira.

1. Separe os objetos `GPENCIL` e as malhas em `scene.json`. Preserve o nome Blender de cada folha em `item`. A lista de objetos pode incluir folhas ausentes de `ids.json`.
2. Modele a estrutura física usando o dossiê ortogonal. Localize articulações, apoios, eixos das rodas e a posição das mãos e dos pés. Verifique a largura e a profundidade em cortes ao longo de cada peça.
3. Use o mesmo ponto característico em ambas as vistas para estimar a distância da folha. Para posição de câmera `C`, direção unitária do raio `r` e distância `d`, minimize o erro de projeção de `C + d·r` na outra câmera. Escolha mais de um ponto para estimar a inclinação. Quando a referência for ambígua, priorize os apoios físicos do desenho e os volumes das malhas.
4. Desenhe linhas e Béziers com espessura em unidades locais. Converta o desenho em geometria uma vez, com origem em metros e dois eixos tangentes. Use uma fita de largura constante com juntas circulares e pontas arredondadas. Para preencher um contorno simples côncavo, ordene os níveis verticais dos nós e divida cada faixa horizontal em trapézios delimitados por pares de interseções. Recorte ou separe as curvas que se cruzam.
5. Posicione as folhas na profundidade das articulações. Separe punho e manga ou cano da bota e meia quando a inclinação mudar. Para adesivos, use a inclinação da superfície de apoio. Confira a continuidade do contorno nas duas vistas. Mantenha a geometria e a câmera independentes.
6. Agrupe os triângulos de cada folha em uma malha. Um índice de paleta constante nos três vértices de cada triângulo permite um único material emissivo para a tinta. Use as coordenadas locais do desenho para a geometria e conserve a paleta separada de qualquer referência raster.

## Diagnóstico do ID pass

O passe de referência da bicicleta mantém as cores dos desenhos. Nos contornos, algumas cores passam na tolerância de um ID de malha distante. Modelar esses pontos como partes da malha introduziria geometria solta.

Para uma peça com caixa em coordenadas de mundo, projete seus oito vértices e forme o retângulo de extremos. Expanda o retângulo pelo raio de tolerância do avaliador. Com `a` pixels da máscara dentro e `m` pixels no total, o F-score máximo de uma peça fina restrita à caixa é `2a / (m + a)`. Antes de concluir que houve contaminação, verifique se a caixa inclui a deformação no quadro medido e se a pose da câmera é a correta.

No quadro 119 da bicicleta, 419 dos 670 pixels de `break tube` na primeira vista estão fora do retângulo expandido em dois pixels. Registre esses casos separadamente. Preserve a referência, o avaliador e o resultado oficial sem descontos.

Em `bd/`, execute `python3 tools/ab10_bike_ids.py` para reproduzir o diagnóstico da bicicleta e de `Blender-282`. O comando `python3 tools/ab10_bike_ids.py --id greasepencil-bike --item 'pedal cyl'` verifica a coroa, que tem a máscara inteira dentro da caixa nas duas vistas.
