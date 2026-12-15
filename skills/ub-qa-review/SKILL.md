---
name: ub-qa-review
description: Use como portão de qualidade antes de exportar ou entregar um asset: prévias, checklists, auditoria de nomes e veredito SHIP/NO-SHIP no Ultra Blender.
---
# UB QA Review
Revisão com prévias, checklist e veredito explícito.

## Quando usar
Antes de export/entrega; após marcos de modelagem/lookdev; comparação final com referência; checagens periódicas da cena.

## Fluxo
Reunir orçamentos do brief, prévias dos ângulos, checklists, listar defeitos por severidade, corrigir ou rejeitar, reverificar, veredito.

## Prévias obrigatórias
1. 3/4 herói  2. ortográfica ou perfil se a proporção importa  3. wireframe/visão de polígonos (opcional)  4. beauty de material/luz  5. contra a referência (se houver).
Gerar: `ubm aplicar a.ubm --blend cena.blend --previa p.png`; UV: `ubu ... --previa uv.png`; rig/pose: `ubr ... --previa p.png --pose "..."`; física: `ubf ... --previa p.png --quadro N`.

## Dados da cena
`ubm ler arq.blend` (objetos, modificadores, materiais), `ubu medir x.blend` (UV: ilhas, uso, sobreposição), `ubr ler`, `uba_ler`. Contagem de triângulos e não-manifold por ferramenta própria: LACUNA (ver MAPA); provisório: `ubop mesh.select_non_manifold` e `ubop mesh.select_loose` e leitura da saída.

## Checklist de validação
Escala e transformação: [ ] 1 unidade = 1 m  [ ] origem no pivô lógico  [ ] transformações aplicadas  [ ] eixo frontal certo.
Topologia: [ ] sem n-gons que deformam  [ ] dominante em quads  [ ] sem vértices duplicados  [ ] sem solto/interno/não-manifold  [ ] normais corretas  [ ] bordas duras com normais ponderadas ou sharp.
UV: [ ] layout eficiente  [ ] TD consistente  [ ] costuras escondidas  [ ] sem sobreposição  [ ] lightmap se preciso.
Materiais: [ ] 1-3 por prop  [ ] PBR plausível  [ ] resolução no orçamento  [ ] sem slots sem uso  [ ] nomes `MAT_`.
Organização: [ ] coleções `COL_`  [ ] malhas `SM_`  [ ] blockout/referência separados  [ ] colisão em `COL_Collision`.
Performance: [ ] triângulos no orçamento  [ ] LODs (`ub-lod-pipeline`)  [ ] instâncias para repetição  [ ] nós baked se preciso.
Export: [ ] formato confirmado  [ ] animação/armadura testada  [ ] materiais/texturas documentados  [ ] nomes compatíveis.
Jogo: [ ] silhueta legível na distância  [ ] colisão simplificada  [ ] sem detalhe alto em superfície oculta.

## Checklist visual (tarefas com referência)
[ ] proporções e silhueta  [ ] ângulo/lente da câmera igual  [ ] paleta de cor  [ ] direção e humor da luz  [ ] hierarquia de detalhe (silhueta, painéis, greebles).

## Convenções de nome
| Tipo | Prefixo |
|---|---|
| Coleção `COL_` | Malha `SM_` | Material `MAT_` | Textura `T_` (`_BC _N _ORM _R _M _AO _E _H`) |
| Animação `AN_` | Armadura `ARM_` | Nós `GN_` | Câmera `CAM_` | Luz `LGT_` |
PascalCase, sem espaços, sequências `_01`, descritivo, até 64 caracteres. LOD: `_LOD0..3`; colisão: `_COL`, `UCX_`, `UBX_`.

## Severidade
| Nível | Significado |
|---|---|
| Blocker | escala errada, normais quebradas, estoura orçamento |
| Major | silhueta/legibilidade, pivôs ruins |
| Minor | nomes, sombreado leve, pequenas lacunas |
| Note | polimento opcional |

## Veredito
```
QA: <Asset> | Resultado: SHIP / SHIP COM NOTAS / NO-SHIP
Orçamentos: tris/texturas vs alvo | Prévias: lista
Blockers | Majors | Minors | Próximas ações
```

## Obrigatório
Veredito explícito; prévias para toda afirmação visual; reverificar após correções antes de virar SHIP.
## Proibido
Carimbar sem prévias em tarefa visual; ignorar estouro de orçamento sem aprovação.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
