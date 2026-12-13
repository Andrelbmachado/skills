---
name: "recriar-cena-por-item"
description: "Use ao recriar em código (UltraWeb/Ultra Blender) uma cena de referência do Blender item por item, com meta de IoU por objeto; trata a cena como dado antes de modelar."
---

# Recriar cena por item (lição do A/B Opus × Codex, 12/12/2026)

Erro que custou 8 itens e 70% do tempo: modelar "no olho" e ajustar por tentativa (54 varreduras de parâmetro) sem antes fechar posição/pose de cada objeto. Quem venceu leu o dump primeiro e copiou pose/bbox.

## Ordem obrigatória
1. **Mapear tudo antes de editar.** Leia `ref/<id>/scene.json` (p, q, s, bbox, modificadores, materiais) e `ids.json`/`ids_meta.json`. Monte uma tabela item → bbox mundo (Y-up: (x,y,z)→(x,z,-y)), rotação, coleção, área na tela (do idpass). Nenhuma edição antes de ter a tabela de todos os itens-alvo.
2. **Proxies exatos primeiro (largura antes de profundidade).** Cada item vira uma forma simples com a bbox e a pose do dump e `{item:'<nome Blender>'}`. Meça: o IoU já deve passar de ~0,7 em quase todos. Se não passar, o erro é de pose/posição/câmera — corrija aí, não na forma.
3. **Forma por item, do maior para o menor em área.** Use os modificadores do dump (Array, Mirror, Bevel, Solidify…) como receita e o dossier (vistas ortográficas) para o perfil. Máx. 10 min seguidos por item: se não passou, anote o motivo e siga.
4. **Medir pouco e bem.** Build + ID pass + item_score a cada lote de itens, não a cada parâmetro. Varredura de parâmetros só depois que todos os itens estão no lugar, e só no item que falta.
5. **Diagnóstico de item que não passa:** razão de área web/ref ~1 = pose/posição errada; <0,8 ou >1,2 = escala/forma. Use máscara XOR ref×web para ver onde.
6. **Imagem por último:** luz, world, exposição (compositor) e materiais copiados do scene.json, depois o SSIM — sem derrubar item nenhum.

## Lições de Lone Monk, rodada 2

- `ctx.mesh` usa o nome da malha como chave. Repetir o nome em perfis diferentes fazia o último degrau ou frontão substituir os anteriores. Dê um nome por geometria única e reutilize a referência só nas cópias idênticas. O campo `item` continua sendo o nome do Blender.
- Ao comparar as máscaras, conte quais IDs ocupam os pixels perdidos. A abertura lateral do parapeito recuperou a estante e a profundidade do passeio recuperou a laje do poço. Consulte a convenção de profundidade e a escala de cada vista no `item.json` do dossiê.
- Confira o plano de corte inicial da câmera e os objetos que ficam atrás dele. Uma parede invisível para a câmera pode bloquear o sol. Em Lone Monk a falta dessa parede iluminava os livros dentro da galeria.
- No caso de uma película sobre uma superfície, inspecione a captura em busca de linhas interrompidas. A poça a 0,06 mm da pedra ficou quase invisível por conflito de profundidade no Chromium de software. Uma folga de 1 mm resolveu o problema nesta escala. Confira as duas máscaras no mesmo passe.
- Registre quais valores do mundo, compositor e texturas estão ausentes. Para calibrar os restantes, meça transições de sombra e medianas de cor por material na referência. Compare a foto estabilizada e repita o ID pass na mesma revisão.

## Lição da rodada 3 (monstro, Astra 24/24)

- Confira os detalhes visíveis no render e registre a revisão em `shots/<id>/detalhes.md`. O gate pode ficar falso mesmo com todos os itens aprovados se a lista estiver ausente ou incompleta. Se a meta exigir IoU estrito, calcule também interseção dividida pela união das máscaras sem dilatação. Para peças finas, `item_score.py` grava no campo `iou` o F-score com tolerância de 2 px, que pode esconder um deslocamento.

## Entrega
`results/<id>_items.json` com gate, minutos, tokens e, para cada item que falta, o motivo em uma frase.