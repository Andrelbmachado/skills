---
name: ub-animation
description: Use para animação pronta para jogo (ciclos de andar/correr/idle, mecânica, câmera, curvas, NLA) no Ultra Blender com uba, ub-retarget e ub-motion.
---
# UB Animation
Movimento limpo, silhuetas legíveis, export compatível. Texto UBA (skill `ub-anim`); nunca keyframe/fcurve em Python.

## Fluxo
Referência, blocking, breakdown, spline, polimento, validar ciclo, tira NLA, export. Ler existente antes: `uba_ler`; conferir sem render com `uba_amostrar`; depois `uba_aplicar`.

## Ciclos
| Ciclo | Poses-chave | Quadros (30 fps) |
|---|---|---|
| Andar | contato, baixa, passagem, alta x2 | 24-32 |
| Correr | contato, impulso, voo, recuperação | 16-24 |
| Idle | respirar, troca de peso, piscar | 60-120 em loop |
Nome da ação: `AN_<Char>_<Ação>_<Variante>`.
```
@cena fps=30 ini=1 fim=28
ARM_Heroi.osso.coxa.L.rot.x: 1=20 8=-10 15=-20 22=10 28=20 ~bez ciclo
ARM_Heroi.osso.coxa.R.rot.x: 1=-20 8=10 15=20 22=-10 28=-20 ~bez ciclo
```
(Valores ilustrativos; endereço `Obj.osso.B.rot` e `ciclo`: ver ub-anim.)
Geração de movimento pronta: `ub-motion` (MotionBricks) e `ub-retarget` (passar animação entre esqueletos com IK e trava de pé).

## Princípios aplicados
Tempo (peso pelo espaçamento), arcos naturais, sobreposição (secundário defasado), antecipação, exagero conforme o estilo.

## Mecânica
Restrições em vez de deformação; dobradiça = Limit Rotation (`restr(LIMIT_ROTATION,...)`); pistões = Stretch To ou Copy Location; engrenagens = driver (`Eng2.rot.z := -v*2 | v=Eng1.rot.z`); portas = pivô vazio + rotação por chave.

## Curvas (Graph Editor)
1. Blocking em passo: `~const`.
2. Spline: `~bez` com `h=auto`.
3. Ease: alças livres `/(-6,0,6,0)` ou `~sine.io`.
4. Ciclo: `+ciclo(antes=rep,depois=rep)`; confira a emenda do loop com `uba_amostrar`.
5. Limpar chaves redundantes: `ubop graph.clean` (UB_JANELA=1) ou o preset do uba.
Interpolações: const lin bez sine quad cubic quart quint expo circ back bounce elastic.

## NLA para export
1. Ação criada e nomeada.
2. Empurrar para a tira NLA: `ubop nla.action_pushdown` (UB_JANELA=1).
3. Tira em repetir para ciclos.
4. Uma tira ativa para o export.
5. Escala 1,0; sem remapeamento de tempo, salvo intenção.
Validação automática de NLA/ações antes do export: LACUNA (ver MAPA).

## Câmera
Sempre Bézier suave; evitar mudança brusca de direção; lente conforme escala do sujeito; tremor sutil: `Cam.loc: ... +ruido(forca=.02)`. Câmera e luz animam por UBA (`lente`, `energia`).

## Pronto para jogo
- [ ] decisão root motion documentada (no lugar x com root)  - [ ] emenda do loop invisível
- [ ] sem chaves de escala em ossos  - [ ] duração = máquina de estados da engine
- [ ] facial em camada de ação separada se preciso  - [ ] 30 fps (confirmar no projeto)

## Obrigatório
Referência em vídeo para locomoção; blocking em passo antes de splinar; ações com prefixo `AN_`; testar o loop; estilo igual à direção de arte.
## Proibido
Interpolação linear em movimento orgânico; escalar ossos; idle exagerado; exportar sem ação na NLA; pular a decisão de root motion.

> Comandos de outros PRs do UB (ub pesos, ub retopo, ub espalhar, ub impostor, ub-retarget, ub-motion, ubph) citados aqui só pelo nome: confira a sintaxe na skill de cada um antes de usar.

Baseada em arjun988/blender-skills (MIT), adaptada para o Ultra Blender.
