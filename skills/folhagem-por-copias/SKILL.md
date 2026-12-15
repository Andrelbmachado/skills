---
name: folhagem-por-copias
description: Use quando várias plantas compartilham um galho ou uma folha composta, o dossiê mistura as cópias e as extremidades finas se perdem nas vistas ortográficas.
---

# Recuperar uma folha composta a partir de várias cópias

Em `tree_creature_v2`, as 19 poses de `jungleTwig01_proxy.004_as.*` usam apenas duas famílias de folhas. Uma folha pequena na vista da câmera pode ter uma cópia maior, ou com o lado oposto exposto, em outra posição.

1. **Reunir amostras no espaço local.** Converta a profundidade das vistas ortográficas em pontos Y-up. Recorte cada grupo pela caixa avaliada do objeto. Inverta a posição, o quaternion e a escala daquela cópia. Verifique a sobreposição entre nuvens com uma árvore de vizinhos próximos. Nesta cena, as cópias de cada família coincidem a até 4,5 cm com as plantas de referência `.043` e `.044`. A distância deve ser compatível com a resolução do dossiê.
2. **Separar a raque dos folíolos.** Estime a linha central do talo pela mediana dos cortes transversais. Fora da faixa do talo, agrupe os pontos conexos. Confira o número de componentes e separe pares de folhas que se encostam. Nesta cena são 15 folíolos por família. Oriente o primeiro eixo principal de cada folíolo da base para a ponta.
3. **Medir o perfil de cada lâmina.** Desconte a curvatura da nervura central antes de medir a direção da largura. Em cada estação, ajuste um arco quadrático à seção transversal. Cinco cotas ao longo do arco preservam as dobras com poucos triângulos. Continue a base até a raque por um pecíolo.
4. **Verificar a origem das coleções.** Para uma cópia de coleção, aplique a transformação do grupo a cada ponto em mundo depois de subtrair a origem da coleção. Se a origem não consta do dump, estime um único deslocamento que alinhe as cópias em várias poses. Em `branch_02`, o deslocamento Y-up comum é `[-23.5575, -8.50036, -31.54648]` m, estimado nas folhas `.042` a `.044`.
5. **Restaurar bordas finas.** O alfa das vistas ortográficas pode recortar a ponta da malha. Projete cada margem do perfil em todas as cópias e nas duas câmeras. Procure a transição do ID ao longo da normal projetada. Ignore trechos sem transição e reduza o peso de resíduos grandes e de margens vistas de lado. Resolva mínimos quadrados para um deslocamento 3D comum e suavize ao longo da nervura. Limite as mudanças à vizinhança da medição original.
6. **Conferir as sobreposições.** Reprojete as duas famílias juntas, com teste de profundidade. Refine a largura dos perfis em passos pequenos, preservando a continuidade. Construa cada modelo uma vez, aplique as poses do dump e passe o nome original em `item`. Meça a oclusão de cada cópia com o restante da cena nas duas vistas. Examine também a IoU sem tolerância, já que dois pixels podem representar quase toda a largura de um folíolo.

## Exemplo reproduzível

Em `bd/`, execute `OPENBLAS_NUM_THREADS=1 python3 tools/ab12_tree.py`. O gerador lê `ref/tree_creature_v2/`, usa `tools/ab11_wasp.py` para os sólidos e compila `tools/ab12_tree.cpp` em diretório temporário para o ajuste local. As funções `twig_profile`, `shell_fit` e `tune_blades` geram os perfis compartilhados. Somente os parâmetros 3D entram na cena. O navegador constrói os galhos sem acessar o dossiê.
