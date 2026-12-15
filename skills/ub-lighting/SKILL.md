---
name: ub-lighting
description: Use para iluminação cinematográfica ou de jogo (três pontos, HDRI, volumetria, horror, temperatura de cor) no Ultra Blender com ubm, ubn e uba.
---
# UB Lighting
Iluminação guiada por humor: direciona a atenção e serve à direção de arte.

## Fluxo
Direção de arte, key, fill/rim, acento, ambiente, volumetria, preparo de grade de cor, renders de validação.

## Luzes (ubm)
```
luz LGT_Key_Main area 3,-4,4 energia=800 tam=2 alvo=0,0,1
luz LGT_Fill_Soft area -4,-3,2 energia=200 tam=3 alvo=0,0,1
luz LGT_Rim_Back spot 0,4,3 energia=600 alvo=0,0,1.2
luz LGT_Sol sol 0,0,10 energia=3 rot=40,0,30 angulo=1
camera CAM_Hero_01 6,-6,4 alvo=0,0,1 lente=50
```
Tipos: ponto sol area spot. Coleção `COL_Lights` com `col=`. Cor/temperatura da luz: ver `ub-modelagem` (`ubm sintaxe`); se não houver opção, defina por `ubn`/propriedade via UBA (`LGT_Key.data.color`), nunca por Python.

## Três pontos
| Luz | Função | Ajuste |
|---|---|---|
| Key | iluminação principal | 45 graus acima, 30 de lado |
| Fill | suaviza sombra | oposta à key, 1/2 a 1/4 da intensidade |
| Rim | separa o sujeito | atrás, borda brilhante |
Nomes: `LGT_Key_Main`, `LGT_Fill_Soft`, `LGT_Rim_Back`.

## Tipos
Sol: externa direcional. Area: estúdio suave, janelas. Spot: lanternas, palco, horror. Ponto: lâmpadas, preenchimento emissivo.

## Temperatura de cor
| Humor | Kelvin |
|---|---|
| Vela | 1800 |
| Tungstênio | 3200 |
| Luz do dia | 5500 |
| Nublado | 6500 |
| Luar | 8000+ |
Horror: tungstênio quente interno contra luar frio externo.

## HDRI / mundo (ubn alvo `mundo`)
1. Escolha o HDRI do humor (nublado = horror; céu limpo = herói). Baixar: `ubph buscar`, `ubph baixar`, `ubph aplicar` (em construção; ver skill do comando).
2. Gire para a área mais brilhante cair como key (nó de mapeamento do mundo, UBN `mundo`).
3. Força 0,5-2,0; complemente com area lights para separar o sujeito.
4. Esconda o HDRI do fundo se usar cor sólida/névoa.
Animar força: `mundo.no.Background.Strength: 1=1 48=2` (UBA, skill `ub-anim`).

## Horror
Alto contraste, sombras profundas, uma fonte motivada visível, cintilar com ruído na energia, névoa volumétrica para raios de luz, nunca iluminação plana.
Cintilar: `LGT_Lamp.energia: 1=300 +ruido(forca=120,escala=2) +ciclo(depois=rep)` (UBA; ver ub-anim para sintaxe exata).

## Volumetria
Mundo: Volume Scatter (UBN `mundo`); luz com contribuição de volume; densidade 0,01-0,1 (sutil a pesada); anisotropia 0,3-0,8 para raios visíveis.

## Jogo x cinema
| Aspecto | Jogo | Cinema |
|---|---|---|
| Quantidade | mínima | livre |
| Baked | lightmaps (ver ub-uv-workflow) | path trace |
| Dinâmica | sombras em tempo real | ray traced |
| Humor | legibilidade de gameplay | liberdade artística |

## Validação
Prévia (`ubm aplicar ... --previa p.png`) nos ângulos principais; contar luzes e tipos (`ubm ler`); áreas críticas de gameplay legíveis.

## Obrigatório
Motivar cada luz (fixture visível ou fonte lógica); nome `LGT_<Papel>_<Descritor>`; testar legibilidade; alinhar ao estilo; luzes em coleção própria.
## Proibido
Ambiente plano sem direção; luz demais no horror; ignorar consistência de temperatura; luz sem propósito; esquecer volumetria em cenas de humor.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
