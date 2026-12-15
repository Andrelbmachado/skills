---
name: contatos-por-subdivisao
description: Separe regiões de um sólido compartilhado quando os IDs de pelo, pele, tecido ou sombra se entrelaçam em duas vistas e a profundidade do dossiê pertence ao conjunto.
---

# Contatos por subdivisão

Use quando o dossiê mostra um único volume e o render alterna vários objetos em contato sobre a superfície. Em `blender-5.3-splash`, por exemplo, a linha de sombra da ponte se cruza com os blocos e é o próprio volume da ponte que determina sua oclusão. Em peças separáveis como flores, botões salientes e acessórios que cruzam o corpo, reconstrua primeiro os sólidos individuais que o dossiê permitir distinguir.

1. Verifique as caixas e o centro óptico. Se o sensor for horizontal, calcule a distância focal em pixels por `largura * lente / sensor_x` e use a largura também para o desvio vertical. Use a mesma lente e o mesmo desvio na órbita. A distância até o pivô é a de `orbit20.json`.
2. Reconstrua o sólido em metros pela interseção dos perfis, das caixas e das profundidades ortográficas. Prolongue atrás dos vizinhos que estiverem à frente. Mantenha o verso e as faces fora do campo. Simplifique o sólido antes de resolver as fronteiras.
3. Rasterize os triângulos do conjunto guardando a face de menor profundidade por raio, com interpolação em perspectiva. Descarte as observações onde outro conjunto oculta o contato. Associe à face as etiquetas das duas vistas em que ela foi vista.
4. Refine apenas as faces com conflito. Divida cada aresta ao meio e os triângulos correspondentes em quatro. Memorize as arestas pelo par ordenado de índices. Propague cada novo vértice ao vizinho que compartilha aquela aresta. Se o vizinho só recebe um ou dois cortes, forme dois ou três triângulos. Isso evita fendas sem mudar a forma.
5. Refaça a visibilidade a cada nível até estabilizar a IoU. Em conflitos residuais, use voto majoritário. No exemplo, a câmera pesa 1,8 e a órbita pesa 1. Continue o material nas faces ocultas pelo vizinho mais próximo em 3D. Separe os índices por nome Blender e quantize todos os vértices do conjunto com a mesma origem e o mesmo passo.
6. Para guache, estime os tons em pequenas células no espaço do modelo e ajuste um campo radial suave de cor por conjunto. Controle o raio em metros. Nos olhos e focinhos, defina a íris, o brilho e os contornos no referencial da cabeça. Aplique as pinceladas no espaço do objeto.
7. Confira separadamente os dois passes do navegador. A quantização da malha, a precisão das arestas do rasterizador e o arredondamento da distância da órbita afetam contatos finos. Na ponte, passar de seis para oito níveis na linha de sombra elevou a IoU estrita na órbita de 0,833 para 0,906 no teste de autoria, antes da quantização.

Em `bd/`, `python3 tools/ab13_53.py --caixas` cria o inventário e substitui as peças por caixas para inspecionar a pose. Rode sem argumentos para reconstruir a versão completa. O script compila temporariamente `tools/ab13_53.cpp` e mantém os materiais escritos à mão no JS. As imagens `diagnostico0.png` e `diagnostico1.png` servem para depuração local. Use `shot.mjs`, `item_score.py` e `score.py` para os resultados.

A separação registra as regiões expostas de um conjunto fixo. Não recupera a anatomia interna debaixo da pelagem e pode precisar de reconstrução adicional para animar componentes separadamente.
