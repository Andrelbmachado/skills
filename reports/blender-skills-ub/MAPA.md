# MAPA de capacidades: skills originais (arjun988/blender-skills, MIT) para o Ultra Blender

Cada linha: capacidade da skill original, comando/skill UB que cobre, lacuna (se houver).
Legenda: "ubop" = executor universal (skill ub-op, cobre 1579 de 1580 operadores contáveis, sem ferramenta própria nem prova de sintaxe dedicada). "Python" = último recurso, só com aviso ao usuário.

| Skill original | Capacidade | Comando/skill UB | Lacuna |
|---|---|---|---|
| director | Brief, orçamentos, roteamento de skills | ub-director (texto, sem comando) | nenhuma (é processo) |
| director | Inspecionar cena antes de editar | `ubm ler`, `ubr ler`, `ubu medir`, `uba_ler`, `ubf ler`, `ubn_ler` | sem relatório único (objetos + tris + materiais + seleção) |
| director | Screenshot do viewport / comparar com referência | `--previa p.png` em ubm/ubu/ubr/ubf; câmera por `camera ... alvo= lente=` | comparação automática prévia x imagem de referência (hoje é visual, feita pelo agente) |
| director | Câmera de match com referência | ubm `camera` | nenhuma |
| director | Poly Haven (HDRI/texturas) | `ubph buscar/baixar/aplicar` (em construção) | depende do ubph |
| modeler | Primitivas, espelho, matriz, solidificar, booleano, chanfro, subdivisão | ubm (`ub-modelagem`) | nenhuma |
| modeler | Edição (extrudir, inset, bevel, loop cut, knife) | `ubop` (`mesh.*`, modais com `invocar`) | modais exigem UB_JANELA=1 |
| modeler | Coleções COL_, instâncias, cópias ligadas | ubm `col=`, `copia ... ligada`; `ub espalhar`; `ubop collection.*` | criação explícita de hierarquia de coleções por texto: confirmar em ub-modelagem |
| modeler | Merge por distância, normais, apagar soltos | `ubop mesh.remove_doubles`, `mesh.normals_make_consistent`, `mesh.select_loose` | sem relatório "limpeza OK" agregado |
| modeler | Normais ponderadas, sharp, suavizar por ângulo | `ubop object.modifier_add type=WEIGHTED_NORMAL`, `mesh.mark_sharp`, `object.shade_smooth_by_angle` | `+normais` não existe no ubm |
| modeler | Contagem de polígonos por fase | nenhum comando próprio | **lacuna:** medidor de tris/quads/n-gons |
| hard-surface | Booleanos vivos com cortadores | ubm `+bool` | opção de solver exato: ver `ubm sintaxe` |
| hard-surface | Chanfro por camada, pesos de chanfro | ubm `+chanfro`; `ubop mesh.bevel`, `mesh.mark_sharp` | peso de chanfro por aresta: via ubop |
| hard-surface | Greebles instanciados/espalhados | ubm `+matriz`, `copia ligada`, `ub espalhar` | biblioteca de greebles (sem asset pronto) |
| hard-surface | Cabos (curva + bevel) | `ubn` (nós) | sem receita pronta |
| retopology | Quad remesh automático | `ub retopo` (QuadriFlow) | nenhuma |
| retopology | Voxel remesh | `ubs` `remesh` | nenhuma |
| retopology | Shrinkwrap | `ubop object.modifier_add type=SHRINKWRAP` | `+shrinkwrap` não existe no ubm |
| retopology | Poly Build / retopo manual interativo | nenhum | **lacuna:** retopo manual guiado (herói) |
| retopology | Validar polos/quads/n-gons | `ubop mesh.select_by_pole_count`, `mesh.select_non_manifold` | **lacuna:** relatório de topologia |
| uv-workflow | Costuras por ângulo, unwrap, cubo/cilindro/esfera, lightmap | `ubu` (`ub-uv`) | nenhuma |
| uv-workflow | Empacotar com aproveitamento/sobreposição | `ubu` (`empacotar=rust`, `MEDIDA`) | nenhuma |
| uv-workflow | Texel density em px/m | `ubu medir` dá uso/sobreposição | **lacuna:** medir/igualar texel density |
| uv-workflow | UDIM | nenhum | **lacuna:** UDIM por texto |
| uv-workflow | Atlas modular / trim sheet | ubu + ubop | sem planejador de atlas |
| materials | Materiais PBR, vidro, emissivo | ubm `mat` | nenhuma |
| materials | Shaders procedurais (desgaste, sujeira, ferrugem) | `ubn` alvo `mat:Nome@Obj` (`ub-nodes`, `ub-shader-nodes`) | receitas de desgaste não escritas como skill |
| materials | Cor de vértice como máscara | `ubop geometry.color_attribute_add` | pintura de máscara por texto: via ubop |
| materials | Texturas Poly Haven | `ubph aplicar` | em construção |
| materials | Bake de texturas/normal | `ubop achar bake` | **lacuna:** fluxo de bake com validação |
| lighting | Luzes ponto/sol/area/spot, câmera | ubm `luz`, `camera` | temperatura em Kelvin: confirmar opção no ubm |
| lighting | HDRI, mundo, volume scatter | `ubn` alvo `mundo`; `ubph aplicar` | nenhuma |
| lighting | Cintilar/animar luz | uba (`+ruido`, `energia`) | nenhuma |
| lighting | Luzes em coleção e nomeação | ubm `col=` | nenhuma |
| rigging | Esqueleto humano, ossos, espelho, IK | `ubr` (`ub-rig`) | só preset humano; sem preset quadrúpede/criatura |
| rigging | Pesos automáticos | `ubr pesos=rust|blender` | nenhuma |
| rigging | Limpeza/suavização de pesos | `ub pesos`; `ubop object.vertex_group_*` | sintaxe do `ub pesos`: ver skill do comando |
| rigging | Restrições, drivers | uba (`restr(...)`, `:=`) | nenhuma |
| rigging | Rig facial (shape keys/ossos) | `Obj.forma.X` em uba; `ubr osso` | sem gerador de rig facial |
| rigging | Rig mecânico (empties + restrições) | empties por `ubop object.empty_add` (ver ub-modelagem) + uba | sem preset mecânico |
| rigging | Retarget, trava de pé | `ub-retarget` | nenhuma |
| animation | Keyframes, curvas, ciclos, presets | `uba` (`ub-anim`) | nenhuma |
| animation | Ciclos de locomoção prontos | `ub-motion` (MotionBricks), `ub-retarget` | qualidade depende do modelo |
| animation | Animação mecânica (pistão, engrenagem) | uba drivers/restrições | nenhuma |
| animation | NLA push-down / tiras | `ubop nla.*` (UB_JANELA=1) | **lacuna:** NLA sem ferramenta própria |
| animation | Câmera animada | uba (`lente`, `loc`) | nenhuma |
| animation | Validar loop/root motion/chaves de escala | `uba_amostrar` (manual) | **lacuna:** validador de ciclo e de escala em ossos |
| lod-pipeline | LODs por dizimar | ubm `+dizimar`, `ubop mesh.decimate` | razão alvo por LOD: ver `ubm sintaxe` |
| lod-pipeline | Impostores (distantes, árvores) | `ub impostor` (padrão do UB) | nenhuma |
| lod-pipeline | Bake LOD0 para LOD baixo | ubop (ver bake) | **lacuna:** bake de normais entre LODs |
| lod-pipeline | Nomes e tela por LOD | convenção na skill | **lacuna:** gerador de cadeia LOD0-N com validação (tris, slots, UV) |
| collision-proxy | Caixa/esfera/cápsula | ubm `cubo`/`esfera`/`cilindro`; formas do ubf | nenhuma |
| collision-proxy | Convexo único | `ubop mesh.convex_hull` | nenhuma |
| collision-proxy | Decomposição convexa (UCX múltiplos) | nenhum | **lacuna:** collision proxy convexo automático (V-HACD) |
| collision-proxy | Nomes UCX/UBX, coleção COL_Collision | ubm nomes e `col=` | **lacuna:** validar convexidade e nome por engine |
| export-pipeline | FBX/GLTF/OBJ/USD/Alembic/STL/PLY | `ubop export_scene.*`, `wm.*_export` | sem receita validada por engine |
| export-pipeline | Exportador por coleção | `ubop collection.exporter_add`, `collection.export_all` | nenhuma |
| export-pipeline | Validação pré-export e verificação de saída | reimportar + `ubm ler` | **lacuna:** export pipeline com validação (escala, pivô, eixos, tris, UV, nomes) |
| export-pipeline | Perfis por engine (Unreal/Unity/Godot) | só texto na skill | **lacuna:** presets de engine testados |
| qa-review | Prévias/ângulos | `--previa` | captura multi-ângulo automática |
| qa-review | Checklists e auditoria de nomes | skill (manual) | **lacuna:** auditor automático de nomes e orçamentos |
| qa-review | Veredito SHIP/NO-SHIP | skill (texto) | nenhuma |

