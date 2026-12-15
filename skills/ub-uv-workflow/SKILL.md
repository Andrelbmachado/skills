---
name: ub-uv-workflow
description: Use para costuras, desdobrar UV, empacotar, texel density, lightmap e atlas modular no Ultra Blender com o ubu.
---
# UB UV Workflow
UV eficiente com texel density consistente, costuras escondidas, pronta para engine. Ferramenta: `ubu` (skill `ub-uv`).

## Quando usar
Topologia travada, antes de texturizar; canal de lightmap; atlas de kit modular; UDIM para herói.

## Fluxo
Planejar, costuras, desdobrar, checar texel density, empacotar, decidir espelho/sobreposição, lightmap, validar.

## Receita UBU
```
@uv margem=.005 empacotar=rust res=2048
costura SM_Caixa angulo=40          # costura em arestas acima do ângulo e nas bordas
uv SM_Caixa costuras                # produção: costura manual + unwrap
uv SM_Rocha*                        # curinga no nome
```
Aplicar: `ubu aplicar a.ubu --blend cena.blend --salvar out.blend --previa uv.png`. Saída: por malha `EMPACOTE` e `MEDIDA ilhas uso sobreposicao`. `ubu medir x.blend` mede qualquer arquivo.

## Onde costurar
Atrás da cabeça, linha da coluna, parte interna de braços/pernas, queixo, parte de baixo, bordas de painel (emendas construtivas), áreas cobertas por roupa.
Nunca: frente do rosto, superfícies principais visíveis, centro de juntas que deformam.

## Texel density
`TD = resolução da textura / tamanho da ilha no espaço UV`.
| Tier | px/m |
|---|---|
| Herói | 512-1024 |
| Padrão | 256-512 |
| Fundo | 128-256 |
Mesma densidade em peças de kit que dividem atlas. Medição de TD em px/m: LACUNA (o `ubu medir` dá uso e sobreposição; ver MAPA).

## Métodos (ubu)
| Método | Uso |
|---|---|
| `inteligente` (angulo=66) | só blockout, nunca final |
| `cubo` (tam=1) | hard surface caixotado |
| `cilindro` / `esfera` | formas de revolução |
| `costuras` | produção (costura + desdobrar) |
| `luz` | canal de lightmap |
Faixas/estradas (follow active quads): `ubop uv.follow_active_quads` (ver ub-op).

## Empacotamento
Margem 0,002-0,01 (em fração do quadrado; .01 ≈ 10 px em 1024); girar ilhas para aproveitar (`girar=1`); agrupar por ID de material; ilhas relacionadas próximas. O empacotador em Rust é o padrão (mais uso e 20-90x mais rápido que `uv.pack_islands`); `empacotar=blender` só para comparar.

## Espelho
Espelhar UV em personagens simétricos economiza textura; desloque a metade espelhada se a engine exigir bake único; nomeie `_L`/`_R` se separadas.

## UDIM
Para herói acima de um 4K: 1001 cabeça, 1002 torso, 1003 membros. Documente no brief. (Sem comando UB próprio: ver MAPA.)

## Lightmap
Segundo canal, sem sobreposição, margem maior (0,02+), empacotado separado: `uv Obj luz canal=UVMap2` (nome do canal: ver ub-uv).

## Atlas modular
Resolução comum (2048/4096); ilhas de cada módulo em regiões do atlas; trim sheet para detalhe repetido; variação por cor de vértice (`ubop geometry.color_attribute_add`); documente o layout.

## Validação
- [ ] sem sobreposição indevida (`sobreposicao` = 0 no MEDIDA)  - [ ] TD consistente  - [ ] costuras escondidas
- [ ] ilhas em 0-1 (ou UDIM)  - [ ] lightmap separado se preciso  - [ ] uso do empacotamento > 75%

## Obrigatório
Planejar UV antes da modelagem final; TD consistente; costuras em arestas construtivas; lightmap quando há luz baked; documentar atlas.
## Proibido
UV inteligente como final; sobreposição em detalhe único (salvo espelho); TD inconsistente; costura em face visível; sem margem.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
