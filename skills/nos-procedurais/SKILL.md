---
name: nos-procedurais
description: Recriar demos de Shader e Geometry Nodes com dados parciais de scene.json. Inclui sementes de grade, shaders WGSL, referências de simulação e medição em Chromium por software.
---
# Recriar nós procedurais

1. Faça o inventário e a primeira medição conforme `recriar-cena-por-item`. Antes de ajustar geometria, calcule a interseção sobre união entre cada ID da referência e `dossier/<item>/ref_mask.png` na mesma resolução. Um Empty pode ter nome e cor no inventário e zero pixels. Mantenha o controle no mundo, sem fabricar uma malha para ele. Registre separadamente os totais do inventário e de `item_score.py`.
2. Comece em Material Output e Group Output. Siga os links de trás para frente e entre nos grupos conectados. Um ramo ligado só ao Viewer não afeta a imagem. A lista de valores de entrada pode omitir saídas de Value, parâmetros do modificador e pontos da ColorRamp. Documente como foram inferidos e compare os quadros disponíveis antes de supor movimento.
3. Em câmera ortográfica use `ctx.cam(p, q, fovY, {orthoScale})`. A escala é a dimensão maior no ajuste AUTO. Para perspectiva horizontal derive `2 * atan(sensorX / (2 * lens) * h / w)`. Em build, use `ctx.R.ow` e `ctx.R.oh` para o tamanho de saída. O preset de qualidade pode zerar temporariamente as dimensões internas.
4. Confira a geometria e a câmera no ID pass. Mantenha a mesma cena para os dois passes. Se uma simulação parece ter histórico na foto e só uma emissão no ID, reporte a discrepância com as áreas e o IoU entre as máscaras fornecidas. Preserve o critério do lote.

## Inferir uma semente sem gravar o desenho

Em uma grade, a periodicidade do dossiê fornece o número de células. Use a escala e os eixos de `item.json` para medir a altura nos pontos médios das arestas, separando tubos grossos, tubos finos e esferas terminais. Compare a seleção interior com o bit mais alto de `hash_uint2(índice, semente)` para identificar uma semente candidata e a ordem de enumeração. Desconsidere a borda se o custo dela vier de um Switch de Edge Neighbors.

Recalcule a árvore inteira por Dijkstra com o par (distância, índice) como prioridade. Só atualize o antecessor quando o custo diminuir. No labirinto de 20 × 20, a numeração vertical é `19*x+y` e a horizontal é `380+19*y+x`. A semente 422 reproduz as 399 arestas. No grafo dual, cada ponto médio livre liga os centros das faces vizinhas. O segundo Shortest Edge Paths tem custo unitário e uma busca em largura encontra a solução. O código final precisa apenas dos parâmetros e dos algoritmos.

## Shaders e desempenho

- `ctx.shaderMaterial(nome, corpo, { lib, params })` usa o caminho de materiais do motor. O corpo WGSL devolve uma estrutura Mat. Em `ctx.emissionShader` basta definir `let rgb` com três canais lineares. Coloque funções em `lib` e valores em `MP[mpb + n]` (grupos de quatro floats). Para animar, use `F.misc.z` em segundos ou `ctx.shaderParams(material, valores)` sem recompilar a variante.
- Em um corte do Perlin 4D com duas coordenadas constantes, pré-interpole os gradientes nessas dimensões. Envie os coeficientes para o shader e calcule as demais coordenadas por fragmento. Em um SDF iterado, confira se o último fator positivo se cancela no quociente entre comprimento e escala acumulada.
- Para Standard, use `ctx.look({tonemap: 'standard'})` com MR ligado. Se o shader já aplica uma curva de exibição, deixe a conversão final para sRGB a cargo do motor. Ao desativar o pós, desative também `taa` para impedir jitter sem resolução temporal.
- Execute os tempos finais em série. O runner mede a mediana de dez capturas após aquecimento no instante fixado. Isso exclui o custo de construir a cena e de avançar a simulação. Em cenas caras, registre também esse custo separadamente.

## Simulação com câmera no interior da nuvem

Se não houver interação entre partículas e as forças dependerem apenas da posição e do tempo, ao saltar para um quadro recalcule só os lotes que ainda podem estar vivos. Preserve a semente de cada quadro de emissão, o limite de idade e a ordem de integração da Simulation Zone. Teste uma sequência com retrocesso e compare os vértices ou as imagens do mesmo quadro.

Para esferas opacas vistas de fora, a calota até a tangente tem abertura angular de `acos(raio / distância_ao_olho)`. Reconstrua as normais da esfera e reúna as calotas em uma malha. Com a câmera fixa, essa construção conserva a silhueta e evita processar a face traseira das esferas. Confronte o resultado com a distribuição de tons do mundo e com o ID pass.

## Contar seções de uma curva

Use os totais de vértices e triângulos para separar o piso e as bordas de um percurso. Em `raycast-minigame` o piso tem um furo, o que iguala os dois totais na triangulação sem centros adicionais. Cada seção quadrada de Curve to Mesh acrescenta quatro vértices e oito triângulos, portanto existem (1.520 − 852) / 4 = 167 seções. Verifique o perfil na vista superior do dossiê. A trajetória parte da direção local X transformada pelo quaternion do taco. O grafo aplica a margem 0,999 à posição absoluta de cada acerto. A guia e a trilha contribuem com sua forma inteira para o ID, mesmo sendo translúcidas na foto.

Quando o emissor é planar e faltam as posições das instâncias, consulte `particulas-em-disco`. Em malhas dispersas com relevo, consulte `ajuste-de-instancias-em-duas-vistas`. Para uma grade, consulte `grade-por-profundidade`. Se o dossiê contém normais e profundidades de vários ângulos, consulte `instancias-por-normais`.
