---
name: gelo-em-nevoa
description: Reconstrua sólidos de gelo com instâncias sem malha, volumes e trilhas semitransparentes que se tornam opacas no passe de IDs.
---
# Gelo e rastros sob a névoa

O passe de índices do Blender substitui os materiais de névoa, os rastros e os corpos por emissores opacos. A foto conserva as transparências. Em Blender 5.1 a trilha de `FX-mantaribs-creature_trail` ocupa 198.805 pixels do passe frontal e apenas 5.163 pixels na máscara do dossiê. O rosto do personagem só aparece por inteiro através dessa trilha.

1. Confira os dois ângulos. Faça também a contagem de pixels das máscaras do dossiê. Verifique se a malha de cada LOD tem dimensões próprias ou só o pivô da coleção. Uma vista de profundidade sem pontos deixa o volume indeterminado.
2. Monte os volumes de névoa a partir das caixas orientadas do dump. Confira quantos vértices e triângulos foram avaliados. Dezesseis vértices e 24 triângulos admitem dois bancos de névoa. Procure as interseções das arestas do segundo banco com os blocos de gelo. Na órbita, seu limite inferior atravessa a projeção do cristal 010. Uma estimativa errada do segundo banco retirou toda a metade de cima de vários cristais.
3. Use as duas vistas para fechar a seção escondida de cada cristal. Meça o perfil normal à direção entre o pivô e o observador e converta os campos de distância em metros. Para a espessura, limite a distância ao eixo do volume e arredonde a junção com o perímetro pelo menor raio indicado pelas vistas. O plano central da seção pode estar inclinado. Onde o objeto sai do campo na segunda vista, retire essa restrição.
4. Procure a causa das perdas pequenas nos elementos próximos. Na base do cristal 017 a ponta passa atrás de uma criatura. Estender o volume sob a cauda recuperou a ponta na segunda vista. Garanta que o corpo continue por trás da cauda, conferindo a profundidade e os dois passes.
5. Use a máscara do dossiê para a continuação das formas debaixo dos rastros. Dê às trilhas um raio espacial e um material translúcido. Preserve a mesma geometria ao trocar o modo de render. Para estimar cor, localize as faixas de iluminação na superfície dos objetos sólidos antes de aplicar o espalhamento da névoa. Deixe os realces e os veios dependerem da normal e da posição da peça.

Em `bd/`, execute `python3 tools/ab13_51.py --inventario` para a tabela ou `python3 tools/ab13_51.py` para regenerar os sólidos e as luzes. A opção `--proxy` exporta as caixas para diagnóstico e requer executar o gerador novamente antes da conferência final. Os placares locais de autoria são aproximações. Verifique as duas máscaras e a imagem com o runner do Chromium.

## Pinceladas em volume

As luzes suaves recuperam a cor média mas perdem os traços curvos que distinguem as faces do gelo. Na primeira imagem de Blender 5.1 as massas tinham SSIM 0,441. O pedestal, a arraia e o fundo da esquerda concentraram os erros.

1. Na autoria, calcule a iluminação ambiente no espaço da peça. Separe o que falta à luminância e meça o tensor de estrutura da região. A direção do autovetor de menor intensidade orienta a pincelada. A diferença relativa entre os dois autovalores indica o quanto alongá-la.
2. Busque cristas do resíduo em três escalas e reserve uma elipse em torno de cada traço aceito. Limite a largura mínima para impedir que o ruído das amostras do Cycles seja interpretado como traço. Converta centro e eixos em coordenadas métricas do sólido. Para cada centro, recupere a superfície do próprio material sob a névoa.
3. Defina uma mancha de pigmento por três vetores inversos, em m⁻¹. A soma dos quadrados dos produtos escalares desses vetores com o deslocamento 3D dá a distância quadrática normalizada. O peso decai exponencialmente com essa distância. Ajuste os coeficientes RGB dos traços em conjunto, por mínimos quadrados esparsos regularizados. Passe ao JS os centros, os vetores e os coeficientes. O shader usa a posição da superfície e a normal.
4. Construa uma grade por sólido e armazene em cada célula apenas os índices de pincéis que a tocam. A caixa de uma mancha inclinada ocupa muitas células vazias. Para eliminá-las, projete o centro e a meia-extensão da célula nos três eixos da mancha. Desconte a meia-extensão de cada projeção absoluta, com mínimo zero. A soma dos quadrados restantes limita inferiormente a distância em toda a célula. Descarte a mancha onde seu efeito for menor que um nível de cor.
5. Confira o tempo isolado depois da simplificação dos volumes. O custo de desenhar a névoa sobreposta cresce com a área do quadro. Para espalhamento aproximado, use um material translúcido com cor emitida em vez de recalcular a iluminação direta nas duas faces de cada banco.
