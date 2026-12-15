---
name: raios-cruzados-por-consenso
description: Reconstruir rodas com raios mais finos que um pixel a partir dos relevos ortográficos de várias cópias da mesma peça.
---

# Raios cruzados por consenso

Aplique depois de `recriar-cena-por-item` e `perfis-com-profundidade`. Em Blender 4.0, os raios visíveis de uma roda aparecem como traços interrompidos nos dois passes de IDs. Um casco por silhuetas perdeu a maior parte dos fios. O desenho polar do dossiê revelou dezesseis pares cruzados.

1. Identifique o centro do eixo pela pose do cubo. Use o quaternion de cada roda para transformar as amostras de profundidade das seis vistas para o mesmo espaço local. Confirme a repetição do desenho pela distribuição angular dos contatos com o aro. Se os modelos diferirem, ajuste as rodas separadamente.
2. Exclua cubo, pneu e garfo pela faixa de raios e distância ao plano do aro. Trace o ângulo contra a distância radial. Estime a periodicidade, a direção de cruzamento e as duas faixas de inclinação com os pontos perto do aro.
3. Para cada fio, escolha pares de amostras afastadas entre a parte interna e a externa. Cada par define uma reta no espaço da peça. Ajuste separadamente o deslocamento tangencial e o afastamento lateral em função da coordenada radial.
4. Divida a extensão útil em intervalos. Dê prioridade à reta com suporte em muitos intervalos, limitando o peso de cada um. Uma concentração de pontos num cruzamento pode dominar a contagem bruta. Refine as duas inclinações por mínimos quadrados com pesos menores nos pontos distantes da reta.
5. Varra uma seção circular entre o cubo e o aro, feche as extremidades e aplique a pose de cada roda. Complete as regiões sob as bolsas com seções do aro e do pneu. Confira a ordem da corrente, para-lama e garfo em ambas as vistas.
6. Meça as duas máscaras com `item_score.py` e confira também a IoU estrita. Raios subpixel podem passar pela tolerância de dois pixels e ainda ter perdas importantes na interseção pixel a pixel.

Em `tools/ab14_40_bike.py`, `refine(meshes)` ajusta as rodas e demais peças no dicionário de sólidos de `ab14_40.py`. O código de autoria usa as mesmas bibliotecas do gerador da praça e uma semente fixa para amostrar hipóteses de reta.
