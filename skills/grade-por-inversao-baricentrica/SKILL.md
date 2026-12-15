---
name: grade-por-inversao-baricentrica
description: Recuperar a malha regular de um vale coberto por tufos e estimar o deslocamento de uma câmera presa a um osso entre três quadros.
---

# Grade por inversão baricêntrica

Em `temple`, o terreno ocupa quase todo o dossiê de `Landscape_Small`. O capim pertence a outro ID na referência, mas está incorporado às seis vistas do terreno. Siga primeiro `recriar-cena-por-item`, `perfis-com-profundidade` e `tufos-em-terreno`.

1. Confira a contagem de vértices e triângulos no objeto sem as instâncias. Os 40.000 vértices e 79.202 triângulos correspondem a 200 × 200 nós e duas faces por célula. A posição dos extremos vem da caixa de 580,2152 m. Uma grade construída à resolução da planta perde o relevo entre dois pixels.
2. Converta a profundidade de 16 bits em altura. O exportador trunca o valor ao salvar o PNG. Use o centro do intervalo de quantização e a escala da vista. Rejeite o fundo e separe a vegetação pelo material. Uma planta escura sobre o solo também produz uma profundidade válida.
3. Para cada amostra de altura, calcule as frações locais `u, v` na célula. Nas duas triangulações possíveis, o peso do vértice 11 é `min(u,v)` ou `max(0,u+v−1)`. Com esse peso `f`, a linha da matriz esparsa A é `(1−u−v+f, u−f, v−f, f)`.
4. Resolva para as alturas dos nós minimizando o resíduo de `A h` contra as amostras, com penalidade para o Laplaciano de h. Compare o erro mediano das diagonais antes de reduzir a regularização. Para o vale, a diagonal 00–11 deu 0,95 mm de erro mediano nas amostras retidas. Sob tufos densos, uma estimativa local do solo evita picos nos nós pouco observados.
5. Aplique os mesmos pesos para enraizar os tufos no JS e no rasterizador de autoria. Otimize posição e escala do tufo inteiro nas duas vistas. Remova temporariamente a cobertura de cada tufo e conte só os pixels novos que passam no teste de profundidade do relevo. Ignore a penalidade atrás de uma torre próxima. As duas vistas orientam esse ajuste e a forma permanece a mesma nas duas.
6. Quando a câmera depende de uma armadura sem transformação mundial nos demais quadros, rastreie cantos das montanhas e dos telhados com Lucas–Kanade piramidal. Rejeite correspondências que não retornem à origem. Recupere a posição mundial dos pontos do relevo com a grade reconstruída. Para os outros objetos, use a distância característica das faces. Ajuste seis parâmetros de movimento rígido por mínimos quadrados robustos, mantendo a lente. Interpole apenas dentro do intervalo observado e preserve a pose exata no quadro de controle.

## Reproduzir

Em `bd/`, execute `python3 tools/ab12_temple.py` com NumPy, SciPy, Pillow, OpenCV e g++ com C++17. O script atualiza apenas as cotas e as 5.000 poses de capim em `scenes/temple.js` e imprime as estimativas das duas poses auxiliares. Os materiais e os perfis do pagode são escritos à mão. Para repetir os três passes, use `BD_SWIFTSHADER=1 python3 tools/ab12_measure.py --capture --id temple`.
