---
name: relevo-por-contatos
description: Reconstruir terreno com serras repetidas em escalas diferentes, pedras parcialmente enterradas e rodas apoiadas no solo, quando a planta do dossiê não resolve os contatos.
---

# Relevo pelos contatos entre objetos

Use depois de `recriar-cena-por-item`, `perfis-com-profundidade` e `segmentar-grupos-por-caixas`.
Em Wanderer, a planta de 512 px agrupa uma serra de 1,5 km com o terreno próximo. Cada amostra cobre 3,43 m. Uma roda tem cerca de 1 m de diâmetro. Compare os pixels das perdas e dos excessos por item. Quando quase todos os erros das pedras são trocas com o mesmo solo, ajuste primeiro o relevo de apoio.

## Terreno e cascalho

1. Use as coordenadas XZ dos centros de distribuição dos seixos como pontos de apoio. Interpole as cotas dos cinco vizinhos mais próximos com pesos gaussianos. Reserve um peso para a planta métrica, que cobre os vazios da distribuição. Verifique em cortes se a origem de cada objeto coincide com a superfície de apoio.
2. Para uma pedra repetida, confirme que os semi-eixos divididos pela escala e a contagem de vértices batem. Projete no referencial comum os planos tangentes às silhuetas das cópias. A metade enterrada e as extremidades ocultas por vizinhas não limitam o protótipo. Intersecte os semiespaços com o volume da caixa e feche a base. Confira o mesmo sólido em todas as poses.
3. Nas duas vistas, selecione faixas estreitas junto aos contatos das rochas, pneus e pedras com o solo. Intersecte os raios com as peças modeladas em 3D. Descarte amostras que atingem outras peças. Entre o olho e o ponto de interseção, calcule a menor folga vertical entre o raio e a superfície do terreno. Uma peça exposta exige folga positiva. Se a terra cobre a peça, a folga deve ser negativa.
4. Para cada restrição violada, distribua a correção entre as quatro amostras do relevo que cercam o mínimo, usando pesos bilineares. Acumule as contribuições de todas as vistas antes de aplicar a mudança. Suavize os pesos e os incrementos, limite o deslocamento pela incerteza da altura inicial e repita. Em Wanderer, a grade usa 0,5 m e a correção máxima é 0,21 m. A posição dos objetos e da câmera permanece a do inventário.

## Serras repetidas

Se duas serras têm a mesma topologia no inventário, teste a correlação das altitudes no espaço local pelas plantas. Em Wanderer a correlação foi 0,99996. Reúna as amostras das plantas e das isométricas após desfazer as poses de cada cópia. Elimine pontos do terreno próximo antes da fusão. Ao reaplicar as transformações, retenha o pico por célula de azimute e logaritmo da distância ao centro da cena. Triangule em XZ. Conserve a altura com precisão maior que a planta. Uma simplificação uniforme de 25 mil triângulos descartava picos pequenos e visíveis no horizonte da vista girada.

Em `bd/`, `python3 tools/ab12_wander.py` regenera as tabelas de autoria da cena. Depois do build, confira as duas vistas com `tools/shot.mjs` e `tools/item_score.py` e registre também a IoU estrita. No teste de Wanderer, a fusão das serras com a amostragem angular levou a IoU de `ground_far_GEO` de 0,720 para 0,877 na órbita.
