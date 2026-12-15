---
name: secoes-por-fusao-ortografica
description: Use para sólidos de topologia variável, como dedos encostados ou faixas espessas que se dobram e tocam o chão, quando há profundidades e normais ortográficas.
---

# Sólidos por cortes horizontais

Depois do inventário e das caixas de `recriar-cena-por-item`, compare o recorte do dossiê com o ID por objeto. Um plano de estúdio incluído na planta pode ter zero pixels na câmera e na órbita. Verifique também a cor de fundo no passe web. Avaliar só os IDs acima do corte deixa passar uma superfície extra no fundo.

## Autoria

1. Leia a escala e os vetores de cada vista conforme `perfis-com-profundidade`. Calcule o intervalo realmente ocupado. No tecido do quadro 64 a cota máxima é 2,386 m, enquanto a caixa alinhada aos eixos termina perto de 3,86 m.
2. Para cada corte horizontal, projete a grade XZ nas seis vistas. Um ponto à frente da primeira superfície está fora do sólido. Multiplique o erro de profundidade pelo cosseno entre normal e direção para o observador, limitado a [0,18, 1]. Isso reduz os sulcos em incidência rasante. Use também a distância assinada até a silhueta. No exterior da máscara prolongue a profundidade da amostra válida mais próxima.
3. Tome o máximo das distâncias de exclusão. Limite os valores positivos a dois passos e aplique um filtro gaussiano com desvio de 0,62 passo nos três eixos. Trace as curvas de nível de cada corte, simplifique em frações do passo e conserve anéis internos. Confira se o sólido está dentro dos limites antes de fechar as fatias extremas.
4. No navegador ordene os cruzamentos por linha. A paridade decide o sinal, e o segmento mais próximo determina a distância. Interpole entre cortes e gere a superfície com `ctx.org.sdf`. O número de anéis pode mudar a cada altura. Uma dobra pode se separar em duas sem costura artificial.
5. Para a sombra, lance raios entre o receptor e a área da fonte. O mesmo campo identifica interseções, inclusive as partes inferiores. Para uma pedra com estrias artificiais da amostragem, filtre a normal pela vizinhança dos triângulos conservando suas posições.
6. Meça os dois passes. Uma concavidade invisível nas seis vistas pode continuar preenchida. Uma lâmina aberta, como a neve ao redor da escultura, pede um perfil próprio entre as bordas e pode desaparecer na fusão de sólidos.

## Reprodução

Em `bd/`, execute `python3 tools/ab11_sections.py` com NumPy, SciPy, Pillow, OpenCV e scikit-image. O script atualiza as seções de `auto_masking_options.js` e `cloth_inner_springs.js`. O código em `scenes/_ab11_sections.js` recria os sólidos sem leituras externas. Depois rode `BD_SWIFTSHADER=1 python3 tools/ab11_measure.py --capture --id auto_masking_options --id cloth_inner_springs`.
