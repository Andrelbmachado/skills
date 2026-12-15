---
name: encaixes-de-estofados
description: Separar a almofada removível do sofá e o berço de aço do assento quando a profundidade do dossiê agrega peças em contato.
---

# Encaixes de estofados

Use depois de `casco-por-oclusao` e `marcenaria-por-secoes`. Em `blender-4.1-splash` a mesma vista lateral contém o assento, a almofada e o encosto. O primeiro sólido extraído de cada caixa pode incluir pedaços dos outros dois.

1. Calcule, para cada par de IDs, a área que o primeiro ganhou do segundo. Repita na órbita. Por exemplo, o módulo traseiro direito ocupou 1.075 pixels de `Cushion Back.002` e deixou a IoU do encosto em 0,191.
2. Confira as seções de altura nos mapas de profundidade. No módulo direito, a base vai até cerca de 1,10 m, o braço até 1,20 m e a almofada solta chega a 1,48 m. Identifique onde as duas peças realmente se tocam.
3. Para cada almofada, limite a correção ao interior da caixa métrica que a contém, com folga para a amostragem. No sofá usamos 2 cm. Dentro da caixa, combine o campo 3D do módulo com as distâncias às bordas da almofada nas vistas conhecidas, convertidas de pixels para metros. Fora dela, preserve o volume recuperado das ortográficas. Assim uma almofada da frente deixa intacto o encosto de outro módulo situado atrás. Recortar toda a profundidade transferiu por engano 641 pixels entre os módulos.
4. Para um berço tubular, encontre o eixo pela correspondência de cotas entre elevação e perfil. Na cadeira Bombom, o arco traseiro é praticamente horizontal a 0,922 m. Use o ponto de menor profundidade de cada seção da barra e recue um raio na direção de leitura para estimar o centro. Quando o eixo dobra, combine a segunda vista com a primeira. Varra um tubo circular pelos centros.
5. A superfície ortográfica do tecido também contém a barra. Amostre o eixo em intervalos de até um voxel e use uma árvore de vizinhos para calcular a distância ao aço. Subtraia da espuma o raio medido mais a folga da grade antes de suavizar e extrair a superfície. No exemplo, a barra de 12 mm de raio recebeu uma folga de 7 mm na grade de 4,5 mm. Reutilize o mesmo assento, apoio e almofada em todas as instâncias, com o mesmo pivô local. A IoU do berço na câmera subiu de 0,511 para mais de 0,85.
6. Compare ambas as vistas depois da simplificação. Nas salas, recorte os triângulos de diagnóstico no plano próximo da câmera. Descartar o triângulo inteiro quando só uma quina está atrás da câmera pode apagar grande parte do piso ou da parede.

Para repetir em `bd/`, rode `python3 tools/ab14_41.py --inventario` e depois `python3 tools/ab14_41.py`. O segundo comando atualiza os parâmetros da cena. Compile com `python3 build.py` e use `tools/shot.mjs`, `tools/item_score.py` e `tools/score.py`. A medição no navegador inclui o arredondamento dos dados de geometria e o rasterizador real.
