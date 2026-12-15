---
name: copas-entrelacadas
description: Separar copas de árvores, troncos e tufos em contato com profundidades ortográficas agrupadas e duas vistas de IDs.
---

# Copas entrelaçadas

Use depois de `recriar-cena-por-item`, `perfis-com-profundidade` e `casco-por-oclusao`. Quando folhas e troncos vizinhos aparecem alternados em um mesmo trecho, decidir de uma vez que toda a árvore está à frente da outra pode eliminar metade da copa.

## Profundidade do oclusor

1. Monte a caixa de cada exemplar sobre os eixos da sua rotação. No dump, as dimensões de mundo são o produto da matriz de rotação em valor absoluto pelas dimensões locais. Resolva o sistema e verifique sinais e escala. Use também o centro da caixa avaliada. Em Blender 2.91, a posição de `atmoFog_1` difere desse centro em 5,5 m. Aplicar a escala ao cubo unitário sem esse cuidado ocultou 1.158 pixels de um terreno.
2. Renderize uma peça por vez nas duas câmeras. Para cada raio, retenha a distância encontrada somente para o ID registrado no passe do Blender. Se a peça não cobrir aquele raio, use a distância do centro como estimativa inicial. Para o capim, procure o intervalo entre a grade e uma cópia elevada pela altura máxima dos tufos.
3. No referencial da peça, combine as seis profundidades do dossiê e a restrição de cada câmera. Para cada nó da grade do volume, compute a profundidade frontal `z` no raio projetado. O espaço onde a silhueta é negativa pode conter matéria além da profundidade do oclusor. Use o máximo entre o campo de distância da silhueta e a diferença `z − z_oclusor − folga`. Converta para unidades comuns e aplique esse máximo em cada um dos quatro pixels vizinhos antes da interpolação bilinear. Isso impede que uma fresta entre ramos se transforme em uma parede.
4. Extraia o sólido, simplifique, calcule novamente as profundidades do passo 2 e repita em resolução maior nas peças pequenas. Confira quais objetos ocupam os erros em cada vista antes de mudar a folga.

## Recuperar as pontas

Depois da simplificação, localize as lacunas nas bordas das copas. Procure os ramos próximos dentro da caixa métrica com uma árvore k-d de posições 3D. Gere folhas como losangos dobrados, variando largura, direção de crescimento e inclinação em torno do ramo. Teste cada proposta contra o z-buffer das duas vistas. Dê custo maior a encobrir uma folha que já estava certa. Reduza gradualmente o tamanho das folhas e verifique o resultado após quantizar as coordenadas.

Para os tufos nas cristas, distribua novas raízes na grade física entre as alturas mínima e máxima medidas. Teste cada lâmina por inteiro. Nas flores, mantenha uma corola de pétalas e o caule como um conjunto e varie inclinação, abertura e porte. Uma pilha de contagens por raio permite remover uma proposta e medir o efeito de outra em seu lugar. As duas vistas participam do ajuste. A distribuição das plantas que ficam ocultas nas duas vistas é indeterminada.

## Quando a órbita passa abaixo da crista

No campo do 2.91 a câmera girada enxerga parte das hastes de baixo para cima. Na primeira semeadura as pétalas cobriam bem a vista frontal, mas faltava a maioria dos caules nesse trecho. Verifique o sinal da altura do raio em relação à grade do terreno. Procure o apoio entre a grade rebaixada até a base do tufo e o limite superior da planta. Ajuste o quanto da haste fica enterrado junto com o deslocamento horizontal entre a raiz e a flor. Inclua o exemplar que deu origem às instâncias.

Recalcule as oclusões com as coordenadas quantizadas da malha. Para hastes mais estreitas que um pixel, teste o resultado tanto na grade de subpixels do rasterizador quanto em ponto flutuante. Se uma proposta cobrir o erro em uma avaliação e criar um erro na outra, prefira uma posição estável nas duas. No caso dos ramos de `Mesh.036`, foi a maior densidade de amostras na interseção com a copa de `bush_1.057` que recuperou as pontas.

Calibre as cores após fixar os exemplares. Para cada corola, estime um pigmento no miolo e um em cada ponta, com um tom adicional compartilhado pela haste. Use as coordenadas baricêntricas dos triângulos visíveis, ponderadas pelo inverso da profundidade, para estimar a contribuição de cada vértice. A regularização em torno da paleta da espécie preserva a cor nas regiões oclusas. A malha leva esses atributos quando a câmera gira.

## Repetir o caso 2.91

Em `bd/`, rode `OPENBLAS_NUM_THREADS=1 python3 tools/ab13_291.py --output /tmp/campo.js --check` com NumPy, Pillow, SciPy, OpenCV, scikit-image, fast-simplification e g++ C++17. A saída de diagnóstico antecede a quantização e a rasterização do WebGPU. Use a cena incorporada e os comandos da rodada para os resultados de entrega. A opção `--inventory` grava a tabela em `shots/blender-2.91-splash/inventario.md`.
