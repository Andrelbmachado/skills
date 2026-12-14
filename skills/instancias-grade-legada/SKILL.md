---
name: instancias-grade-legada
description: Reconstituir pilhas de grades, índices de instâncias e rampas de distância dos nós Point Instance e Attribute Randomize do Blender 2.93.
---

# Instâncias de uma grade no Blender 2.93

Aplique após o inventário de `recriar-cena-por-item` e a leitura do grafo com `nos-procedurais`. O exemplo executável é `scenes/spherical-eye_geometry-nodes-demo.js`.

## Separar estrutura e ruído

1. Fatore o número de instâncias. A subdivisão de nível L de uma grade com N vértices por lado produz `(N-1)*2**L+1` pontos por lado. Em Spherical Eye há 13.690 esferas em dez camadas de 37 × 37. O dossiê também conta o objeto que instancia as esferas.
2. Calcule a transformação do nó Transform em Z-up. Aplique Scale, Euler XYZ e Translation nessa ordem. Confira a conversão de um escalar para três componentes iguais. No Attribute Mix entre a posição e um vetor aleatório só em Z, X e Y preservam a estrutura periódica.
3. Localize esferas isoladas pela área e circularidade. Com os centros correspondentes nas duas câmeras, encontre o ponto médio do segmento mais curto entre os dois raios de projeção. Descarte os pares com erro de reprojeção alto ou raios incompatíveis em metros. Use estes centros como medições para inferir os parâmetros da grade. Evite armazenar posições por vista.
4. Desfaça a parte XY da transformação para cada altura candidata. Meça a distância das coordenadas em unidades da grade ao inteiro mais próximo. Os picos de concordância revelam as camadas. Neste exemplo as alturas vão de 0 a 0,9 m em passos de 0,1 m. A borda recebe a correção de Catmull-Clark nos cantos.

## Recuperar a ordem

No Blender 2.93, sem o atributo id, a sequência de índices vem de lrand48 com semente 0. O canal Z de Attribute Randomize usa o hash Jenkins Lookup3 de três inteiros, com a semente do nó, o índice aleatório e 1059217, dividido por 2³². A semente do nó por si só é insuficiente. O índice depende também da ordem dos vértices.

Enumere primeiro os vértices de controle de todas as camadas, depois os pontos das arestas e por último os interiores de cada face. Confira o sentido de cada grupo com as medidas 3D. A ordem das faces pode estar invertida enquanto os pontos dentro de cada face permanecem em ordem crescente.

Se várias camadas compartilham a mesma topologia, estime uma única permutação de arestas por atribuição linear. Para cada par (aresta, índice), some sobre as camadas e amostras da aresta o custo de visibilidade nos mapas de profundidade do dossiê. Penalize uma esfera que se projeta sobre fundo ou cuja superfície avança sobre a profundidade medida. Dê crédito se a primeira superfície coincide com a medida e custo neutro se a esfera fica ocluída. A função `scipy.optimize.linear_sum_assignment` resolve a atribuição um a um. Armazene apenas a ordem de enumeração compartilhada.

## Recuperar o tamanho e conferir

Para os centros já conhecidos, converta os mapas de profundidade em amostras de superfície por meio de `item.json`. Calcule a distância ao ponto de superfície mais próximo nas seis vistas e agrupe pelo argumento da rampa, por exemplo a distância até o objeto focal. Use o limite inferior da distribuição de cada grupo, pois esferas internas ficam mais distantes das superfícies observadas. Ajuste segmentos de reta, estime as interseções e corrija o raio pela discretização da esfera.

Teste os dois passes de IDs com as mesmas esferas fechadas. Para reduzir custo, use níveis de detalhes conforme o raio e a distância até o foco do grupo, preserve as normais esféricas e reúna as instâncias em uma malha indexada. Reavalie as duas vistas ao mudar a tesselação.

Em fundos pretos, compare o desfoque de campo com a captura sem pós. O céu pode receber um raio de desfoque muito grande e espalhar luz de partículas próximas. Em Spherical Eye, limitar `maxPx` a 1,85 em 960 × 540 reduziu esse halo. Meça a mediana em série com o custo do desfoque incluído.
