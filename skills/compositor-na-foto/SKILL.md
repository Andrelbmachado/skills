---
name: compositor-na-foto
description: Use quando o SSIM fica preso mesmo com os IDs certos nas duas vistas. A foto de referência pode ter o compositor do .blend (ampliação, lente), que o passe de IDs desliga. Mede a ampliação por SSIM e a aplica só na composição de cor.
---
# Compositor na foto (rodada 15: bike 0,606 → 0,747; Blender-282 0,552 → 0,814)

`tools/ref_render.py` mantém o compositor do .blend; `tools/idpass_ref.py` desliga
(`use_compositing = False`). O dump (`scene.json`) não descreve o compositor. Se a câmera e os IDs
batem e a foto não, meça antes de mexer em luz, material ou desfoque.

## Medir
1. Reamostre a foto web com ampliação uniforme `z` em torno do centro (fora do motor) e calcule o SSIM
   contra a referência para z em 0,99…1,08. Um pico estreito (282: 1,0144; bike: 1,051) é o compositor.
   Teste também `z·(1 + k·r²)`: nas duas cenas o melhor foi k = 0 (ampliação pura).
2. Confirme por correlação de fase em blocos: deslocamento proporcional ao raio, 6–7 px nas bordas
   para 1,44%. O splash 4.3 não tem o efeito (pico em z = 1).

## Aplicar
- `ctx.look({post: {zoom: z}})` (ou `ctx.ED.postSettings().zoom`). O motor amplia só na composição de
  cor (`src/post.js`, `P.m2.y`); o ID pass não passa por ali, como no Blender. Padrão 1 (caminho exato).
- A câmera continua a do dump. Não use câmera recuada nem FOV diferente.
- Retire compensações antigas: no 282 o desfoque falso (f/0,4) piorava depois do zoom (0,804 → 0,814
  sem ele, com DOF desligado como no .blend).

## Conferir
`tests/m4_post.test.mjs`, `tests/mr_post.test.mjs` e `tests/bd_harness.test.mjs` continuam passando;
meça a foto no Chromium por software (`BD_SWIFTSHADER=1`).
