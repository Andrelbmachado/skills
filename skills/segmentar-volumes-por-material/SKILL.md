---
name: segmentar-volumes-por-material
description: Separar objetos encostados de um único grupo do dossiê por cor, caixa e profundidade, preservando um volume completo para cada material.
---

# Segmentação de volumes por material

Use depois de `recriar-cena-por-item` e `casco-visual-dossier` quando o dossiê tiver várias malhas na mesma máscara. Um exemplo é o grupo `Cube` da violinista de `02_elastic_deform_snake_hook`, com oito objetos. Um casco por caixa gerou um violino quase todo oculto pela caixa do arco.

1. Para cada vista ortográfica, transforme os centros dos pixels válidos em pontos mundiais usando a base e a escala de `item.json`. A coordenada ao longo de `forward_yup` é `far + (near-far)*(valor-1)/65534`. O valor zero indica ausência de amostra.
2. Na união das caixas do grupo, retire os voxels à frente da primeira superfície medida e os que caem fora da silhueta em qualquer ortográfica. Isso conserva a espessura nas reentrâncias. Confira a largura mínima que a grade pode resolver. Aqui uma célula de 11 mm preserva a mão e a manga. As crinas do arco são mais finas e exigem um perfil próprio.
3. Nos pontos medidos, classifique o material pela distância cromática e pela distância física à caixa correspondente. Normalize a cor por um canal estável, por exemplo G/R e B/R para tons quentes. Nas regiões de contato, use como desempate a identidade observada no par de ID passes. Teste se o ponto está na camada visível antes de atribuir o voto. Uma etiqueta não deve apagar ou acrescentar matéria ao volume.
4. Propague o rótulo da amostra de superfície mais próxima até o interior do sólido. Remova pequenas ilhas desconectadas e suavize a ocupação antes de gerar um campo por item. No JS, interpole as densidades em três dimensões e extraia a isossuperfície por `ctx.org.sdf`. Confira o espaço local e o fator de escala.
5. Para hastes finas de seção conhecida, resolva a posição no referencial do objeto. No arco da violinista o eixo X acompanha a vara curva e as crinas são retas. Verifique a oclusão das mãos nas duas vistas. Compare também a IoU estrita, pois peças estreitas usam tolerância de 2 px no placar padrão.

Em `bd/`, execute `python3 tools/ab10_sculpt.py` e `python3 build.py`. A autoria usa NumPy, SciPy, Pillow e scikit-image. As cenas constroem os volumes localmente sem consultar as referências no navegador.

## Relevo com muitas peças do mesmo material

Na aula de multirresolução, a cor do chocolate da fatia não separa os confeitos
da calda. Aplique uma abertura morfológica ao **campo de alturas**, com
elemento ligeiramente maior que a largura da peça. A diferença para o campo
original retém os ressaltos. Teste uma cápsula nas orientações da tangente,
escolha a maior cobertura e retire a região ocupada antes da próxima peça.
Use a contagem de instâncias do grupo como limite. Se outra malha reutiliza
o mesmo emissor com a mesma semente, recalcule a altura de apoio sobre ela.
Em `decorations` o segundo dossiê fornece as posições de 105 confeitos e o
primeiro fornece a superfície lisa em que suas cópias se apoiam.

## Legendas misturadas aos volumes

Recorte cada objeto FONT pelo plano métrico da sua caixa. Recupere o contorno
subpixel na ortográfica de frente usando o nível cuja área se aproxima da
cobertura de profundidade. Para compor uma palavra conhecida que não tem
ortográfica própria, reutilize os mesmos glifos em tamanho reduzido. A função
`typeset` escolhe os espaçamentos por programação dinâmica, penalizando a
sobreposição entre letras vizinhas e verificando amostras das duas vistas no
plano XY. A triangulação por faixas com paridade mantém os vazados. Confira
também os rótulos abaixo do limiar de área, onde o traçado pode ficar incompleto.
