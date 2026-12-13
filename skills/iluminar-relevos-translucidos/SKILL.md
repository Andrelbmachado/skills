---
name: iluminar-relevos-translucidos
description: Aproximar sombras locais, brilho e transmissão em superfícies com relevo periódico e espalhamento subsuperficial no Chromium por software.
---

# Iluminar relevos translúcidos

Use em peças com células repetidas, seção conhecida e sem saliências que cubram umas às outras na vista de topo. Em Chocolate, um termo difuso único deixava a base uniforme e perdia a passagem de luz pelos chanfros das extremidades.

1. Reconstrua a peça inteira, incluindo laterais e fundo. Extraia do dossiê a altura da crista, a largura da cavidade, o espaçamento entre células e a normal ao longo do chanfro. Confira os dois passes de ID antes de ajustar a luz.
2. Calcule a posição local centrada na célula por `u = (fract(p / passo) - 0.5) * passo` nos eixos do plano. Desconte a origem da grade antes da divisão. Na borda final, limite a posição ao interior da última célula para impedir que a lateral caia na primeira.
3. Para cada fonte, obtenha a direção unitária `L` do fragmento até a luz. Em cada eixo horizontal, a distância ao plano da próxima crista é `(raio - u * sign(L)) / max(abs(L), epsilon)`. No interior use o raio da abertura. No exterior use o passo menos o raio externo do ressalto. Descarte cristas que cairiam além da borda da peça.
4. Tome a menor distância positiva `d` e compare `p.y + d * L.y` com a altura do ressalto. Uma faixa de transição da ordem de `d * raio_da_luz / distancia_da_luz` suaviza a sombra. Desligue a oclusão no topo e na parede vertical externa.
5. Aproxime a transmissão pelo comprimento do trajeto dentro do material. Para incidência superior, use `max(0, altura - p.y) / max(L.y, epsilon)`. Para luz lateral, meça a distância à extremidade iluminada. Combine termos `exp(-comprimento / raio)` por canal. No chocolate, o vermelho percorre distâncias maiores que o verde. Use a normal e o vetor de visão para o brilho, com a contribuição de cada fonte atenuada pelo quadrado da distância.
6. Compare as cores em conjuntos de faces equivalentes, agrupando paredes, fundos e chanfros pela normal e pela posição local. Ajuste coeficientes comuns a todas as células. Preserve a mesma geometria na órbita e na foto. Confira o limite do círculo de confusão no contorno, pois o céu pode espalhar uma auréola além do objeto.

O modelo aproxima o espalhamento de uma peça homogênea e isolada. Outras peças projetando sombras, sobreposições e refração exigem um tratamento próprio.
