---
name: eixo-medial-e-relevo
description: Reconstruir gotas volumétricas e grades de água animáveis a partir de vistas ortográficas de profundidade e normal do dossiê.
---

# Eixo medial das gotas e relevo da água

Use após o inventário e a medição dos volumes de referência. Em Ripple Dreams, uma caixa que engloba todas as gotas cobre quase todo o tanque. Cada grupo de gotas precisa de um sólido próprio.

1. Reprojete as seis profundidades ortográficas em metros conforme `perfis-com-profundidade`. Para os vetores normais use as colunas `right_yup`, `up_yup` e o **negativo** de `forward_yup`. No dossiê, o canal azul da normal aponta para o observador. Calcule a escala pela razão entre `ortho_scale_m` e a resolução para evitar erro acumulado no contorno.
2. Agrupe as amostras 3D por proximidade. Em cada componente, para cada ponto p com normal n, procure por bisseção o maior r tal que a distância de p − rn até a superfície ainda seja aproximadamente r. Acima desse limite outra parte da superfície entra na esfera. O conjunto de centros candidatos aproxima o eixo medial.
3. Selecione primeiro a esfera que melhor cobre as amostras em posição e orientação. Calcule o ganho das seguintes só nas amostras ainda mal ajustadas. Pare quando o ganho ficar abaixo de poucas amostras. Armazene centro e raio de cada bola e monte o volume com esferas inteiras. Confira a perda de área causada pela tesselação e o tempo de quadro em software.
4. Se a malha for uma grade deslocada, obtenha suas dimensões pelo número de vértices e de faces. Cada profundidade na planta interpola três alturas vizinhas. Resolva o sistema esparso por mínimos quadrados e valide o erro nas duas diagonais possíveis. No exemplo de 6.561 vértices e 12.800 triângulos, a diagonal da grade de `ctx.geo.grid` corresponde à do dossiê. As alturas do quadro fixado permitem separar a parcela do ruído da parcela calculável pelos nós de proximidade.
5. Confira os itens que têm pixels no dossiê e área zero nos passes de identificação. Em arquivos antigos, o passe pode omitir instâncias de Point Instance. Preserve as instâncias na cena, inclusive durante as medições, e registre os dois totais.

Em `bd/`, execute `python3 tools/ab8_ripple.py > /tmp/pond.json` para gerar as alturas, esferas e poses usadas em `scenes/ripple_dreams_geometry-nodes_demo.js`. O script requer NumPy, SciPy e Pillow.
