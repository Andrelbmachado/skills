---
name: ub-retopology
description: Use para refazer a topologia de malhas esculpidas ou densas em quads limpos antes de rig e UV, com ub retopo e shrinkwrap no Ultra Blender.
---
# UB Retopology
Topologia limpa para deformar, desdobrar UV e performar. Dominante em quads, pronta para animação.

## Quando usar
Depois de esculpir (`ub-escultura`), antes de rig/UV; redução de polígonos preservando silhueta; consertar topologia de booleano ou scan.

## Fluxo
Referência alta, guias, bloqueio, refino de loops, polos, limpeza de triângulos, validação, entrega para UV.

## Métodos
| Método | Melhor para | Comando UB |
|---|---|---|
| Quad remesh automático | fundo, blockout rápido | `ub retopo` (QuadriFlow; ver skill do comando para opções) |
| Voxel remesh | malha uniforme para esculpir | `ubs`: `remesh .03` (ver ub-escultura) |
| Shrinkwrap + manual | herói, orgânico | modificador shrinkwrap via `ubop object.modifier_add type=SHRINKWRAP` |
| Poly Build manual | rosto, mãos | LACUNA: ferramenta interativa sem equivalente textual (ver MAPA) |
Padrão de produção: manual/shrinkwrap para herói; quad remesh + limpeza para fundo. Nunca deixe auto-retopo sem limpeza em herói.

## Regras de loops
- Loops seguem a direção do músculo/deformação; um loop por mudança de forma importante.
- Comprimento de aresta uniforme nas zonas de deformação.
- Polos redirecionados (mínimo 3 arestas); esconder polos atrás da cabeça, axilas, virilha.
| Local | Aceitável | Evitar |
|---|---|---|
| Topo da cabeça | polo de 3-5 | - |
| Canto interno do olho | polo redirecionado | polo no canto |
| Ombro | polo de 3 escondido | estrela no deltoide |
| Atrás do joelho | polo na dobra | polo na frente |

## Política de triângulos
Triângulos ok em malha estática; converter para quads em rosto, juntas, dedos; sem n-gons em superfície que deforma; triângulos em áreas ocultas (couro cabeludo, boca por dentro). Converter para triângulos no fim: `+triangular` (ubm) ou `ubop mesh.quads_convert_to_tris`.

## Preparo com shrinkwrap
1. Duplique a malha alta para coleção de referência (`copia SM_Alta_Ref de=SM_Alta` e `oculto`).
2. Crie a malha de retopo (`ubm`) e adicione shrinkwrap alvo na alta (ver skill ub-op para props: target, wrap_method).
3. Confira distância (sem interseção).
4. Entregue em `COL_Geo_LowPoly`.

## Orçamento
Ver tabela de ub-director. É no retopo que o orçamento é imposto. Mais densidade em rosto e mãos.

## Validação
- [ ] Quads nas áreas de deformação  - [ ] loops apoiam as juntas do rig
- [ ] sem não-manifold (`ubop mesh.select_non_manifold` e conferir saída)  - [ ] silhueta igual à alta (`--previa`)
- [ ] dentro do orçamento  - [ ] polos em locais aceitáveis  - [ ] malha fechada (se exigido)
Planeje loops de expressão em personagens (rosto).

## Obrigatório
Retopo antes de rigar malha deformável; preservar silhueta; conhecer requisitos do rig; validar manifold antes do UV.
## Proibido
Auto-retopo sem limpeza em herói; n-gons que deformam; pular validação; densidade uniforme.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
