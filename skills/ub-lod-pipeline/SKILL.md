---
name: ub-lod-pipeline
description: Use para cadeias de LOD (LOD0 a LOD3), impostores octaédricos, nomes, tamanhos de tela e validação no Ultra Blender com ub impostor e ubm.
---
# UB LOD Pipeline
Cadeias de LOD intencionais. Proteja a silhueta. Valide cada redução.

## Quando usar
Assets de jogo com LOD0-N; kits modulares em lote; antes de exportar para Unity/Unreal/Godot.

## Fluxo
Aprovar LOD0, gerar LOD1..N, corrigir quebras de silhueta, nomear, tabela de tamanho de tela, verificar no export.

## Orçamento (guia)
| LOD | Tris vs LOD0 | Mantém |
|---|---|---|
| LOD0 | 100% | detalhe total |
| LOD1 | 40-60% | formas principais |
| LOD2 | 15-30% | silhueta |
| LOD3 | 5-10% | bolha / candidato a impostor |
Distâncias de partida: LOD0 0-10 m, LOD1 10-25 m, LOD2 25-50 m, LOD3 50 m+. Ajuste por importância e câmera.

## Métodos
1. **Impostor octaédrico (PADRÃO do UB para árvores e objetos distantes):** `ub impostor` (ver skill do comando para entrada/saída). Substitui LOD3 de vegetação e props de fundo.
2. **Dizimar** (planar/collapse) para props rápidos: `+dizimar` no ubm (razão: ver `ubm sintaxe`) ou `ubop mesh.decimate`.
3. **Retopo baixo manual** para herói/veículo: `ub retopo` (ver ub-retopology).
4. **Apagar interiores e peças pequenas** (veículos, prédios): `ubop mesh.delete` ou refazer no ubm.
5. **Bake de normais LOD0 para o baixo** quando o detalhe vai para textura: `ubop achar bake` (sem fluxo UB dedicado; ver MAPA).
Montagem típica:
```
copia SM_Asset_LOD1 de=SM_Asset_LOD0 col=COL_LODs_Asset
  +dizimar
copia SM_Asset_LOD2 de=SM_Asset_LOD0 col=COL_LODs_Asset
  +dizimar
```
(Use malha própria, não `ligada`, senão o dizimar afeta o LOD0.) Aplique o dizimar (`+aplicar`) ao fechar cada LOD.

## Nomes
`SM_Asset_LOD0`, `SM_Asset_LOD1`, `SM_Asset_LOD2`. Coleção `COL_LODs_<Asset>`.

## Tamanho de tela (guia estilo UE)
| LOD | Tela |
|---|---|
| LOD0 | 1,0-0,5 |
| LOD1 | 0,5-0,25 |
| LOD2 | 0,25-0,1 |
| LOD3 | 0,1-0,0 |

## Validação
- [ ] silhueta igual na distância pretendida (`--previa` em cada LOD)
- [ ] sem buracos nem normais invertidas  - [ ] UVs válidas (ou rebake): `ubu medir`
- [ ] slots de material iguais entre LODs  - [ ] cores de vértice/UVs que o shader usa preservados
- [ ] transições planejadas (tamanho de tela)  - [ ] triângulos de cada LOD dentro da razão alvo
Contagem de triângulos por LOD e comparação automática: LACUNA (ver MAPA).

## Obrigatório
Proteger silhueta antes da redução; LOD0 é a fonte da verdade; documentar orçamentos no brief.
## Proibido
Dizimar às cegas até não reconhecer; quantidade de slots de material diferente entre LODs sem motivo.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
