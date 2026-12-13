---
name: grade-por-profundidade
description: Recuperar patamares, classes e giros de instâncias sobre uma grade usando a planta métrica do dossiê, sem precisar dos vértices de origem.
---

# Grade por profundidade

Use em demonstrações com Array, Displace e Point Instance quando a caixa do emissor é vazia e o dossiê reúne todas as instâncias. Antes de modelar, confira a câmera e o inventário segundo `recriar-cena-por-item`.

1. Leia o PNG de profundidade superior em 16 bits. Para o eixo de visão −Y, a altura de cada amostra válida é `center_yup[1] - near - (65535 - valor) * (far - near) / 65534`. Posicione o centro de cada pixel no plano XZ com `m_per_px`, `right_yup` e `up_yup`.
2. Use contagens dos Arrays, período das bordas e centro do conjunto para recuperar o passo e a alternância das fileiras. Confirme os centros em células distantes. Um erro pequeno no passo se acumula até o fim do tabuleiro.
3. Restrinja a amostragem ao interior de cada célula. Identifique os patamares no histograma da altura. Um percentil baixo (15% em Hexgrid) descarta construções sem descer até a borda inclinada.
4. Subtraia o patamar local. Classifique cada instância pelo máximo residual e calcule seu giro entre os ângulos permitidos pelos nós. Em pares, use a direção principal da covariância e resolva a meia volta pelo deslocamento do centroide. Em telhados, escolha a hipótese que minimiza o erro do perfil em duas águas. Em barcos, compare a planta com um pentágono nas orientações possíveis.
5. Modele um sólido por tipo e reutilize-o. A caixa no dump já está em coordenadas mundiais. Remova a escala do objeto no mostruário quando o nó só copia sua malha local. Para copas por revolução, alinhe as amostras dos vários exemplares pelo centro e tire a mediana por faixa de raio. Reconstrua também as faces inferiores e os troncos.
6. Confira quantidades com `scene.json` e valide a mesma geometria nos dois passes de ID. Conte separadamente os controladores sem malha e os objetos cuja área é inferior ao mínimo da ferramenta.

## Exemplo reproduzível

Em `bd/`, execute `python3 tools/ab6_hexgrid.py`. A saída corresponde ao campo `rows` em `scenes/hexgrid_blender_geometry_nodes_demo.js`. A grade de 20 × 24 células contém cinco patamares, 226 tampas de relva, 116 pares de árvores, 32 casas e 8 barcos. A classificação usa somente a vista superior do dossiê. O mapa vale para o quadro 157.

A câmera foi salva em formato quadrado. O Blender preserva o campo horizontal com sensor AUTO quando a saída passa para 960 × 540. Nesse caso use `2 * atan(tan(fovQuadrado / 2) * altura / largura)` para o campo vertical da captura.

## Custo de luz no tabuleiro

Se o sol for fixo, envie ao material os desníveis dos seis vizinhos em coordenadas da grade. A projeção do vetor de luz na normal de cada lado dá a extensão da sombra para cada metro de desnível. Compare essa extensão à distância do fragmento ao lado no plano da célula. Inclua o sinal do eixo de cada fileira. Em Hexgrid as fileiras crescem para −Z, por isso o vizinho na direção de +Z tem índice de linha um a menos. Assim a luz segue o tabuleiro nas duas vistas sem precisar calcular mapas de sombra para centenas de instâncias por quadro.
