---
name: secoes-com-oclusores
description: Recuperar galhos finos, ferragens e flores entre peças opacas por seções métricas com limites de profundidade em duas perspectivas.
---

# Seções com oclusores

Use quando os contornos se cruzam e o dossiê reúne várias peças. Na praça
de Blender 4.0, a caixa do objeto `Cube` continha a fachada, o piso e a escada.
A caixa inteira cobriu a bicicleta. Separar os planos e abrir os dois vãos
foi necessário para usar a profundidade do edifício como apoio.

1. Monte a tabela de pose, caixa, grupo e área em cada câmera. Resolva a
   caixa orientada por `abs(R) @ tamanho = máximo - mínimo`. Confira as quinas e
   o enquadramento com a lente e o ajuste do sensor do dump. A tela pode ter
   outra proporção.
2. Faça uma primeira reconstrução volumétrica de cada grupo com as seis
   profundidades ortográficas e os perfis em perspectiva. Rasterize cada
   sólido separadamente. Para cada pixel, guarde a primeira interseção do
   objeto indicado pelo passe de IDs. Use a profundidade do centro apenas
   como estimativa onde falta apoio.
3. No campo de cada sólido, aplique a restrição de uma silhueta até o
   primeiro obstáculo. Um ponto mais profundo pode pertencer à peça
   escondida. Teste essa possibilidade em cada um dos quatro raios vizinhos
   antes da interpolação bilinear. Converta tanto a diferença de profundidade
   quanto a distância ao contorno para a mesma unidade. Misturar metros com
   células reabre as interseções entre as folhas de uma copa.
4. Para ramos estreitos, intercepte cada raio com a caixa local. Dentro do
   intervalo, procure um centro de seção com raio compatível nas duas vistas.
   Pondere o desvio das elevações e a continuidade da espessura. No encontro
   com um muro, limite a busca à profundidade da face externa. Isso mantém as
   flores do lado da rua, mesmo se a caixa da planta atravessar o muro.
5. Una as seções arredondadas das duas vistas em uma grade isotrópica local.
   Aplique as restrições de visibilidade, extraia a superfície fechada e
   simplifique. Para peças repetidas prefira o mesmo modelo físico em cada
   pose. Veja também `calcamento-por-copias` e `raios-cruzados-por-consenso`.
6. Depois da quantização, meça de novo incluindo as peças atrás do objeto.
   Uma folha deslocada pode manter a sua pontuação e cobrir a flor vizinha.
   Confira a IoU estrita além do F1 de fios e traços do avaliador oficial.

Em `bd/`, use `python3 tools/ab14_40.py --inventario` para ver o mapa dos
objetos. `--proxy` escreve a versão de caixas. Sem opções, o programa
reconstrói a cena completa e atualiza os dados do JS. Requer g++ com C++17,
NumPy, SciPy, OpenCV, Pillow, scikit-image, fast-simplification e mapbox-earcut.
Execute `python3 build.py` antes das capturas no navegador.
