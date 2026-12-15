---
name: casco-por-oclusao
description: Reconstrua sólidos separados por item quando móveis, personagens e acessórios se ocultam nas duas vistas em perspectiva e dividem profundidades ortográficas do dossiê.
---
# Casco por oclusão

Na sala de `mr_elephant`, retirar do corpo todo o espaço ocupado pela silhueta da xícara abriria um furo no peito. A decisão depende de qual peça está à frente. Aplique a restrição de contorno onde a câmera poderia enxergar o objeto e recupere as regiões escondidas pelos apoios métricos.

1. Converta os parâmetros reais da câmera e da órbita para duas matrizes de projeção. Confira o sinal da rotação e o deslocamento de meio pixel. Faça um inventário por objeto com as áreas nas duas vistas, grupo do dossiê e caixa métrica.
2. Monte volumes iniciais na orientação de cada peça. Use perfis de revolução para pés e frascos, seções para molduras e caixas para o mobiliário. Renderize a profundidade de cada volume separadamente. Para cada pixel de referência, guarde a profundidade do volume cujo ID aparece ali.
3. Teste a peça contra os vizinhos. Onde o primeiro encontro com sua caixa está depois do vizinho, a silhueta pode continuar atrás dele. Para uma caixa muito vazia, combine a profundidade de entrada com a do centro. Verifique as exceções de contato na órbita e registre a ordem física dos objetos.
4. Em cada vista, forme o campo de distância assinado da região permitida, incluindo a parte oclusa. Fora do quadro a câmera nada afirma. Em uma grade 3D local, combine esses campos em metros com a caixa e as profundidades ortográficas do dossiê. Cada profundidade elimina a matéria anterior ao primeiro contato na sua direção. Oito direções ainda deixam ambiguidade em cavidades e lâminas muito próximas.
5. Extraia a isosuperfície, suavize preservando o volume e recalcule a visibilidade com as novas formas. Refaça primeiro os itens cujas interseções provocam mais erros. Nos elementos finos, aumente a resolução local ou use um perfil analítico. Para uma filigrana em chapa, alinhe a grade com o metal e preserve os vazios.
6. Simplifique por peça. Compare novamente os IDs de ambas as vistas com a mesma malha, inclusive onde há materiais sobrepostos. Separe a geometria pela construção física das partes. Conserve os nomes Blender e avalie cada parte individualmente.
7. Para a luz indireta, ajuste uma cor por material ou gradientes suaves no espaço do objeto e funções radiais ancoradas nas lâmpadas. Calcule brilho e acabamento a partir da normal e posição 3D. Use a referência só para aferir os coeficientes durante a autoria.

Em `bd/`, `python3 tools/ab12_elephant.py --inventario` escreve o levantamento. `--proxy` substitui as peças por caixas para testar a câmera. Rode sem argumentos para restaurar os sólidos e os parâmetros de luz. O programa compila `tools/ab12_elephant.cpp` temporariamente com g++ e atualiza a região delimitada do JS. Os resultados do rasterizador local são diagnósticos. Faça as medições de entrega com Chromium, `shot.mjs`, `item_score.py` e `score.py`.
