---
name: ub-hard-surface
description: Use para modelagem hard surface (sci-fi, armas, máquinas, veículos) com booleanos vivos, chanfros por camada, normais ponderadas e greebles instanciados no Ultra Blender.
---
# UB Hard Surface
Superfícies legíveis com lógica de fabricação. Pilha limpa e não destrutiva. Comandos: ubm (`ub-modelagem`), `ubop` (`ub-op`).

## Princípios
1. Formas primárias primeiro (a silhueta lê de longe).
2. Lógica de fabricação: quebras de painel nas emendas construtivas.
3. Hierarquia: primário > secundário > terciário > micro (greebles).
4. Toda forma sugere função.
5. Largura de chanfro uniforme por camada de detalhe.

## Fluxo
Referência, blockout em escala, volumes primários, quebras de painel, cortes booleanos, chanfro, normais ponderadas, greebles instanciados, planejamento de UV, materiais.

## Booleanos (ubm)
```
cubo SM_Corpo 0,0,1 tam=2,1,1
  +bool SM_Cutter_Respiro          # alvo vira arame e some do render
  +chanfro .005 seg=2              # chanfro DEPOIS do booleano
cubo SM_Cutter_Respiro 0.4,0,1.5 tam=.4,.2,.1 col=COL_Booleans
```
Regras: cortadores em `COL_Booleans` com nome `SM_Cutter_<Feature>`; aplicar escala nos operandos antes; booleano vivo até o preparo do export; solver exato para mecânica (ver `ubm sintaxe` para a opção); sem booleano em superfície curva sem topologia de suporte; duplique a malha antes do primeiro booleano (`copia ... de=`). Evite `suave` em peças com `+bool` (sombreado feio nos furos).

## Chanfro por camada
| Camada | Largura | Segmentos |
|---|---|---|
| Arestas primárias | 0,005-0,02 m | 2-3 |
| Linhas de painel | 0,001-0,003 m | 1-2 |
| Micro detalhe | 0,0005-0,001 m | 1 |
`+chanfro .01 seg=3` por peça; chanfro seletivo por peso/marcação: `ubop mesh.mark_sharp` e `ubop mesh.bevel sel=... affect=EDGES`. Nunca chanfrar a malha complexa inteira de modo uniforme.

## Normais
Ângulo de suavização 30-45 graus; peso de chanfro 1,0 = aresta viva, 0-0,5 = transição suave; modificador Normais Ponderadas após o chanfro, com "manter vivas" ligado e ângulo 30 (`ubop object.modifier_add type=WEIGHTED_NORMAL`; ajuste de props: ver skill ub-op).

## Linhas de painel
1. Inset + leve extrusão para dentro (`ubop mesh.inset`, `mesh.extrude_region_move`).
2. Corte de faca em painéis planos (`ubop mesh.knife_project`; modal, ver ub-op `invocar`).
3. Booleano com caixas finas (preferido).
4. Normal map para painéis distantes.
Onde pôr: limites estruturais, escotilhas, pontos de manutenção, transições de material, emendas de fabricação.

## Greebles
Instancie, nunca modele único (salvo herói). Coleção `COL_Greebles`, malha separada para ligar/desligar. Espalhe com `+matriz N desloc=...` ou `ub espalhar`. Não deixe dominar o polycount.

## Referência de fabricação
| Real | Modelagem |
|---|---|
| Dobra de chapa | chanfro + inset leve |
| Solda | tira fina elevada ou normal map |
| Parafusos | cilindro instanciado, inset hexagonal |
| Grade de ventilação | booleano + `+matriz` |
| Cabos | curva + bevel ou nós (`ubn`, skill ub-nodes) |
| Gaxeta | malha separada com canal rebaixado |

## Veículo/nave
Simetria no eixo central desde cedo (`+espelho x`); linhas de fluxo seguem a lógica aerodinâmica; trem de pouso e propulsores são objetos separados; LOD: detalhe de painel vai para normal à distância (ver ub-lod-pipeline).
## Arma
Pivô na pegada; linha de mira verificada; peças móveis (ferrolho, carregador) como objetos; 1ª pessoa: silhueta otimizada.

## Estilo
Realista: chanfro completo + PBR. Lowpoly: sem micro-chanfro, painéis grandes. Horror: desgaste industrial assimétrico. Estilizado: quebras e chanfros exagerados.

## Obrigatório
Plausibilidade de fabricação; pilha não destrutiva até o export; instâncias para detalhe repetido; silhueta checada a cada 45 graus (`--previa` em ângulos); escala aplicada antes de booleanos.
## Proibido
Booleano em curva sem suporte; chanfro uniforme global; parafuso único modelado um a um; pular normais ponderadas; estourar orçamento com micro-detalhe.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
