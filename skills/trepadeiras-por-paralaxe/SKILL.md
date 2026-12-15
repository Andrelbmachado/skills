---
name: trepadeiras-por-paralaxe
description: Estimar folhas e pétalas instanciadas a partir de duas perspectivas, das profundidades ortográficas de trepadeiras e das poses de emissores elipsoidais.
---

# Trepadeiras por paralaxe

Em `blender-4.0-splash`, quatro objetos fornecem a geometria para muitas cópias. O passe de IDs as reúne sob `flowerA`, `leafB`, `leafA` e `flowerA.001`. A caixa de um desses quatro objetos descreve apenas o protótipo. As caixas das curvas, suas poses e a localização dos emissores ajudam a limitar as posições possíveis das cópias.

1. Siga a saída do grupo até Instance on Points. Separe os emissores de DP-TreeGen e as curvas de DP-VineGen pela lista de instâncias. Localize os grupos no dossiê pelo **nome da curva**. Converta os seis mapas de profundidade em pontos no mundo Y-up.
2. Se faltar uma curva, procure outra com os mesmos modificadores, dimensões, contagem de pontos e contagem de cópias. Compare a projeção das amostras na pose de destino com as duas perspectivas. Nesta cena as guias .003 e .004 têm 181 cópias cada, mesma orientação e escala. A translação entre as origens recupera o ramo da direita.
3. Calibre as duas projeções com lente, sensor, pose, proporção da captura e distância da órbita. Em cada raio procure profundidades próximas das amostras ortográficas. Para as flores dispersas, transforme o raio para os eixos locais e a escala de cada emissor. Considere a entrada e a saída na esfera unitária. O eixo curto da escala restringe a altura das pétalas no piso.
4. Avalie cada hipótese na outra câmera. Compare a distância até a borda do mesmo ID e confira qual outro sólido poderia ocultá-la. Penalize descontinuidades de profundidade entre vizinhos pela mediana e pelo desvio absoluto mediano. Faça a busca nos dois sentidos e agrupe os resultados em 3D.
5. Combine as amostras de cada grupo em um campo de densidade com largura compatível com o erro métrico. Recorte seu volume pelas duas silhuetas. Antes do recorte, estime as profundidades dos quatro conjuntos juntos. O recorte cego abre furos nas folhas parcialmente cobertas. Em cada canto da célula, tome o maior valor entre a distância assinada ao perfil e a folga atrás do oclusor. Limite o resultado perto de zero e depois interpole os quatro valores. Interpolar as profundidades primeiro cria superfícies entre folhas e paredes distantes.
6. Feche as bordas por isosuperfície e simplifique cada conjunto separadamente. Confira a IoU estrita após a quantização e a métrica oficial para itens finos. As duas vistas restringem os mesmos volumes. A quantidade exata de cópias em contato e as folhas completamente escondidas permanecem incertas.

O gerador `tools/ab14_40_vines.py` recebe em `generate(zmap)` as duas imagens de profundidade da cena antes de incluir os quatro conjuntos. Em `bd/`, o diagnóstico `python3 tools/ab14_40_vines.py /tmp/z40.npy` aceita esse par salvo por `numpy.save` com forma (2, 540, 960) e profundidade no eixo frontal de cada câmera em metros. A medição de entrega usa o Chromium com a cena inteira.
