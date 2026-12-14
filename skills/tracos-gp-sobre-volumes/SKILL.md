---
name: tracos-gp-sobre-volumes
description: Reconstruir Grease Pencil vetorial em um cenário de sólidos com duas vistas, quando o passe de IDs do Blender ainda contém traços e preenchimentos.
---

# Traços Grease Pencil sobre volumes

Em determinadas versões do Blender, os materiais de Grease Pencil continuam visíveis no passe de IDs mesmo depois da substituição dos materiais das malhas. Verifique isso antes de usar esta técnica. Uma cor recorrente fora da paleta em regiões como cabelo, roupa e contornos pode ser a tinta original. Em `Blender-282`, a tinta de contorno tem RGB (16, 6, 24).

## Separação dos elementos

1. Faça o inventário de `scene.json`, `ids.json` e `dossier`. Registre a câmera real e a pose dos desenhos GP. Confira as caixas projetadas em ambas as vistas. Modele os sólidos por perfis, extrusões e tubos, incluindo costas e recortes. Aplique a técnica vetorial somente às áreas de desenhos GP.
2. Compare os RGB exatos de cada ID com os RGB aceitos pela tolerância do medidor. Nas bordas de uma linha, a tinta misturada à superfície vizinha pode cair por acaso dentro da tolerância de um terceiro objeto. Confira a distância até a caixa projetada. Registre as colisões e mantenha o objeto na sua posição física.
3. Separe as famílias de desenhos por continuidade, pigmento e suporte. Identifique marcas correspondentes nas duas vistas e encontre o ponto entre os raios de menor distância. Use vários pontos de um mesmo desenho para estimar a normal do plano de suporte. Para o plano vertical `x + a*z = b`, com origem do raio `O` e direção `D`, a distância paramétrica é `(b - O.x - a*O.z) / (D.x + a*D.z)`.
4. Para cada desenho, extraia os dois bordos do traço como um caminho fechado com largura variável. Use curvas de nível a meia distância entre amostras, simplifique as polilinhas e preserve os furos pela relação de inclusão entre anéis. Um contorno com vazados pode receber triangulação por Earcut. Separe preenchimentos por pigmento. Interpole a borda em relação à tinta escura nos trechos com antialiasing. Suavize apenas os preenchimentos grandes para preservar os traços finos.
5. Fixe os caminhos no espaço da cena. Em escadas, separe o perfil da lateral do espelho de cada degrau. Numa placa oblíqua, use a orientação da placa. Atrás de uma janela, coloque cada personagem em sua própria profundidade. Use a vista que revela mais do desenho para recuperar trechos encobertos e mantenha uma única versão da geometria em todas as poses.
6. Exporte posições e índices por nome do objeto e tinta. Use o nome original em `item`. Cada elemento vetorial participa do mesmo teste de profundidade que o restante. As formas permanecem no mundo durante a órbita.
7. Compare os dois passes de IDs e a imagem final. Separe a IoU estrita da pontuação de `item_score.py`, que usa F-score com tolerância para itens finos. Se a imagem de beleza e o passe de IDs divergirem no enquadramento, mantenha a pose de `scene.json` e documente o efeito observado.

## Exemplo reproduzível

Em `bd/`, rode `python3 tools/ab10_train.py` com NumPy, SciPy, Pillow, OpenCV, scikit-image e mapbox-earcut. As funções `train`, `buildings`, `platform` e `rails` constroem os volumes. A função `paper` cria os caminhos, com planos específicos para as janelas, letreiros e degraus. A cena gerada funciona sem os PNG em tempo de execução. O desenho dos pés da passageira foi obtido na vista em que as grades ocultam menos tinta. A mesma geometria participa das duas projeções.
