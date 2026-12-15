---
name: penteados-por-secoes
description: Separar bustos instanciados, cabelos e letras no plano quando a profundidade do dossiê só descreve o suporte e o ID reúne peças de coleções diferentes.
---

# Penteados por seções

Use depois de `recriar-cena-por-item`, `nos-procedurais` e `perfis-com-profundidade`.

## Conferir a propriedade do índice

Em `hair_nodes-female_hair_styles`, os quatro EMPTY instanciam a coleção
`head`. Os quatro têm área zero nos passes de índices. Atribuir o ID de cada
EMPTY ao seu busto faria faltar a maior parte da área do primeiro cabelo.

1. Examine em `tools/idpass_ref.py` a atribuição do índice às fontes escondidas.
   Para estas cabeças vale o objeto `_gn[0]`, que aqui é `cyberpunk hair`.
   Confira a hipótese projetando as superfícies das instâncias nas duas poses.
2. Preserve os controladores com `ctx.world.create`, o nome, o campo `bdItem` e
   a posição do dump. Instancie a malha do busto como filha de cada EMPTY.
   Use na malha o índice observado para a fonte. Confira separadamente cílios
   e letreiros. A herança não se aplica automaticamente a todos os objetos.

## Reconstruir cabelos sem as guias

1. Em `item.json`, separe os componentes que renderizam profundidade
   dos que estão em `unmeshable_units`. Recupere a pele por anéis horizontais
   e planos tangentes das vistas métricas. Use uma altura inicial por azimute
   na abertura inclinada junto ao peito.
2. Delimite cada massa de cabelo por uma envoltória em torno do crânio.
   Defina a linha da testa, abertura para o rosto e a queda até a nuca.
   A caixa do grupo pode conter letras abaixo do busto. Exclua essa faixa.
3. Para impor os contornos nas duas vistas, estime a ocupação suavizada
   de cada objeto. Em cada amostra de volume, verifique primeiro se o segmento
   até o olho cruza o interior do crânio. Nesse caso o contorno daquela vista
   não informa a forma da mecha. Mantenha o limite da envoltória.
   O elipsoide de oclusão precisa caber **dentro** da cabeça. Um elipsoide
   que sai pela órbita do olho cria tufos sobre a pálpebra.
4. Elimine componentes isolados e reduza os contornos de cada seção XZ por
   Douglas-Peucker. Respeite os furos. Na cena, reconstrua o campo 3D pela
   interpolação das distâncias assinadas entre seções adjacentes. Use
   `ctx.org.sdf` e reserve mais resolução para vãos estreitos entre tranças.
5. Apoie as raízes de fios secundários na massa já modelada. No plano tangente
   de cada raiz, projete a direção de penteado. Varie fase, largura, curvatura
   e queda ao longo da guia. Confira ambas as máscaras depois de adicionar
   pontas. Um conjunto denso de fibras fora do corpo pode reduzir a IoU.

## Letreiros menores que um pixel de traço

Se o dossiê inclui a tinta original em elevação, ajuste o contorno no plano
da fonte. Combine observações de tinta e vazio nas vistas frontal e isométrica
do dossiê e nas duas projeções da cena. Reprojete cada observação pela
interseção do raio com o plano conhecido. Ajuste um campo escalar suave por
interpolação bilinear e correção iterativa das amostras cujo sinal diverge.
Extraia o nível zero, simplifique e preencha por paridade. Preserve a pose
do plano e confira a IoU estrita além da pontuação tolerante.

Em `bd/`, rode `python3 tools/ab11_styles.py` e `python3 build.py`.
O primeiro comando recalcula os perfis em JavaScript usando NumPy, SciPy,
OpenCV, Pillow e scikit-image. Faça os dois passes com o mesmo código,
quadro 2, t = 0,0417 e distância orbital 29,9562.
