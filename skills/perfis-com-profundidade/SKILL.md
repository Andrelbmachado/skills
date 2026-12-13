---
name: perfis-com-profundidade
description: Recriar um quadro fixo com oclusões, plantas, peças finas ou conjuntos ortográficos, combinando contornos com as profundidades métricas do dossiê.
---
# Perfis com profundidade

Use depois de mapear poses, materiais, modificadores e áreas, comparar as caixas do dump e verificar a câmera. O método recupera superfícies visíveis de um enquadramento. Para orbitar a câmera ou animar uma articulação, complete também as faces ocultas e confira outras vistas.

## Construção

1. **Separe posição e perfil.** Projete as oito quinas da caixa em Y-up. No quadro ortográfico use o centro da caixa como origem e multiplique as distâncias na imagem por `ortho_scale / largura`. Na perspectiva, trabalhe com o raio `F + R*(x-cx)/f + U*(cy-y)/f`, onde `f = altura / (2*tan(fov_y/2))`. Ele tem componente frontal unitária. Normalizá-lo mudaria o significado da profundidade.
2. **Recupere as superfícies.** Leia cada PNG de profundidade em 16 bits. Zero é vazio. Confira no `item.json` a orientação e os planos de corte. Para cada raio, procure o primeiro ponto dentro da caixa e atrás das faces das vistas disponíveis. Exclua as caixas de outros objetos do conjunto quando forem fontes de oclusão. Use uma grade esparsa e interpole só as amostras válidas. Nos vãos sem apoio, recorra à caixa ou à forma analítica.
3. **Preserve os furos.** Interpole a borda no nível 0,5 entre os centros e inclua uma margem vazia antes de extrair contornos. Uma ilha e um furo podem ter a mesma área. Só a ilha externa vira ponta de tufo. Subdivida as faixas onde muda o par de arestas e use a regra par-ímpar. Dê profundidade, relevo e material no espaço da peça. Use a mesma geometria na captura normal e no passe de IDs.
4. **Confira as instâncias.** Índice zero também aparece em folhagens, ramos e musgo. Localize-os pela máscara do grupo no dossiê e pela foto. Dê espessura à cobertura e mantenha os tufos à frente do suporte. Na árvore, a base cobriu 3.915 pixels de Tree_Moss. Restringir a distância ao suporte e manter os furos elevou o IoU estrito de 0,809 para 0,996.
5. **Meça.** Conte os IDs que ocupam cada perda antes do próximo ajuste. O placar estrito usa a interseção e a união integrais, inclusive nas peças finas. Refaça os dois passes com a mesma revisão. Compare também o tempo do quadro estabilizado. Um passe de IDs rápido não estima o custo do desfoque, das sombras e da luz.

## Reproduzir a rodada 4

Em `bd/`, os dois primeiros comandos reconstroem dados de autoria do splash ou da árvore. As cenas carregam os próprios dados em JS. As dependências de autoria são Pillow, NumPy, SciPy, scikit-image e OpenCV.

```bash
id=tree_leaves_moss_geo-nodes-demo
t=4.125
quadro=100
python3 tools/ab4_profiles.py --id "$id" --out /tmp/perfis.json
python3 tools/ab4_depth.py --id "$id" --out /tmp/profundidades.json
python3 build.py
export BD_SWIFTSHADER=1
node tools/shot.mjs "$id" "$t" --idpass 1
python3 tools/item_score.py --id "$id" --ref "ref/$id/idpass_f$quadro.png" --web "shots/$id/id_t$t.png"
node tools/shot.mjs "$id" "$t"
python3 tools/score.py --id "$id"
python3 tools/ab4_score.py --id "$id"
```

O modo SwiftShader é para Chromium de software. Confira `renderer` em `shot.json`. Para o Dell, remova a variável `BD_SWIFTSHADER`, configure `BD_BROWSER` para o navegador com WebGPU e registre a nova medição em `progress.md`.

## Limite (auditoria de 13/12)
O método reconstrói só as superfícies vistas pela câmera. Numa vista girada 20° o splash caiu de 147/147 para 16/134. Se a cena precisar de outras vistas, complete as faces ocultas e passe também no gate da vista girada (`ORBIT_DEG`/`--orbit`).
