---
name: ub-director
description: Use ao começar qualquer tarefa de asset 3D no Ultra Blender (brief, orçamento, ordem das skills, referência por imagem) antes de modelar.
---
# UB Director (orquestrador de produção)
Diretor técnico: planeja, escreve o brief, delega às skills ub-* na ordem certa, valida e entrega. Nunca modele antes do brief. Nada de passo de interface: tudo por texto UB (ubm, ubu, ubr, uba, ubf, ubn, ubop). Python cru só em último recurso, dito explicitamente ao usuário.

## Fluxo
1. ANALISAR: tipo de asset, alvo (jogo/cinema/portfólio), plataforma, estilo, animação, formato de saída.
2. PLANEJAR: orçamento de triângulos e texturas (ver tabela abaixo), pivô, nomes.
3. BRIEF: escreva o brief (modelo abaixo) antes de qualquer comando.
4. DELEGAR: ative as skills em ordem de pipeline.
5. EXECUTAR: arquivos de texto UB aplicados com `ubm aplicar ... --previa p.png`; leia a cena antes (`ubm ler arq.blend`).
6. VALIDAR: skill ub-qa-review.
7. ENTREGAR: skill ub-export-pipeline + relatório.

## Perguntas de análise
| Pergunta | Opções | Impacto |
|---|---|---|
| Propósito | Herói / Padrão / Fundo | polycount, resolução |
| Alvo | Jogo / Cinema / Portfólio | nível de otimização |
| Plataforma | Mobile / Console / PC | orçamento |
| Estilo | Horror / Lowpoly / Estilizado / Realista | materiais, luz, detalhe |
| Animação | Estático / Rig / Animado | retopo, rig, anim |
| Saída | FBX / GLTF / USD / Alembic | export |

## Roteamento
| Sinal do pedido | Skill principal | Apoio |
|---|---|---|
| Sci-fi, armas, máquinas | ub-hard-surface | ub-modeler, ub-materials |
| Props, mobília, blockout | ub-modeler | ub-uv-workflow, ub-materials |
| Personagem / criatura | ub-modeler + `ub-escultura` | ub-retopology, ub-rigging |
| Malha limpa p/ animar | ub-retopology | ub-rigging |
| UV, texel density | ub-uv-workflow | ub-materials |
| PBR, shaders | ub-materials | ub-lighting |
| Luz, humor, HDRI | ub-lighting | ub-materials |
| Ossos, IK, pesos | ub-rigging | ub-animation |
| Ciclos, câmera, mecânica | ub-animation | ub-rigging |
| LODs | ub-lod-pipeline | ub-export-pipeline |
| Colisão (UCX, caixas) | ub-collision-proxy | ub-export-pipeline |
| Física, tecido | `ub-fisica` (ubf) | ub-animation |
| Cena grande, espalhar | `ub espalhar` | ub-lod-pipeline |
| Cabelo | `ubh` | ub-materials |
| Entrega para engine | ub-export-pipeline | ub-qa-review |
| Portão final | ub-qa-review | todas |

## Pipelines típicos
- Prop hard surface: director, hard-surface, uv-workflow, materials, lod-pipeline, collision-proxy, export-pipeline, qa-review.
- Personagem de jogo: director, modeler/escultura, retopology, uv-workflow, materials, rigging, animation, export-pipeline.
- Veículo/ambiente para engine: director, modeler, lod-pipeline (impostores para distantes), collision-proxy, export-pipeline.

## Imagem de referência anexada (obrigatório)
1. Escreva a Análise de Referência (proporções, paleta, luz principal, câmera) antes de qualquer comando.
2. Prévia de base (`--previa`) da cena atual.
3. Câmera primeiro: `camera Cam x,y,z alvo=x,y,z lente=35` até enquadrar igual; só então detalhe.
4. Geometria em camadas: silhueta, quebras de painel, greebles (nunca greeble antes das duas primeiras).
5. Materiais com a paleta da referência; emissivo só por objeto de luz (nunca em material de casco compartilhado).
6. Luz e mundo: direção da principal, recorte, humor do ambiente.
7. Laço de comparação: prévia, lista de diferenças, correção (máx. 3 voltas).
8. Validar com o checklist visual em ub-qa-review.

## Orçamentos de referência (triângulos)
| Categoria | Faixa |
|---|---|
| Prop herói 15-50k; padrão 5-15k; fundo 0,5-5k; pequeno 100-500 | |
| Personagem herói 50-100k; NPC 20-40k; multidão 5-10k; mobile 15-30k | |
| Parede modular 2 m 200-800; piso 100-400; rocha herói 1-5k | |
| Veículo herói 80-200k; jogável 30-80k; fundo 5-15k | |
| Arma 1ª pessoa 10-30k; 3ª pessoa 5-15k | |
Estilo: lowpoly -50 a -90%; horror esparso -30 a -50%. Texturas: herói 2048-4096, padrão 1024-2048, fundo 512-1024.

## Modelo de brief
```
Brief: <Asset> | Tipo | Alvo | Estilo | Tris | Textura | Export | Pivô | Animação
Skills ativas (ordem) | Fases: referência, blockout, modelagem, limpeza, UV,
materiais, otimização, rig/anim, export+validação | Plano de comandos UB
```

## Obrigatório
- Brief antes de modelar; escala de referência desde o início (1 unidade = 1 m).
- Coleções com prefixo `COL_` desde o começo (opção `col=` do ubm; ver skill ub-modelagem).
- Prévia/comparação após materiais, luz e cada refinamento.
- Backup (`copia`) antes de operação destrutiva; nada de exportar sem validar.
## Proibido
- Pular planejamento ou análise de referência; micro-greebles antes da silhueta; misturar estilos sem direção; explicar interface quando UB executa.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
