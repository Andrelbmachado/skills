---
name: lona-por-quatro-bordas
description: Recuperar as quatro bordas e o relevo de tecido fino a partir de uma planta esparsa, incluindo o verso e as sombras rasantes.
---

# Lona por quatro bordas

Use depois de `recriar-cena-por-item` e `perfis-com-profundidade` em panos aproximadamente horizontais. Confirme nas elevações que há uma única camada em quase todos os pontos. Sobreposições e mangas exigem outro método, como `tecidos-e-letreiros`.

## Separar subamostragem de furos

Em `color_attribute_painting`, a planta registra profundidade em 39.084 células de aproximadamente 150 mil no interior da peça. A máscara de referência do dossiê cobre só 50.408 dos 100.232 pixels que o ID pass atribui a Cloth. Observe também o objeto embaixo. A máscara auxiliar de Mesh ganha quase toda a diferença. As elevações indicam um tecido contínuo com Solidify de 10 mm.

1. Faça um fechamento morfológico com disco maior que a distância entre amostras e menor que a escala de uma dobra significativa. Confirme a estabilidade da área e dos cantos ao variar o raio. Se as duas vistas mostrarem um rasgo, mantenha o contorno interno.
2. Localize os extremos nas direções diagonais da peça. Suavize o contorno entre cada par, fixe as pontas e reamostre por comprimento de arco. Oriente lados opostos no mesmo sentido. Meça o erro por lado, inclusive no item que aparece sob o pano.
3. No plano da peça, use uma superfície de Coons. Some as interpolações lineares dos dois pares de lados, uma em cada eixo paramétrico. Subtraia a interpolação bilinear dos quatro cantos, contada duas vezes. Confira a orientação dos triângulos, sobretudo perto dos cantos.

## Relevo e espessura

1. Converta a profundidade de 16 bits em metros com os limites de cada vista. Aplique o mesmo filtro gaussiano a altura × máscara e à máscara. Divida os resultados onde houver apoio suficiente. Prolongue por vizinho válido até a margem de um quadrado ao redor da lona.
2. Use uma transformada discreta de cossenos ortonormal para compactar esse campo métrico. No eixo de comprimento L com N modos, a menor onda representada mede cerca de 2L/N. Em uma planta de 5,93 m e 80 modos, preservam-se ondulações de aproximadamente 15 cm. No navegador recalcule as alturas em duas somas separáveis. Interpole no plano físico, o que mantém as dobras alinhadas com a cena ao mudar a amostragem paramétrica.
3. Verifique cotas do verso, espessura do modificador e folga em relação ao suporte. Inverta as faces do verso e una as duas bordas. No sólido final cada aresta deve ocorrer duas vezes em sentidos opostos.
4. Para luz quase horizontal, compare a altura reconstruída com um raio que parte de cada vértice em direção ao sol. Use a folga angular mínima para estimar a penumbra. Um simples produto entre normal e direção da luz perde as sombras lançadas de uma dobra sobre a outra.

## Validação

Em `bd/`, execute `python3 tools/ab11_paint.py` com NumPy, SciPy e OpenCV. O gerador lê apenas a planta do dossiê e atualiza bordas e coeficientes no JavaScript. Rode `python3 build.py` e os três passes do lote. Na primeira medição, a lona retangular escondia 14.588 pixels das tábuas na câmera. Verifique o ID do piso mesmo quando a lona já superar 0,85 nas duas vistas.
