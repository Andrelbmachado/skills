---
name: instancias-por-normais
description: Reconstruir sólidos repetidos de Geometry Nodes sem matrizes de instância no dump, usando os mapas ortográficos de profundidade, normal e cor do dossiê.
---

# Instâncias por normais

Use depois do inventário de `recriar-cena-por-item` e da análise dos nós em `nos-procedurais`. Em `abstract_monkey_geometry-nodes_demo`, a caixa de `scene.json` é nula e o dossiê contém as vistas do conjunto. A cor de estúdio permite distinguir esferas laranja, cubos azuis e cubos de metal.

1. Para cada vista, forme a base com as linhas `right_yup`, `up_yup`, `-forward_yup`. Inverta a codificação da profundidade de 16 bits entre os planos do dossiê. Descarte zero. Multiplique pela base o vetor linha com as duas coordenadas no centro do pixel em metros e o negativo da profundidade. Some `center_yup`. Multiplique a normal `RGB/127.5 - 1` pela mesma base, sem a translação.
2. Separe famílias por material e forma. Em pontos próximos de uma esfera, a variação de posição dividida pela variação de normal estima o raio. Para a primeira aproximação use uma moda dessa razão. Um ponto `p` com normal `n` vota no centro `p - r*n`. Agrupe esses votos de todas as vistas numa árvore k-d.
3. Reajuste esfera por esfera. Minimize a soma dos quadrados de `p - centro - r*n`. O raio é a soma de produtos escalares de posições e normais centradas, dividida pela soma das normas ao quadrado das normais centradas. A média de `p - r*n` dá o centro. Reduza gradualmente a tolerância para excluir pontos de outras instâncias e das bordas.
4. Em um cubo, os votos estão espalhados sobre a face. Confira se uma aresta costuma ser horizontal. Nesse caso, azimute e elevação da normal propõem uma base orientada. Teste a distância da vizinhança às faces no referencial do cubo, onde a distância assinada na norma do máximo é `max(abs(p - centro)) - semi_aresta`. Penalize normais incoerentes. Dê preferência às poses com mais apoio e descarte centros redundantes.
5. Construa sólidos completos na cena. Para um mundo iluminado pelo céu, amostre direções ao redor de cada centro e use o volume ocupado pelas outras instâncias para estimar a abertura e a direção da luz. Armazene somente parâmetros de pose, dimensão e luz. Agrupe as primitivas por material e mantenha o mesmo `item` do objeto gerador.
6. Confira os dois passes oficiais antes de interpretar o placar. Se uma máscara oficial for vazia, `item_score.py` pode imprimir média 1,000 com 0/0 itens. Registre a ausência de medição nessa vista. Uma máscara do dossiê serve apenas para diagnóstico, sem substituir o critério de aprovação.

## Reproduzir o ajuste no quadro 120

Em `bd/`, com NumPy, SciPy e Pillow, o primeiro comando regenera os parâmetros em `scenes/`. O último mede a silhueta frontal auxiliar e preserva os relatórios oficiais.

```bash
python3 tools/ab6_monkey.py
python3 build.py
export BD_SWIFTSHADER=1
id=abstract_monkey_geometry-nodes_demo
node tools/shot.mjs "$id" 5 --idpass 1
python3 tools/item_score.py --id "$id" --ref "ref/$id/idpass_f120.png" --web "shots/$id/id_t5.png"
node tools/shot.mjs "$id" 5 --idpass 1 --orbit 20 --odist 12.4995
python3 tools/item_score.py --id "$id" --ref "ref/$id/idpass_o20_f120.png" --web "shots/$id/o20_id_t5.png" --web-ids "shots/$id/o20_ids_web.json" --tag o20
python3 tools/ab6_monkey.py --check
```
