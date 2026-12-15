---
name: foliolos-por-esferas-mediais
description: Reconstrua mata densa, cipós e partículas quando o dossiê agrupa as folhas e o dump omite a posição de cada instância.
---

# Folíolos por esferas mediais

Em `blender-3.1-splash`, as caixas de `decombent 1` e `decombent 1 leaf` ficam a mais de dez metros da mata visível. São os modelos do emissor. As vinte cópias da coleção têm transformação identidade no dump e as folhas somam 194.936 pixels na câmera. Uma caixa na origem dos modelos perde ambas as cortinas de folhas.

## Encontrar os ramos

1. Faça o inventário das duas vistas. Calibre as matrizes e teste as caixas nas duas projeções. Quando a matriz descarta a maioria dos objetos, confira se o formato da imagem mudou desde o dump. Em 3.1, o sensor AUTO mede 36 mm de largura com lente de 31 mm. A referência em 16:9 usa uma abertura vertical maior que a do quadro original em 2:1.
2. Reconstrua primeiro os terrenos e o plano d'água com a planta de profundidade métrica. Guarde o primeiro contato em cada raio. Para cada planta com pose conhecida, interseccione o raio com a caixa e estime a distância do folíolo pelas amostras ortográficas do grupo contidas na caixa.
3. Nos emissores sem pose por instância, estime a profundidade de cada haste por paralaxe. Percorra as possíveis distâncias da haste e conte, na vizinhança projetada, as concordâncias de ID das duas famílias de folhas. Calcule as concentrações em XZ a partir dos centros obtidos para construir os talos verticais. Folhas que se cruzam podem pertencer a ramos distantes. Em 3.1 um desses cruzamentos ocultava a flor `glowing.003` na órbita.

## Preencher o volume

Percorra primeiro as regiões mais largas segundo a transformada de distância interna de cada ID. Para cada região, busque um centro 3D dentro do intervalo métrico estimado. Limite o raio da esfera pela distância aos dois contornos convertida em metros. Quando o outro ponto projetado está atrás de um vizinho, verifique a oclusão também na periferia da esfera. Dê preferência aos centros próximos da profundidade medida no dossiê.

Use a esfera para dimensionar a lâmina. Defina a inclinação em eixos do mundo e o vinco ao longo da nervura. Projete a lâmina em ambas as vistas para identificar regiões já cobertas. Desenhar uma esfera inteira por elemento excedeu o orçamento de tempo no SwiftShader. Neste lote cada folíolo pequeno pede um triângulo. Os maiores usam duas faces com uma dobra.

Construa o miolo dos maciços com a interseção das seis profundidades ortográficas e a visibilidade das peças vizinhas. Uma célula grossa pode passar à frente de várias folhas finas. Verifique a profundidade no entorno correspondente ao tamanho da célula antes de aceitar o volume. Recalcule os contatos nas duas câmeras e confira a IoU estrita inclusive nos itens finos.

## Iluminação e verificação

Estime a luz incidente para grupos de folhas no espaço 3D. Separe a luz do volume da superfície que aparece no passe de IDs. Na clareira, os filamentos dourados sob o cervo são translúcidos. O lago continua visível por trás. Integre o brilho dos segmentos em espaço de mundo no raio incidente e no refletido, com a ondulação da superfície.

Em `bd/`, rode `python3 tools/ab14_31.py --inventario` para o levantamento e `python3 tools/ab14_31.py --proxy` para testar as caixas. Sem argumentos, a ferramenta reconstrói os dados geométricos e as sondas de iluminação do JS. Use `python3 build.py` e os três passes do lote no Chromium para a medição final. O teste local é um diagnóstico.