## Lacunas reais (o que o UB ainda não cobre por ferramenta própria)
1. Collision proxy convexo automático (decomposição, UCX múltiplos) e validação de colisão.
2. Export pipeline com validação: escala/pivô/eixo/tris/UV/nomes antes e depois, e presets Unreal/Unity/Godot testados.
3. Validador de cena: contagem de tris/quads/n-gons, não-manifold, soltos, normais, transformações não aplicadas, auditor de nomes `COL_/SM_/MAT_` e de orçamentos (alimenta ub-qa-review).
4. Texel density (medir e igualar) e UDIM.
5. Gerador de cadeia LOD0-N com validação (tris por LOD, slots de material, UVs) e bake de normais entre LODs.
6. Bake de texturas (normal, AO, curvatura) como fluxo UB com prova.
7. NLA (push-down, tiras, repetir) e validador de ciclo/root motion/chaves de escala.
8. Retopo manual interativo (herói) e relatório de topologia (polos, loops).
9. Rig: preset quadrúpede/criatura/mecânico/facial.
10. Comparação automática prévia x imagem de referência.
Pontos dependentes de PRs externos: `ub pesos`, `ub retopo`, `ub espalhar`, `ub impostor`, `ub-retarget`, `ub-motion`, `ubh`, `ubph` (sintaxe não verificada aqui).
