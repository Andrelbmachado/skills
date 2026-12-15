---
name: chapas-por-secao-e-visibilidade
description: Separar peças finas de uma mesma carcaça quando o dossiê fornece profundidades do grupo e as câmeras mostram somente partes de cada peça.
---

# Chapas por seção e visibilidade

Aplique depois de `recriar-cena-por-item`, `casco-visual-dossier` e `perfis-com-profundidade`. Em Wasp Bot, o dossiê junta dezoito peças do capacete numa superfície. Ocluir as placas pela caixa de cada uma encobriu quase todos os parafusos e recortes. Outra ambiguidade ocorre no grupo Head, que inclui parte das ombreiras.

## Do volume ao encaixe

1. Construa o casco do grupo com as seis profundidades e silhuetas ortográficas. Para combinar incidências diferentes, multiplique o erro de profundidade pelo cosseno da normal com a direção de observação. Na tangência, dê preferência à distância lateral ao contorno. Limite o custo descartando primeiro blocos fora do casco em uma grade com passo quádruplo.
2. Calcule o primeiro encontro dos raios das duas câmeras com cada casco provisório. Use os IDs apenas para determinar qual grupo aparece no raio. Quando esse grupo não intercepta o raio por uma pequena falha do casco, estime sua profundidade pelo vizinho válido mais próximo.
3. Faça os recortes de silhueta numa faixa estreita da superfície. Preserve o volume que fica atrás de outra peça. Para um capacete, reserve também a cavidade da cabeça. Em Wasp Bot, deixar uma folga interna de 21 mm no recorte da testa conservou a armação e reduziu o número de pontos de controle.
4. Corte o volume horizontalmente e aproxime cada contorno por segmentos. Para descobrir as emendas ao longo dos segmentos, amostre-os em intervalos menores que o passo. Para cada peça candidata, penalize pontos fora da sua caixa. Some a distância assinada ao contorno da peça nas duas vistas, limitando o valor por vista e reduzindo o seu peso com a distância atrás de um oclusor. O ID vencedor permanece até a próxima mudança. A região invisível nas duas vistas tem atribuição apenas aproximada.
5. No motor, reconstrua as seções por paridade, preservando ilhas e furos. Gere o sólido com Surface Nets entre cada par de seções consecutivas. A aresta cruzada indica a etiqueta da face. Use o mesmo vértice de célula nas faces vizinhas até separá-las por objeto. `MeshoptSimplifier` com `LockBorder` evita abrir frestas nas emendas. Use `ErrorAbsolute` com erro menor que a dimensão de um pixel nas peças pequenas.
6. Meça as duas vistas. A aleta Body_armour_14 aparece em apenas 268 pixels e encosta no tecido Body_armour_02. Reduzir o erro geométrico de 5 para 1,5 mm nas duas peças manteve a IoU estrita da aleta acima de 0,88. Atribuir toda a margem ao contorno da aleta deixaria o recorte dependente do erro na gola.

## Conferência e limites

Em `bd/`, execute `python3 tools/ab11_wasp.py`, depois `python3 build.py` e os três passes do lote. O gerador usa NumPy, SciPy, scikit-image, Pillow, OpenCV e g++ em Linux. As faces temporárias da rasterização ficam na etapa de autoria. O JavaScript guarda os anéis em oitavos de passo e as mudanças de etiqueta. O enquadramento, a resolução e a iluminação podem variar sem refazer os anéis.

Na órbita de Wasp Bot, os encaixes de Helmet_07 e as pequenas aberturas de Helmet_10 continuaram abaixo de 0,85. Quando a superfície do grupo não revela o contorno interior de uma chapa, uma medição independente da espessura ou uma vista de perfil da peça isolada pode resolver o encaixe. Para animar uma placa separadamente, complete também suas interfaces internas com as peças adjacentes.
