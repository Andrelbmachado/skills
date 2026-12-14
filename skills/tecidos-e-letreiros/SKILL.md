---
name: tecidos-e-letreiros
description: Recriar malhas de tecido sobrepostas por seções radiais e recuperar espaçamento tipográfico em letreiros planos vistos de dois ângulos.
---

# Tecidos sobrepostos e letreiros de instruções

## Separar a peça lisa da esculpida

Depois do inventário de `recriar-cena-por-item`, verifique pares com mesma origem e caixas parecidas. Em Cloth Brushes a malha em repouso e a cópia de exemplo ficam uma dentro da outra. Uma mudança pequena na profundidade faz a dobra desaparecer.

1. Combine pontos e normais das seis vistas ortográficas usando a convenção métrica de `perfis-com-profundidade`. Compare as cores de estúdio dos pontos com os nomes do passe de IDs. O laranja corresponde ao tecido original nas esferas e ao esculpido no suéter.
2. Defina o eixo da varredura em coordenadas do objeto. Use uma curva ao longo do tubo torcido. Separe corpo, braços e pernas no manequim. Para um drapeado, divida a distância ao ápice pelo comprimento da ponta em cada direção.
3. Procure amostras próximas de cada anel em coordenadas `(R cos θ, altura, R sen θ)`. Para pontos P de normal N, centro C e direção radial D, o raio no plano tangente é `N·(P−C) / (N·D)`. Rejeite estimativas quase paralelas e tome a mediana das vizinhas. Para uma aba dobrada, faça a seção ascender pelo lado externo e descer pelo interno.
4. Use a cor de estúdio para escolher qual dos dois tecidos ocupa a posição mais externa de cada seção. Estime o raio coberto pela continuidade das seções ou pela simetria. Na esfera de multirresolução, as somas das quartas e oitavas potências das componentes da direção reproduzem a leve diferença de raio entre eixos e diagonais.
5. Una as seções ao redor do eixo inteiro. Confira as duas silhuetas e o destino de cada pixel perdido. Em `Sweater.001`, reforçar a amostragem na gola e combinar a vizinhança angular com a distância espacial elevou a IoU estrita de 0,82 para mais de 0,86 nas duas vistas.

## Letreiros com traços menores que um pixel

1. Mantenha as caixas do inventário e a pose do plano. Reconstitua o texto legível, indique as lacunas e desenhe cada glifo uma vez com um eixo central de segmentos. Use as mesmas letras nas duas câmeras.
2. Meça larguras e alturas de linha no próprio plano. Fixe o início e fim da linha. Para cada letra estime o avanço, o peso e a margem lateral. O estado da programação dinâmica é a borda direita da caixa da letra precedente. Penalize desvios das medidas da família tipográfica.
3. Compare a cobertura da tinta projetada nas duas vistas, contando uma vez os cruzamentos de segmentos. Para letras de duas ou três linhas de pixels, a precisão subpixel influencia a cobertura. Teste tanto 1/16 quanto 1/256 de pixel na estimativa. Guarde apenas os parâmetros de tipografia e os glifos.
4. Além do resultado oficial de `item_score.py` em itens finos, confira a interseção e a união exatas. Um texto com espaçamento não calibrado pode passar na tolerância de 2 px mesmo com IoU estrita perto de 0,2.

## Reproduzir

Na pasta `bd/`, execute `python3 tools/ab9_brushes.py` para atualizar os anéis e `python3 tools/ab9_letters.py` para atualizar os avanços, pesos e margens. Os scripts de autoria usam Python 3.10 ou mais recente com NumPy, SciPy e Pillow. O ajuste tipográfico compila o cálculo de cobertura em C++17 com g++. Depois rode `python3 build.py` e os três passes do lote. A cena usa apenas o JavaScript gerado e o motor no navegador.
