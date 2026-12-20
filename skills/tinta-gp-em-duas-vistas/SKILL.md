---
name: tinta-gp-em-duas-vistas
description: Use quando o passe de IDs da referência traz traços Grease Pencil (tinta) por cima das peças e a vista orbital reprova itens por tinta deslocada. Reconstrói a tinta por pixel na câmera e acha a profundidade de cada traço pela segunda vista, sem mudar a câmera.
---
# Tinta GP em duas vistas (rodada 15, splash 4.3: câmera 52 → 54/77, órbita 35 → 44/70)

No passe de IDs do Blender os objetos GP não recebem cor de ID: a tinta sai com a própria cor e a
mistura com o papel cai na tolerância de outras cores da paleta. Na web, cada traço é uma malha com
rótulo fora do inventário. Um traço no lugar errado custa duas vezes: tira pixels do item onde cai e
deixa o item "sobrar" onde a tinta da referência ficou descoberta.

## Medir antes
1. **Teto por item.** Para cada item reprovado, conte os pixels da máscara da referência fora da caixa
   projetada do objeto (2 px de margem nos finos; ver `tools/ab10_bike_ids.py`, `tools/ab15_measure.py`).
   Teto < 0,85 = artefato da tinta (controles sem malha, cores escuras da paleta). Não persiga.
2. **Tinta limpa** = pixel sem ID **ou** com cor de um ID cuja caixa projetada não o contém.
3. **Confusão de tinta** nas duas vistas (tinta ref × tinta web) e simulação com a tinta perfeita: diz
   quantos itens a tinta pode render antes de mexer em forma.
4. **Rasterizador local** (`tools/ab15_raster.cpp` + `tools/ab15_43.py`): mesmo z-buffer e convenção de
   pixel do ID pass web (concordância > 99,8%). Avaliação das duas vistas em ~2 s em vez do navegador.

## Construir
1. **Câmera exata:** troque as malhas GP por quadriláteros por pixel sobre a tinta limpa da câmera
   (corridas horizontais de mesma profundidade viram um quad), cor da foto no mesmo pixel. Dois itens
   passaram na câmera. Depois de escolher as profundidades, subdivida cada corrida em um quad por pixel
   sobre a mesma superfície (os IDs não mudam): só assim a cor da foto entra pixel a pixel e as pás do
   moinho deixam de virar faixas borradas (SSIM 0,709 → 0,758 no fim).
2. **Profundidade pelos raios da câmera:** cada componente desliza em `eye + (p - eye) * s`. A câmera
   vê o mesmo. Escolha `s` pela órbita: acertos na tinta (dilatada 1 px) − erros sobre papel, pontos
   ocultos por superfícies opacas não contam, sem atravessar o suporte da câmera, prior |ln s|.
3. **Escolha por região de suporte:** para cada item que sustenta traços na câmera, teste "traços antigos",
   "quads com profundidade herdada" e "quads no suporte"; o juiz local das duas vistas decide (guloso).
4. **Traços que só a órbita vê:** tinta limpa da órbita sem traço web vira quad de pixel assentado na
   superfície visível a 20° (profundidade mínima dos 4 vizinhos por canto), encolhido a 60%. Entra se,
   na câmera, ficar atrás de superfície opaca ou cair sobre tinta; senão avance no raio da órbita em
   passos de 0,4% até satisfazer. Compare a oclusão só com itens opacos, nunca com outros traços.

## Não funcionou
- Assentar todos os traços no suporte da câmera (33/70): muitos flutuam (atrás da névoa, no céu).
- Escalar itens inteiros ao longo dos raios: nenhum ganho; os itens já estavam na melhor profundidade.
- Esticar a malha até a caixa do dump: ganho < 0,02.

## Conferir
Cada passo grava a cena e mede no navegador (câmera, órbita, foto). Rode `tests/ab14_pose.mjs`.
Registre no relatório os itens com teto < 0,85 separados das falhas corrigíveis.
