---
name: ub-export-pipeline
description: Use para exportar do Ultra Blender para FBX, GLTF/GLB, OBJ, USD e Alembic com escala, eixos, pivô, animação e colisão verificados.
---
# UB Export Pipeline
Exports verificados, prontos para engine: escala, eixos, pivôs e dados corretos. Passe primeiro por ub-qa-review (portão obrigatório).

## Fluxo
Validação PASS, configurar export, export de teste, verificar na engine, corrigir, export final, documentar.

## Formato
| Formato | Melhor para | Operador (via `ubop`) |
|---|---|---|
| FBX | Unreal, Unity legado, animação | `export_scene.fbx` |
| GLTF/GLB | web, Godot, Unity moderno | `export_scene.gltf` |
| OBJ | malha estática sem rig | `wm.obj_export` |
| USD | pipelines, VFX | `wm.usd_export` |
| Alembic | caches de VFX | `wm.alembic_export` |
| STL/PLY | impressão / scan | `wm.stl_export`, `wm.ply_export` |
Operadores rodam no executor universal (skill `ub-op`). Coleção com exportador próprio: `collection.exporter_add` e `collection.export_all` (via ubop).

## Exemplos
```
ubop export_scene.fbx SM_Asset filepath=/saida/SM_Asset.fbx use_selection=sim apply_scale_options=FBX_SCALE_ALL axis_forward=-Z axis_up=Y bake_anim=nao
ubop export_scene.gltf SM_Asset filepath=/saida/SM_Asset.glb export_format=GLB use_selection=sim
```
Os nomes de propriedades vêm do operador do Blender 5.3; se o ubop recusar, ele sugere parecidos (`ubop achar fbx`). Para exportar um grupo de objetos, selecione-os pelo primeiro nome do comando ou pela coleção exportadora.

## Padrão FBX (jogo)
Escala 1,0; Apply Scalings: FBX All; Forward -Z; Up Y; Apply Unit ligado; Mesh ligado; Armature ligado se rigado; Bake Animation ligado se animado; Path Mode: Copy (embutir texturas).
## Padrão GLTF
GLB (arquivo único) ou GLTF separado; objetos selecionados; +Y para cima; compressão Draco se a engine suportar.

## Matriz de verificação
| Verificar | Como |
|---|---|
| Escala | medir uma dimensão conhecida na engine |
| Pivô | contato com o chão / pegada |
| Eixo frontal | comparar com a convenção da engine |
| Normais | sombreado na engine |
| Materiais | quantidade de slots e texturas |
| Animação | tocar a ação na engine |
| Colisão | importar a malha de colisão à parte |
Reimportar o arquivo (`ubop import_scene.fbx`/`import_scene.gltf`) em cena vazia e checar com `ubm ler` e `ubu medir` é a verificação possível dentro do UB; validador dedicado: LACUNA (ver MAPA).

## Engine
- **Unreal:** 1 unidade = 1 cm (confirmar; pode precisar escala 0,01); importar normais e tangentes; colisão importada separada; LOD automático por `SM_Asset_LOD0`.
- **Unity:** escala 1,0 costuma servir; GLTF para pipelines modernos; mapeamento Humanoid em personagens.
- **Godot:** GLTF/GLB preferido; +Y para cima.

## Colisão
Exporte a malha de render separada da colisão; colisão convexa/caixa; nome `SM_Asset_COL` ou `UCX_`; sem materiais; transformações aplicadas (ver ub-collision-proxy).

## Animação
Uma ação por arquivo (ou liste as ações); 30 fps; assar restrições antes (`ubop nla.bake` ou `ubop anim.channels_bake`, UB_JANELA=1; ver ub-animation); armadura + malha skinada no mesmo arquivo; sem escala não aplicada no rig.

## Lote (kits modulares)
Coleção `COL_Export`; exportar cada módulo ou atlas combinado; origem consistente por tipo de módulo; documentar pontos de snap em README.

## Documentação de entrega
```
Pacote: <Asset> | Formato | Escala: 1 unidade = 1 m | Frente/Cima (real)
Arquivos: SM_Asset.fbx, T_Asset_BC.png, T_Asset_N.png ...
Notas de import (engine) | Validação: PASS <data>
```

## Obrigatório
Passar na validação antes; aplicar transformações; testar a importação na engine; documentar escala e eixos; colisão separada em jogos.
## Proibido
Exportar com escala não aplicada ou sem validar; misturar colisão e render sem documentar; supor que o FBX padrão serve a toda engine; exportar todos os modificadores sem testar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
