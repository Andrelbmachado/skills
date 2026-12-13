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

## Entrega
`results/<id>_items.json` com gate, minutos, tokens e, para cada item que falta, o motivo em uma frase.