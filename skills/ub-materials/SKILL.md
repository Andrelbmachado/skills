---
name: ub-materials
description: Use para criar materiais PBR ou estilizados (metal, madeira, vidro, ferrugem), masters reutilizáveis e shaders procedurais no Ultra Blender com ubm e ubn.
---
# UB Materials
Shading de produção com reuso. PBR fisicamente plausível ou estilizado de propósito. Poucos materiais únicos.

## Fluxo
Masters, variações, atribuição, máscaras por cor de vértice, validação, preparo de export.

## Criar e atribuir (ubm)
```
mat MAT_Metal_Escovado cor=#b8bcc2 metal=1 rug=.5
mat MAT_Borracha cor=#1a1a1a rug=.8
mat MAT_Vidro_Fosco vidro rug=.3
mat MAT_Tela_Verde cor=#00ff66 emis=#00ff66 emisf=3
cubo SM_Prop_Caixa_01 0,0,.5 tam=1,1,1 mat=MAT_Metal_Escovado
```
Chaves de `mat`: cor rug metal emis emisf alfa transm ior sss | vidro. Para variação, duplique o master e mude só parâmetros. Shader além disso: `ubn` com alvo `mat:Nome@Obj` (skill `ub-nodes`, `ub-shader-nodes`). Texturas prontas: `ubph buscar` / `ubph baixar` / `ubph aplicar` (Poly Haven, em construção; ver skill do comando; verifique licença CC0).

## Masters
| Master | Base |
|---|---|
| MAT_Metal_Base | Metallic 1, rugosidade ajustável |
| MAT_Plastic_Base | Metallic 0, Specular 0,5 |
| MAT_Fabric_Base | Principled + Sheen |
| MAT_Glass_Base | Transmission 1, IOR 1,45 |
| MAT_Emissive_Base | emissão variável |
| MAT_Organic_Base | subsurface ligado |

## Faixas PBR
| Material | Metallic | Roughness | Nota |
|---|---|---|---|
| Metal polido | 1 | 0,1-0,3 | |
| Metal escovado | 1 | 0,4-0,6 | anisotropia se houver |
| Metal pintado | 0 | 0,3-0,5 | cor = tinta |
| Plástico | 0 | 0,3-0,6 | |
| Borracha | 0 | 0,7-0,9 | |
| Concreto | 0 | 0,8-0,95 | |
| Madeira crua | 0 | 0,5-0,7 | |
| Vidro | 0 | 0 | transmission 1 |
| Pele | 0 | 0,4-0,6 | subsurface 0,1-0,3 |
| Tecido | 0 | 0,7-0,9 | sheen |

## Padrões procedurais (via ubn)
- Máscara de desgaste: Noise, ColorRamp, mistura limpo/gasto.
- Desgaste de borda: nó Bevel + pointiness ou AO.
- Sujeira: AO invertido multiplicado pela cor da sujeira.
- Ferrugem: máscara de Noise sobre metal, cor laranja/marrom.
Escreva em UBN (ver `ub-nodes`; use `ubn achar termo`, `ubn info Nó`). Não escreva JSON de nós nem Python de nós.

## Orçamento de materiais
Herói 3-5; prop padrão 1-2; peça modular 1 (atlas); personagem 3-8 (corpo, roupa, olhos, cabelo); módulo de ambiente 1-2.

## Cor de vértice
RGB como máscara de variação (R desgaste, G sujeira, B umidade); documente o uso dos canais nas notas do material. Criar atributo: `ubop geometry.color_attribute_add`.

## Estilizado
Faixa de rugosidade achatada; cor base pintada à mão em primeiro lugar; luz de contorno por Fresnel; toon se o projeto pedir.

## Obrigatório
Reusar masters; nome `MAT_<Superfície>_<Descritor>`; valores PBR do estilo; respeitar o orçamento; testar na luz alvo.
## Proibido
Material único por objeto (salvo herói); PBR fora do plausível em estilo realista; nomes padrão; finalizar materiais antes das UVs.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
