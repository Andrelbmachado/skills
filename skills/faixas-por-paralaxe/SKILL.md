---
name: faixas-por-paralaxe
description: Estimar a amplitude normal de faixas vizinhas separadas por Split Edges com um perfil de profundidade e duas vistas de ID.
---

# Faixas por paralaxe

Use depois do inventário e do teste de câmera, quando a subdivisão produz uma grade de faixas contínuas com vãos estreitos. Em Sound Waves, uma superfície contínua cobre o perfil externo, mas perde os vãos. O IoU frontal foi 0,866 e o girado foi 0,840.

1. Identifique a topologia. A grade de 128 faixas com 192 faces por faixa produz 49.152 triângulos e 128 × 2 × 193 vértices depois de Split Edges. A vista superior do dossiê pode ter subdivisão menor. Confira a contagem na saída do modificador do dump.
2. Leia a profundidade ortográfica em 16 bits. Em cada seção, estime o centro, o semivão, a altura, a inclinação e a curvatura da superfície por regressão robusta. Uma seção com domínio de −1 a 1 pode usar o perfil cúbico `m + s*u + a*(1.5 - .5*abs(u))*u²`. Interpole os parâmetros ao longo da superfície com Hermite e use as duas derivadas tangentes para obter as normais.
3. Fixe as bordas e a câmera. Para cada posição longitudinal, as duas bordas de uma faixa compartilham uma amplitude em metros. Uma alternativa de amplitude desloca os dois pontos ao longo de suas normais locais. Projete os mesmos pontos nas duas câmeras. Confira a escala de sensor AUTO se a imagem original era quadrada e o ID pass é retangular.
4. Em uma linha da imagem, integre uma recompensa positiva para o fundo e negativa para a faixa. A diferença das integrais nas extremidades de um vão estima a qualidade do par de amplitudes. Uma sobreposição não produz vão. Some os custos das duas vistas e penalize saltos em relação às seções vizinhas.
5. Cada vão depende só de duas faixas consecutivas. Para cada amplitude candidata na faixa seguinte, guarde o melhor custo acumulado e o índice da candidata anterior. Percorra os índices de volta para obter a sequência completa. Reduza o passo em metros e a suavização da máscara com as iterações. Confira o resultado na malha triangulada, inclusive na vista girada.
6. Na ausência da faixa de áudio, identifique o quadro estimado. Os perfis não recuperam o áudio nem os demais instantes. Para o material canelado, estime a cor média e o primeiro harmônico da luminância em cada ranhura, nas regiões de luz difusa e especular. O shader avalia o relevo no UV da superfície.

Em `bd/`, execute `python3 tools/ab8_sound.py > /tmp/faixas.json` com NumPy, SciPy e OpenCV. A saída contém as seções transversais, deslocamentos em milímetros e parâmetros do material usados na cena. O navegador só carrega a cena em JS.
