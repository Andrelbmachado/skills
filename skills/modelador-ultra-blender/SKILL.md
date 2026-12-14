---
name: "modelador-ultra-blender"
description: "Use ao gerar ou otimizar cenas, cabelo, vegetação e modelos por script no Blender 5.3 para o Ultra Blender: receitas testadas de bpy/geometry nodes e as técnicas de estúdio de jogo (corte por câmera, LOD, impostores)."
---

# Modelador do Ultra Blender

Receitas testadas no Blender 5.3.1 (dez/2026). Todo script roda sem tela: `blender -b --factory-startup --python script.py -- <args>`. Python só para bpy; o pesado vai para Rust (`ub`).

## Princípio: o que não é visto não é calculado

Técnicas de estúdio de jogo, padrão em toda cena do Ultra Blender:

1. **Corte por câmera**: apagar pontos de espalhamento fora do cone da câmera ANTES de instanciar (nós: Position - câmera, Normalize, Dot com a frente, Compare < cos(meio ângulo + margem), Delete Geometry no domínio Point). Medido: -36% instâncias, render -20%, RAM -18%.
2. **Volume de sombra**: manter quem faz sombra dentro da tela (estender o corte na direção do sol). Sem isso somem sombras (PSNR 32 dB).
3. **LOD por distância**: perto = malha, médio = malha leve, longe = impostor octaédrico (ver memória impostores). Classificação em Rust: 10 milhões de pontos em 0,044 s.
4. **Instanciar sempre** (Instance on Points); nunca realizar instâncias em massa.

## Nós de geometria (API do 5.3)

- Entradas do modificador: `ids = {i.name: i.identifier for i in ng.interface.items_tree if getattr(i,'in_out','')=='INPUT'}` e `getattr(mod.properties.inputs, ids[nome]).value = v`.
- Soquetes de nó que somem conforme o modo: setar por `identifier` (ex.: Distribute Points on Faces: 'Distance Min', 'Density Max', 'Density', 'Seed').
- Random Value FLOAT: pegar soquetes pelo tipo (`x.type == 'VALUE'`), não por índice.
- Ordem das camadas de espalhamento: o Distribute também espalha dentro de instâncias anteriores. Capim antes das árvores.

## Cabelo

- Camadas: guias penteadas (gravidade, colisão, risca) > filhos (Interpolate, Clump, Curl, Frizz dos 32 nós nativos em `datafiles/assets/nodes/procedural_hair_node_assets.blend`) > Principled Hair BSDF por melanina.
- Couro cabeludo = malha separada (cópia da cabeça só com a área do cabelo, oculta no render); `curves.data.surface = couro`, `surface_uv_map = 'UVMap'`.
- Gerar guias com Generate Hair Curves, aplicar o modificador e pentear: para cada fio, direção += (0,0,-0,35), normalizar, avançar um segmento, empurrar para fora da esfera da cabeça. Em Rust: 100 mil fios x 32 pontos em 0,014 s (ao vivo).
- Malha de cabelo pronta (IA, ZBrush) vira fios com o núcleo do AnyHair (Apache-2.0): 47 mil triângulos -> 64 mil fios em 53 s.

## Vegetação

- Árvore rápida: Sapling (`curve.tree_add(do_update=True, showLeaves=True, bevel=True)`), converter tronco em malha e juntar com as folhas: 0,15 s, ~28 mil triângulos.
- Espalhamento nativo empata com o OpenScatter (~622 mil instâncias em 1,3 s); máscaras de inclinação/altura/curva e camadas que se repelem são as ideias a copiar.

## Comandos ub prontos (Rust, PR 11 do Ultra-Blender)
Prefira estes ao operador equivalente do Blender. Cada um tem uma ponte em `tools/`, e as malhas vão em .ubm binário.
- `ub pesos` (`tools/ub_pesos.py`): pesos de pele. Funciona onde o Bone Heat deixa 100% sem peso.
- `ub retopo`: Instant Meshes (`--faces` = contagem final) + UV em Rust (uvunwrap), 27x mais rápido que o xatlas.
- `ub espalhar` (`tools/ub_espalhar.py`): corte por câmera, "só sombra" (árvore fora do quadro cuja sombra entra), LOD acima de 40 m e capim afinado (`--afinar`), nunca cortado. Não use Decimate em galho fino: ele encolhe a árvore.
- `ub esculpir` (`tools/ub_esculpir.py`): pincéis por script que viram Shape Key, já que `sculpt.brush_stroke` não roda headless.
- `ub ifc`: inventário de IFC antes de importar, 10x mais rápido que o IfcOpenShell.

## Medir sempre

Tempo de avaliação (`evaluated_depsgraph_get().update()`), contagem por `dg.object_instances`, RAM pico (`resource.getrusage(...).ru_maxrss`), render Cycles CPU fixo para comparar. Guardar JSON + PNG lado a lado.