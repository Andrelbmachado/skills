---
name: metodo-astra-para-opus
description: Use antes de recriar ou reparar uma cena de demo do Blender com o Opus; resume o que o GPT-6.3 Astra faz de diferente (R8–R14: 44/48 GO contra 15/48) e transforma em passos obrigatórios.
---
# Método do Astra, para o Opus

Comparação das rodadas 8 a 14 (mesma base, mesmo brief, medição no Dell). O Astra aprovou 44 de 48 cenas em ~30 min por rodada. O Opus aprovou 15, em 80 a 180 min. As diferenças abaixo saíram dos commits das duas branches de cada rodada (ab13-*, ab14-*). Aplique todas, nesta ordem.

## 1. As duas vistas são dados de entrada, não só prova
O Astra lê `idpass_f<Q>.png` **e** `idpass_o20_f<Q>.png` (+ `orbit20.json`) e ajusta a geometria às duas ao mesmo tempo, como estéreo: cada item precisa cair dentro da silhueta nas duas câmeras (ex.: `tools/ab14_41.py`, `ab14_43.py`). O Opus construía só pelos raios da câmera ("lajes no espaço da câmera") e usava a vista girada só para medir. Resultado: câmera 151/151 e vista girada 27/134 (splash 4.0).
- Monte as duas projeções (lente, sensor, proporção, pivô = olho + eixo·dist do `orbit20.json`) e confira que as caixas projetadas batem com os dois ID passes em < 1 px antes de modelar.
- Para cada item: profundidade inicial pelo dossiê (seis vistas ortográficas), depois corte e preencha o volume até satisfazer as duas silhuetas. Um ponto só vale se for consistente nas duas câmeras ou estiver oculto por outro item numa delas.

## 2. Um gerador por cena, não um template
O Astra escreve um gerador offline por cena (`tools/abN_<cena>.py`, com núcleo em C++17 quando o laço é pesado) que reconstrói a malha e grava os dados no `scenes/<id>.js` (milhares de linhas de dados). O Opus reaproveitava um `cena_template.js` de 145 linhas para todas as cenas. Detalhe vem do gerador: rodas com raios ajustados por consenso, trepadeiras por paralaxe, estofados por contato. Antes de codar, classifique cada grupo de itens pelo tipo físico (rígido, fino/fio, folhagem instanciada, tecido, volume) e escolha a técnica pela tabela do `ultra-skill-manager`.

## 3. Restrição de oclusão em todo passo
Profundidade nunca é interpolada atravessando outro objeto: use a distância assinada à silhueta e a folga atrás do oclusor (`secoes-com-oclusores`, `casco-por-oclusao`). Itens parcialmente cobertos não podem ser recortados às cegas.

## 4. Aparência por material, não cor média
Emissão com a cor mediana do item passa no gate de forma, mas deixa o SSIM em 0,5–0,6. O Astra usa o material do `scene.json` (cor base, rugosidade, texturas, luz do mundo) e chega a 0,70–0,99. Texturas e HDRIs que faltarem: pacote Poly Haven CC0 em `bd/assets/polyhaven` (branch assets-polyhaven).

## 5. Tempo
Meça cedo e por tipo de falha (`falhas` no resultado). Não gaste a primeira hora num pipeline genérico: entregue a primeira cena completa em 20 min e repita o padrão.

## Código do Astra para reaproveitar (já em `bd/tools/`)
Leia o gerador mais parecido antes de escrever o seu; copie as funções de projeção, estéreo e oclusão em vez de reinventar.
- Projeção nas duas câmeras + ajuste por item: `ab14_41.py` (interior, 44 itens), `ab14_43.py` (vila com folhagem), `ab13_52_stereo.cpp` (estéreo em C++).
- Cena grande com muitos grupos e oclusores: `ab14_40.py` (+ `_bike`, `_paving`, `_vines`), `ab12_elephant.py/.cpp` (136 itens), `ab12_flat.py` (arquitetura).
- Orgânicos e pelos: `ab11_tiger.py`, `ab11_comb.py`, `ab11_styles.py` (cabelos), `ab12_tree.py/.cpp`, `ab11_forest.py/.cpp`.
- Volumes, névoa e água: `ab12_temple.py/.cpp`, `ab14_33.py` (arquipélago), `ab13_51.py`.
- Grease Pencil: `ab10_bike_ids.py`, `ab13_42.py`.

## Limites desta comparação
A vista girada está na base e o Astra a usa como entrada, então ela deixou de ser uma prova cega. As próximas rodadas medem também uma terceira vista guardada fora do repo. Forma 3D de verdade passa nela; forma ajustada só a duas vistas pode não passar.
