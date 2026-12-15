---
name: fios-por-estereo
description: Reconstruir curvas 3D de cabelo ou fibras a partir de dois passes de IDs calibrados, quando o dossiê contém apenas a superfície emissora.
---

# Fios por estéreo

Use depois de `recriar-cena-por-item` e `perfis-com-profundidade`. Em `hair_comb`, a faixa do emissor fica acima do quadro. Sua caixa explica zero pixels, embora suas partículas ocupem 59.806 pixels. O sistema informa 100 caminhos. O pente fornece uma referência de profundidade e separa os fios por vão.

## Reconstrução

1. Gere as matrizes das duas câmeras a partir da pose, do campo de visão, da distância ao pivô e da rotação. Retifique os dois planos de imagem com o eixo horizontal paralelo à linha entre os olhos. Nas imagens retificadas as ordenadas correspondem. As abscissas devem incluir os deslocamentos de ambos os centros ópticos.
2. Nas regiões em que a ordenada do eixo de cada haste é monótona, estime inclinação e curvatura em várias faixas. Faça uma transformada de Hough para parábolas restrita a essas faixas. A cada máximo, atenue apenas a crista correspondente antes de procurar a próxima. Ajuste as curvas com splines e penalize mudanças abruptas de curvatura.
3. No apoio, associe as guias entre vistas pelo índice do vão e pela ordem local. Para cada par, divida o produto da distância entre os olhos pela distância focal em pixels pela disparidade em pixels. O resultado é a profundidade na base retificada. Volte ao mundo e verifique que a curva parte do emissor e passa entre os dentes.
4. Ao contornar o pente, o fio pode retornar à mesma ordenada. Nessa região, desenhe a curva no referencial da peça e ajuste os pontos de controle em 3D pelo erro das duas projeções ao mesmo tempo. Restrinja fortemente o deslocamento junto ao dente e permita mais incerteza na ponta.
5. Ao estimar a largura, componha as coberturas sobrepostas pelo produto de suas transmitâncias. Gere o tubo com uma seção no plano perpendicular à tangente, transportando a normal de um anel ao próximo. Conserve os mesmos tubos nos passes de IDs e de cor.

## Checagem

Compare as áreas e os erros por trecho. Na primeira tentativa, as pontas cobriram a lateral do pente em locais incorretos. A IoU do pente passou de 0,835 para 0,889 na câmera e de 0,823 para 0,883 na órbita após o ajuste tridimensional dos contatos. Para fios subpixel, registre a IoU estrita e o F-score com tolerância de 2 px do medidor. Os próprios passes de referência da câmera e do dossiê do cabelo dão IoU estrita 0,632 entre si. Isso ilustra a sensibilidade das medidas à rasterização.

Em `bd/`, execute `OPENBLAS_NUM_THREADS=1 python3 tools/ab11_comb.py` para regenerar os parâmetros do exemplo e `python3 build.py` para incluí-los no harness. Confronte as duas vistas e a imagem de cor na mesma revisão.
