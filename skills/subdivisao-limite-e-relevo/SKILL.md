---
name: subdivisao-limite-e-relevo
description: Reproduzir a superfície limite do modificador Subdivision Surface e calcular em WGSL o gradiente de um relevo UV periódico. Use quando a malha de controle e a subdividida tiverem dimensões próximas e silhuetas diferentes.
---

# Subdivisão e relevo UV

Em `field_at_index`, a caixa tem dois metros em cada eixo. A frente do dossiê chega a 0,98712 m do centro, enquanto o topo chega a 0,99734 m. Uma esfera de raio constante perde pontos na borda nas duas vistas.

## Recuperar a superfície limite

1. Confira a contagem da malha de controle. Para uma esfera UV com `s` segmentos e `r` intervalos entre os polos, espere `s * (r - 1) + 2` vértices. O exemplo tem 32 segmentos, 16 intervalos e 482 vértices. Compartilhe os polos e a costura. Preserve os quadriláteros e os triângulos das calotas.
2. Chame `ctx.org.subdivide({positions, faces}, render_levels)`. Os dois níveis do exemplo dão 7.938 vértices e 15.872 triângulos. Mantenha também `mesh.faces` para obter a vizinhança dos quadriláteros antes da triangulação.
3. Para uma malha fechada de quadriláteros sem vincos, seja `n` a valência de um vértice `p`. Some o próximo vértice de cada face incidente em `E` e o oposto em `D`. A posição limite vale `(n² p + 4 E + D) / (n (n + 5))`. Use as posições originais em todas as somas e recalcule as normais no fim. Fronteiras abertas e vincos exigem as regras próprias do modificador.
4. Compare as dimensões com as profundidades ortográficas, lembrando que o centro de um pixel pode cair ao lado do extremo. Meça a mesma malha em duas vistas. Na esfera do exemplo o IoU da malha de controle era 0,9863 e 0,9865. A superfície limite levou os valores a 0,9999 e 0,9998.

## Traduzir o relevo em uma normal

- Siga os links a partir do Material Output. A árvore de ruído deste exemplo está desconectada da entrada de altura. A variação usada pelo Bump vem de duas ondas Ping-Pong combinadas com Smooth Minimum. Nos quadros 73, 121 e 169 os pixels RGB são idênticos. Sem variação no comprimento das arestas, os termos constantes do campo de estiramento desaparecem ao derivar a altura.
- Quando a saída de Value não estiver no dump, estime a frequência no dossiê. Na frente ortográfica, junto ao equador, a repetição é de aproximadamente 28 pixels no sentido horizontal e 14 no vertical. Multiplique pelo passo em metros e compare com a circunferência e o comprimento de um meridiano. São 50 ciclos em cada coordenada. Uma onda Ping-Pong tem duas rampas por ciclo.
- Para `h = min(a, b) - max(0, 1 - |a - b|)³ / 6`, defina `w = max(0, 1 - |a - b|)² / 2`. Se `a > b`, o gradiente é `w ∇a + (1 - w) ∇b`. Troque os pesos se `a < b`. Converta as derivadas de UV para metros nos vetores tangentes e aplique a distância do Bump antes de normalizar. O gradiente analítico evita costuras nas diferenças finitas.
- Em uma superfície preta sob um mundo constante, calibre o brilho do material em função do ângulo entre normal e direção de observação. Em `scenes/field_at_index.js`, o cosseno geométrico controla a curva de reflexão e sua diferença para o cosseno perturbado modula o relevo. Os coeficientes são globais e se aplicam à volta inteira da peça.

## Medição

Em `bd/`, execute os comandos de imagem e ID pass do lote para `field_at_index`, quadro 121, tempo 5 e distância orbital 5,8806. Compare o erro da borda e do interior separadamente para distinguir antialiasing de erro de material. No ID pass, conte a interseção e a união sem dilatação.
