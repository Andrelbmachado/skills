---
name: ub-collision-proxy
description: Use para criar proxies de colisão (caixas, cápsulas, esferas, convexos, UCX/UBX) com nomes de engine no Ultra Blender com ubm e ubop.
---
# UB Collision Proxy
Colisores simples e estáveis. Prefira primitivas e peças convexas à malha de render.

## Quando usar
Física/volumes de bloqueio; UCX do Unreal; colisores do Unity; hitboxes de interagíveis.

## Fluxo
Identificar necessidade, construir proxies, nomear certo, testar sobreposições, exportar junto da malha de render.

## Tipos
| Tipo | Uso | Como fazer no UB |
|---|---|---|
| Caixa | caixotes, paredes | `cubo UBX_SM_Caixa_01 x,y,z tam=...` |
| Cápsula | personagens, postes | `cilindro` + esferas nas pontas, ou forma de física `capsula` do ubf |
| Esfera | bolas | `esfera ... r=` |
| Convexo único | orgânico irregular | `ubop mesh.convex_hull` sobre cópia da malha |
| Vários convexos (UCX) | veículos, props complexos | separar a malha em partes e envolver cada uma (convex_hull por parte) |
```
cubo UBX_SM_Caixa_01 0,0,.5 tam=1,1,1 col=COL_Collision_Caixa oculto
copia UCX_SM_Pedra_01 de=SM_Pedra col=COL_Collision_Pedra
```
```
ubop mesh.convex_hull UCX_SM_Pedra_01 sel=tudo
```
Sem decomposição convexa automática (tipo V-HACD): LACUNA, ver MAPA. Para física no Blender: `ubf` define `forma=caixa|esfera|convexo|malha|cilindro|capsula|cone` (skill `ub-fisica`).

## Nomes por engine
```
UCX_SM_Asset_01, UCX_SM_Asset_02   (Unreal, convexo)   UBX_ (caixa)   USP_ (esfera)   UCP_ (cápsula)
SM_Asset_COL                         (proxy simples genérico)
```
O nome deve casar com a malha associada para a associação automática. UCX só convexo.

## Unity
Prefira primitivas da engine; mesh collider com "convex" para rigidbodies dinâmicos; mantenha a coleção de proxies exportável.

## Regras de autoria
1. Ligeiramente menor que a malha visual para não agarrar (conforme projeto).
2. Sem buracos; peças convexas fechadas.
3. Escala aplicada (`ubop object.transform_apply`).
4. Origem alinhada com a malha de render.
5. Coleção `COL_Collision_<Asset>`; sem materiais nos proxies.

## Validação
- [ ] jogador não atravessa bloqueios  - [ ] sem paredes invisíveis maiores que a malha
- [ ] cápsulas de roda/personagem orientadas  - [ ] nomes da engine alvo
Teste de convexidade e de contagem de faces: LACUNA (ver MAPA). Confira visualmente com `--previa`.

## Obrigatório
Poucas formas simples em vez de uma malha complexa; nomes da engine; proxies em coleção dedicada.
## Proibido
Usar o LOD0 de render como malha de física por padrão; UCX não convexo.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
