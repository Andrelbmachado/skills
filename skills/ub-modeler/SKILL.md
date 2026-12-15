---
name: ub-modeler
description: Use para blockout, modelagem geral, pilha de modificadores, coleções, instâncias e limpeza de malha no Ultra Blender com ubm.
---
# UB Modeler
Modelagem base, não destrutiva por padrão, sempre por texto UBM (skill `ub-modelagem`). Edição fora do alcance do ubm: `ubop` (skill `ub-op`). Python só como último recurso, avisando o usuário.

## Fluxo
1. Cena: coleções, referência de escala, nomes.
2. Blockout com primitivas, espelho e matriz.
3. Refino por modificadores ou operadores de edição.
4. Pilha de modificadores não destrutiva.
5. Limpeza (merge, normais, soltos).
6. Entrega para UV/materiais ou skill de disciplina.

## Organização
```
COL_Projeto
 COL_Reference  (escala, imagens)   COL_Blockout (provisório)
 COL_Geo        (final)             COL_Collision (proxies)
 COL_Instances  (empties/coleções)  COL_Export
```
Nomes: `SM_` malhas, `MAT_` materiais, `COL_` coleções (ver ub-director e ub-export-pipeline). Nunca deixe `Cube.001`.

## Exemplo mínimo (ubm)
```
@cena limpar
mat aco cor=#9aa0a6 metal=1 rug=.35
cubo SM_Prop_Caixa_01 0,0,.5 tam=1,1,1 col=COL_Blockout mat=aco
  +chanfro .01 seg=3
  +espelho x
```
Para ler uma cena existente: `ubm ler arq.blend`, edite o texto e reaplique. Valide antes: `ubm validar`.

## Ordem da pilha (de baixo para cima)
1. Espelho (simetria) 2. Matriz (repetição) 3. Solidificar 4. Booleano (vivo até o export) 5. Chanfro 6. Normais ponderadas (hard surface; via `ubop object.modifier_add type=WEIGHTED_NORMAL`, confirme com `ubop achar weighted`) 7. Subdivisão (só com loops de suporte).
Regras: booleanos vivos até o preparo de export; aplicar espelho só com topologia final (`+aplicar`); nunca empilhar subdivisões sem loops; documente a função de modificadores complexos.

## Edição de malha (por ubop)
| Operação | Comando |
|---|---|
| Extrudir | `ubop mesh.extrude_region_move Obj sel=topo TRANSFORM_OT_translate.value=0,0,1` |
| Inset | `ubop mesh.inset Obj sel=topo thickness=.15` |
| Chanfro de edição | `ubop mesh.bevel Obj sel=tudo offset=.03 segments=2 affect=EDGES` |
| Loop cut | `ubop mesh.loopcut_slide Obj modo=edicao invocar em=0.5,0.5` (UB_JANELA=1) |
| Merge por distância | `ubop mesh.remove_doubles Obj sel=tudo threshold=0.0001` |
| Normais para fora | `ubop mesh.normals_make_consistent Obj sel=tudo` |
| Suavizar por ângulo | `ubop object.shade_smooth_by_angle Obj modo=objeto` |
| Aplicar transformações | `ubop object.transform_apply Obj` (props: location, rotation, scale; `ubop achar transform_apply`) |
| Separar / juntar | `ubop mesh.separate`, `ubop object.join` |

## Precisão
Números exatos nos próprios comandos (`tam=`, `pos`); origem do mundo para peças modulares; aplicar escala antes de booleanos; vistas ortográficas via `--previa` para conferir arquitetura.

## Instâncias
| Método | Uso |
|---|---|
| `copia Nome de=Original ... ligada` | props idênticos (mesma malha) |
| Instância de coleção | kit modular (ver skill ub-op: `object.collection_instance_add`) |
| `ub espalhar` | espalhar objetos em escala (ver a skill do comando) |
| `+matriz N desloc=x,y,z` | repetição linear |
Prefira instâncias a geometria duplicada.

## Normais
Ângulo 30-60 graus em hard surface; marcar sharp (`ubop mesh.mark_sharp`) para controlar chanfro; limpar normais customizadas antes do retopo.

## Checklist de limpeza
- [ ] Merge por distância (0,0001 m)  - [ ] sem geometria solta  - [ ] sem faces internas
- [ ] normais para fora  - [ ] escala aplicada  - [ ] malha fechada (salvo intenção)  - [ ] triângulos dentro do orçamento
Para medir: `ubm ler` e `ubu medir` (UV); contagem de tris e não-manifold: ver MAPA (lacuna de validador).

## Obrigatório
Não destrutivo até o export; prefixo `SM_` desde o início; blockout separado do final; transformações aplicadas antes de booleano/export; topologia validada antes de passar adiante.
## Proibido
Apagar blockout antes da silhueta aprovada; aplicar todos os modificadores cedo; nomes padrão; modelar sem escala; pular limpeza.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
