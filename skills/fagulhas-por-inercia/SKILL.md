---
name: fagulhas-por-inercia
description: Recriar fragmentos quentes numa simulação rompida a partir de focos de emissão e profundidade medida. Use para plasma, vidro ou tecido quando faltarem as posições das partículas.
---

# Fagulhas a partir dos momentos de inércia

Siga primeiro o inventário e os testes de caixa de `recriar-cena-por-item`. Confira se a simulação tem a mesma história na referência e nos IDs. Em `cloth_tear_space_fabric`, o fundo ocupa 253.942 pixels da máscara de dossiê do quadro 121 e nenhum no ID frontal do mesmo quadro. O ID registra um hexágono sem rasgo. Conserve uma única versão da geometria nas duas vistas e na imagem. Conte a perda de IoU nas regiões divergentes.

1. **Separe emissão de difusão.** Defina um corte que preserve apenas os núcleos quentes. Teste os canais individualmente. No plasma vermelho há muito halo saturado em R, mas só o núcleo fica acima de 145 em G. Identifique os componentes conexos em oito direções e ignore pixels isolados.
2. **Localize em metros.** Converta o dossiê em amostras XYZ com `perfis-com-profundidade`. Projete as amostras para achar as abas vizinhas de cada foco. Use a profundidade dessas abas para situar os fragmentos destacados na zona alcançada pela simulação. O comprimento focal vem do sensor na resolução final. Um sensor AUTO de cena quadrada muda de eixo quando a foto passa a 16:9.
3. **Simplifique cada ilha.** No plano local estime o centro de massa e a matriz de covariância. Os autovetores dão os eixos. Escolha a ponta pelo sinal do terceiro momento. Para um triângulo isósceles de altura h e base b, as variâncias longitudinal e transversal são h²/18 e b²/24. Reescale conjuntamente para conservar a área. Guarde posição, duas dimensões, azimute e classe térmica. Construa as arestas e o verso em 3D.
4. **Ilumine a vizinhança.** Acumule por vértice o calor das fagulhas próximas, com potência proporcional à área e queda pela distância ao quadrado. Reserve o bloom ao halo imediato e use o shader da superfície para o calor difuso e as reflexões mais largas.
5. **Teste.** Compare as extensões no mundo, os dois passes por item, o SSIM e o tempo estabilizado. Se o halo invadir as sombras, separe o canal saturado dos demais ao ajustar a emissão. A posição de focos fora das vistas de profundidade e a evolução de partículas entre quadros são estimativas.

## Ilhas que contêm mais de uma fagulha

Em um plano XY a distância axial Δz do olho e raio d com componente frontal unitária, cada pixel ocupa Δz² / (f² |d.z|³) em metros quadrados. Aplique essa área aos momentos. Se um foco grande tiver menos de 81% de seus pontos no triângulo estimado, divida a ilha na mediana do eixo longo e repita para as duas metades. Limite a três cortes em cada ramo para evitar subdivisões em excesso e reavalie o SSIM.

Em `cloth_tear_space_fabric`, uma peça por ilha resultou em grandes triângulos regulares. Separar grupos, variar as profundidades e recalibrar a emissão melhorou o SSIM de 0,756 para 0,768. As 990 fagulhas e os 17 detritos são tetraedros fechados. A nave também é um volume fechado. O tecido de espessura desprezível é uma superfície com bordas abertas nas fissuras.

Em `bd/`, `python3 tools/ab9_fabric.py` atualiza as seções do casco e o catálogo de focos de `scenes/cloth_tear_space_fabric.js`. Requer NumPy, SciPy e OpenCV na autoria.
