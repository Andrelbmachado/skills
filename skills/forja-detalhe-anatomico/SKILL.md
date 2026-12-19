---
name: forja-detalhe-anatomico
description: Use ao refinar detalhe anatômico de um corpo humano gerado por código (unhas, dedos, poros, olho, pelos) e conferir no render Cycles; mede antes de mexer no visual e depura atributos por emissão.
---
# Detalhe anatômico por código (lições das rodadas 6–7 da Forja)

## Ordem de trabalho
1. **Medir a forma antes do material.** Ex.: "unha no meio do dedo" era geometria (10–25 mm de pele além da borda livre), não shader. Meça com trimesh (distância da borda livre à ponta, folga entre dedos) e só depois renderize.
2. **Cada parte segue a pele real, não o rig paramétrico.** Quando há pele aprendida (dados) e anatomia paramétrica por cima, alinhe a parte à linha central medida na pele (seção do dedo a cada 1,5 mm por bissecção) e leve o resultado de volta ao espaço paramétrico pelo rig inverso, para que leito, lúnula e área sem pelo acompanhem.
3. **Dedos grudados:** ache a fenda pelo ponto de sela do SDF entre eixos vizinhos (amostras a cada 1 mm, 3 alturas) e corte um sulco estreito (meia largura ~0,75 mm, união suave 2 mm).
4. **Atributo antes da beleza.** Para todo atributo que o shader usa (opacidade, lúnula, borda livre, cutícula), faça primeiro um render rápido (8 amostras, 960x540, ~40 s) emitindo o atributo como cor. Só depois o render de 96 amostras (~17 min na CPU).
5. **Micro-detalhe no shader, por coordenada do objeto** (poros Voronoi F1 + rede de sulcos por distância à aresta, bump de ~60 µm): não depende da resolução do mapa. Confira numa câmera macro própria: com profundidade de campo e SSS os poros somem no close do olho.

## Armadilhas já pagas
- Direção da unha: "faixas soltas da pele" não indicam a borda livre, porque o bolso da raiz também fica solto. Teste certo: 6 mm além de cada ponta, 3 mm para dentro do dedo; além da raiz ainda é dedo (distância com sinal < 0), além da borda livre é ar.
- Eponíquio = primeira faixa (a partir da raiz) em que o **máximo** da distância com sinal passa de 0 (a face externa sai da pele). Percentil dos pontos "dentro" cai perto da ponta, porque a face de baixo fica dentro do leito em todo o comprimento.
- Unha inteira leitosa = raiz/lúnula detectadas no lado errado (opacidade alta em quase toda a lâmina).
- SeparateColor não tem saída Alpha: use a saída Alpha do nó Attribute.
- Córnea de vidro escurece a esclera no Cycles; Fresnel da face interna deixa a periferia preta (multiplique por 1 − Backfacing).
- O contêiner da nuvem mata processos em segundo plano no fim do turno: fila retomável que pula a câmera pronta e acompanhamento no próprio turno (sleep ≤ 10 min). Nunca dois Blenders juntos.

## Pelos
Um gerador só para cílios, sobrancelha, barba, cabelo e corpo, com receita JSON: grupos (densidade, crescimento), comprimentos em mm e pinceladas 3D de weight painting (centro, raio, dureza, grupo). Densidade < 1 pula folículos; > 1 engrossa (mais terminais).
