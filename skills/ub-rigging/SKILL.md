---
name: ub-rigging
description: Use para esqueletos, IK/FK, restrições, pesos, rigs mecânicos e faciais antes de animar, no Ultra Blender com ubr e ub pesos.
---
# UB Rigging
Rigs funcionais, deformação limpa, hierarquia compatível com engine. Ferramenta: `ubr` (skill `ub-rig`). Rigue depois do retopo.

## Fluxo
Esqueleto, ossos, hierarquia, restrições/IK, pesos, teste de deformação, preparo de export.

## Rig humano (UBR)
```
@rig obj=ARM_Heroi malhas=SM_Heroi_Corpo pesos=rust
preset humano altura=1.8
ajustar
espelhar
ik canela.L polo=.108,-.6,.5
```
`preset humano` cria 19 ossos com `.L/.R` (pose T, frente -y); `ajustar` cabe na caixa das malhas. Osso extra: `osso cauda1 0,.1,1 0,.3,1 pai=quadril conectado`. Aplicar: `ubr aplicar a.ubr --blend modelo.blend --salvar out.blend --previa p.png --pose "antebraco.L=0,0,90"`. Ler: `ubr ler arq.blend`.
Nomes: armadura `ARM_<Asset>`; ossos `L_arm_upper`, `spine_01`, `jaw` (o preset usa sufixo `.L/.R`; escolha uma convenção e documente, e para engine confira a exigência de nomes).

## Hierarquia
root, spine_01..03 (clavículas e braços L/R), pernas L/R com pé e dedo.

## IK x FK
| IK | FK |
|---|---|
| Pernas (contato com chão) | Coluna (arco flexível) |
| Braços (posição de mão) | Sobreposição de ombro |
| Pé plantado | Dedos |
| Alcance mecânico | Chicote/cauda |
Padrão: pernas IK, coluna FK, braços alternáveis. Cadeia de IK e pé travado em ciclos: `ub-retarget` (cadeias + IK + trava de pé).

## Restrições (por UBA / ubop)
IK (`ubr ik`), Copy Rotation, Limit Rotation, Stretch To, Child Of (arma), Shrinkwrap (com cuidado). Adicionar: `Obj.osso...` via UBA `restr(TIPO,alvo=,prop=)` (ver `ub-anim`) ou `ubop pose.constraint_add type=COPY_ROTATION`.

## Pesos
1. Pesos automáticos só como ponto de partida (`pesos=rust` rápido; `pesos=blender` por calor; atenção a malhas coladas, onde o rust puxa o vizinho: separe as peças ou use `pesos=blender`).
2. Limpar: normalizar e limitar a 4 influências (`ub pesos`, ver a skill do comando; ou `ubop object.vertex_group_limit_total` e `object.vertex_group_normalize_all`).
3. Suavizar ombros e quadris (`ub pesos`).
4. Testar extremos: pose T, braços para cima, agachar, pescoço, mandíbula (`ubr aplicar ... --pose`).
5. Gradiente nas juntas: nada de 1,0/0,0 duro no centro da dobra.

## Rigs mecânicos
Empties como controles; restrições em vez de pesos; limites de dobradiça iguais às juntas reais; hierarquia espelha a montagem. Drivers (engrenagens, olhar, antena) em UBA: `Mola.scale.z := 1+v*.5 | v=Peso.loc.z`.

## Rosto
Ossos: jogos. Shape keys: cinema/diálogo (`Obj.forma.Sorriso` em UBA). Híbrido: herói de jogo. Mínimo de jogo: mandíbula, piscar L/R, sobrancelha.

## Poses de teste
Pose T/A, braços erguidos, agachado, pescoço no extremo, mandíbula aberta.

## Obrigatório
Rigar após retopo; nomes consistentes; no máximo 4 influências por vértice (engines); testar extremos antes de animar; documentar controles para animadores.
## Proibido
Pesos automáticos sem limpeza em herói; escalar ossos na pose de bind; rigar antes de validar topologia; IK sem polo; várias raízes sem documentação.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
