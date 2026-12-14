---
name: sol-rasante-no-relevo
description: Recuperar em código um terreno suavizado por Displace e inferir a luz rasante de uma Sky Texture com parâmetros ausentes. Usar quando a planta métrica descreve toda a superfície.
---

# Sol rasante no relevo

Em `flower_scattering`, a lâmpada Sun ilumina montículos que aparecem na sombra. O nó Sky Texture também fornece luz direta. Suas configurações faltam no dump. A direção do segundo disco pode ser estimada pelas sombras projetadas.

## Terreno

1. Confira o inventário, os IDs e o total de triângulos. A grade de 65 × 65 pontos com dois níveis de subdivisão resulta em 257 × 257 pontos e 131.072 triângulos. A contagem bate com o dossiê e não há instâncias adicionais no render.
2. Converta a profundidade da planta em altura segundo `perfis-com-profundidade`. Um campo de alturas requer apenas uma cota por ponto do plano horizontal. Verifique essa hipótese nas elevações laterais. Meça também as quatro margens da grade. A de `flower_scattering` tem leve ondulação no plano XZ.
3. Prolongue a altura pela amostra válida mais próxima na pequena faixa externa às margens. Expanda o campo em cossenos e conserve os modos necessários para reproduzir a **inclinação** do solo, incluindo a ondulação fina que afeta as sombras. Avalie a série em duas etapas, uma por eixo. Refaça a borda com os perfis medidos e recalcule as normais.
4. Em `bd/`, rode `python3 tools/ab9_flower.py` para gerar as amplitudes em µm e as margens em mm. O programa lê o dossiê e imprime o trecho de dados no fim de `scenes/flower_scattering.js`. A malha inteira é gerada em JS. Confira os dois ID passes antes de ajustar a luz.

## Separar duas direções solares

1. Para cada posição de superfície P e vetor unitário L rumo à fonte, calcule a menor folga angular aproximada ao longo do raio. Para distâncias positivas d, use o mínimo de `L.y − (altura(P.xz + d * L.xz) − P.y) / d`. Amostre por interpolação bilinear. Comece no passo da grade e aumente o intervalo gradualmente. Pare na borda ou quando o raio passar da altura máxima.
2. Se a folga é negativa, há uma crista à frente da fonte. O sinal é mais importante que o valor absoluto. Grave nos UVs as duas folgas por vértice. Converta em visibilidade no fragmento, com `smoothstep(-r, r, folga)` e r próximo do raio angular do disco. A folga varia suavemente no espaço mesmo onde a transição de luz é abrupta.
3. Para estimar uma fonte ausente, intersecte alguns milhares de raios da foto com o relevo. Exclua o céu, as silhuetas e os pontos com normal quase perpendicular ao observador. Para cada azimute candidato, obtenha a inclinação da crista mais alta. Teste várias elevações contra essa mesma série de inclinações. Compare a classificação luz/sombra com a separação entre os dois grupos de brilho do solo, por exemplo vermelho acima ou abaixo de 97 em 255 neste caso.
4. Refine a direção minimizando o erro absoluto da cor após somar as duas fontes e a luz ambiente. Inclua a parcela especular de Fresnel nos ângulos rasantes. Em `flower_scattering`, o segundo disco fica a cerca de 8° de elevação e −20° de azimute a partir de +X rumo a +Z. O shader usa parâmetros globais de material e iluminação. O relevo, a sombra e o brilho dependem da posição no mundo e da direção de observação.
5. Por último, confira a abertura e a distância focal da câmera. A profundidade de campo afeta sobretudo o contraste nas bordas distantes. Meça o tempo em série no Chromium por software.
