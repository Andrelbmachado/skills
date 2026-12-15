---
name: volumes-em-contato
description: Separe sólidos de materiais encostados, como casaco, franja e rosto, quando o dossiê traz profundidades do conjunto e há dois passes de IDs calibrados.
---
# Volumes em contato

Use depois de `recriar-cena-por-item`, `perfis-com-profundidade` e `casco-por-oclusao`.

Na cena 4.5, uma mesma série de seis vistas descreve a cauda, as orelhas e o pelo claro do cão. Estender a saia de pelos por toda a área encoberta pelo dorso colocou parte dela à frente do dorso. O primeiro casco acertou cinco dos 21 itens da frente que pertencem às figuras. Resolva o ponto de contato em duas passagens.

1. Faça um inventário com caixas do dump, áreas, grupo do dossiê e materiais. Confira o ajuste de sensor. Para `VERTICAL`, o campo de visão vertical do dump independe da mudança da proporção da tela.
2. Liste para cada peça as peças que podem ocultá-la. Considere separadamente as duas silhuetas em perspectiva. Combine cada região visível com as oclusões possíveis e reconstrua os primeiros sólidos por interseção com a caixa métrica e os planos de apoio das vistas ortográficas. Use a convenção de profundidade de cada vista.
3. Rasterize os sólidos juntos em um z-buffer por câmera. Use a profundidade do primeiro encontro como estimativa local do início do material. Um raio que atinge o fundo indica que ainda falta suporte. Ao interpolar profundidades na borda, mantenha esse raio fora do domínio de oclusão. É importante para separar mechas finas, dedos e armações.
4. Refaça o volume de cada peça. Para um ponto 3D, obtenha a distância assinada `s` ao contorno visível, positiva no interior, convertida em metros pela profundidade axial e pela focal em pixels. No domínio de um oclusor conhecido, admita também matéria depois da profundidade `z0` do primeiro casco, com uma folga `g`. O campo de restrição dessa vista vale `max(s, z - z0 - g)`. Fora desse domínio, vale `s`. Fora da imagem, use apenas os demais apoios.
5. Intersecte os campos das duas câmeras com os campos das vistas ortográficas e a caixa da peça. Extraia uma única isosuperfície fechada em coordenadas de mundo. Simplifique menos as mechas sobrepostas e os ramos com menos de três pixels de largura. Confira os índices após quantizar a geometria.
6. Para cada ID, conte por vizinho os pixels perdidos e ganhos. Se a franja aparece sobre o casaco, aumente a folga entre esses volumes. Se o chão aparece dentro da franja, inspecione as vistas ortográficas. O recorte por transparência do material nelas pode ser mais estreito que o contorno de geometria do ID. Nessa situação, amplie a vizinhança do mínimo local da profundidade.
7. Compare IoU estrita e nota do avaliador nas duas vistas, usando o mesmo sólido. A franja do splash 4.5 atingiu 0,8514 no teste local da órbita e caiu para 0,8496 no Chromium. Ampliar a vizinhança de apoio e preservar mais triângulos na franja elevou o resultado para 0,8642 após a compactação.

## Reprodução

Em `bd/`, use `python3 tools/ab13_45.py --inventario` para a tabela ou `--proxy` para projetar as caixas. Sem argumentos, o gerador compila o núcleo C++ em diretório temporário e substitui os dados geométricos e coeficientes de luz no JS. O processo usa Python, NumPy, SciPy, Pillow, OpenCV, scikit-image, fast-simplification 0.2.0 e g++ com C++17. Recompile com `python3 build.py` antes das capturas.

As instâncias de coleção sem índice de malha próprio seguem `tools/idpass_ref.py`. Na cena 4.5 o grupo é `GEO-paths-faint`. Para distingui-las na árvore da cena, conserve o nome Blender de cada instanciador no campo de nome e a identificação comum medida em `item`. Confira que a cor do grupo coincide com a cor das instâncias nas duas vistas.
