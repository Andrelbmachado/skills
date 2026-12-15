---
name: lentes-por-tangencia
description: Ajustar dois olhos ou peças elipsoidais inclinadas ao enquadramento e à órbita quando o dossiê reúne tanto o suporte como a lente.
---

# Lentes por tangência

Aplique depois do inventário e da medição das caixas. Em `tiger`, o grupo do dossiê reúne pele, dentes e olhos. O passo ortográfico de 60 mm é grande em relação às córneas. A malha de referência que produz o ID das lentes fica em parte sob as pálpebras. O alvo do ajuste é o volume transparente exposto entre as pálpebras.

1. Separe cada componente conectado do ID, ordene pelo centro horizontal e confira a correspondência nas duas poses. Se os componentes estiverem unidos ou a ordem se inverter durante a órbita, use a projeção das caixas individuais para associá-los.
2. Calcule os raios dos centros dos pixels, incluindo uma margem exterior de alguns pixels. Use a câmera original, o pivô da órbita e o raio focal em pixels. Para cada peça, escolha a posição e o tamanho iniciais usando sua caixa e a direção anatômica provável. A espessura raramente é identificável só pelas silhuetas.
3. Para um candidato com centro C, raios R e rotação Q, transforme a origem e a direção do raio em coordenadas da esfera unitária. Use `p = Q⁻¹(olho-C) / R` e `d = Q⁻¹(direção) / R`, com as divisões feitas componente a componente. O vetor do centro ao ponto mais próximo da reta é `p - d (d·p) / (d·d)`. Confira que o ponto está à frente do olho.
4. Seja r a norma desse vetor. A penalidade por raio é `max(0, sinal × (r−1) + margem)` com sinal positivo dentro e negativo fora da peça. Ajuste por mínimos quadrados nas duas poses simultaneamente. A margem deve ser da ordem de meio pixel dividido pelo raio aparente. Em uma lente de raio aparente de 10 pixels, a margem é 0,05.
5. Escave o encaixe no suporte, instale o globo e a íris atrás da lente e reduza o comprimento do pelo na borda. Confira de novo as duas máscaras. No tigre, um globo adiantado cobriu a periferia da córnea. Mesmo com os elipsoides no lugar, a IoU caiu de 0,895 para 0,75 no diagnóstico de oclusão.

Em `bd/`, execute `python3 tools/ab11_tiger.py` para regenerar os parâmetros. A função `corneas()` mede as duas lentes com NumPy, SciPy e OpenCV. A cena web precisa apenas de dois centros, dois trios de raios e duas orientações. A curvatura sob a pálpebra é uma aproximação.
