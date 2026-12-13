---
name: fratura-por-planos
description: Use ao reconstruir Geometry Nodes que corta um sólido convexo por planos pseudoaleatórios e gira os fragmentos em torno das normais de corte.
---

# Inferir os cortes de um sólido convexo

Aplique este método quando a árvore de Geometry Nodes combina uma grade maior que o objeto, dois nós de diferença booleana com orientação oposta, rotação por eixo e uma zona de simulação. O exemplo de `mesh_fracturing` tem o centro de rotação e todos os planos de corte na origem.

## Recuperar parâmetros ausentes

1. Reconstrua pontos 3D das vistas ortográficas do dossiê com a convenção de profundidade de `item.json`. Agrupe pixels pela cor da normal. Ajuste um plano a cada grupo por mínimos quadrados e escolha o sinal da normal pela cor. Descarte grupos pequenos ou com sentido incompatível.
2. Separe as faces pelo produto escalar entre normal e centroide. Para um cubo de lado 2 m cortado e girado pela origem, o valor esperado é 0 nos cortes e 1 nas faces originais. Rotações rígidas preservam essas distâncias.
3. Reproduza a saída vetorial de Random Value a partir de Seed, ID e índice da componente. Para esta cena, use o hash de três inteiros `(0, quadro, componente)`, converta de Z-up para Y-up e normalize. O último eixo deve ser paralelo a uma normal de corte. Identifique o quadro correspondente.
4. A penúltima normal foi girada em torno do último eixo e conserva a projeção nele. Busque os fragmentos com essa projeção, ajuste o sinal da normal e estime o giro no plano perpendicular com `atan2`. O sinal do centroide em relação ao último plano indica o lado do fragmento.
5. Desfaça todas as rotações em ordem inversa nos centroides e nas normais exteriores. Refine o giro minimizando o desvio das normais recuperadas em relação aos eixos originais do cubo. Confira os limites da caixa 3D nas três dimensões.

O comando `python3 tools/ab7_mesh.py` estima o último corte, o intervalo e o ângulo com NumPy, SciPy e Pillow. Em `mesh_fracturing` encontrou o quadro 111, o intervalo de 10 quadros e 0,18330880 rad por etapa.

## Reconstruir e validar

- Recorte os polígonos de cada peça pelos dois semiespaços do plano. Reúna os pontos únicos da interseção e ordene-os em torno do centro da seção para fechar cada metade com a normal voltada para fora.
- Gire as metades em sentidos opostos pela fórmula de Rodrigues. Guarde o estado após cada etapa completa e interpole o giro em curso. Recomece do sólido original ao retroceder na animação.
- Conte as arestas orientadas por peça. Toda aresta deve ter sua reversa e o volume assinado total deve conservar o volume inicial. Triangule somente para renderizar.
- Confira se a máscara do dossiê, a fotografia e os ID passes representam o mesmo estado da simulação. Em caso de divergência, registre as medições da forma inferida. Qualquer ajuste de amplitude deve preservar um único estado 3D em todas as câmeras e passes.
