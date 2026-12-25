---
name: metabodygen
description: Use para criar ou corrigir rosto, cabeça ou corpo 3D a partir de foto no Ultra Blender (MetaBody), quando o formato não bate com a imagem ou ao pedir "MetaBodyGen".
---

# MetaBodyGen: o 3D no formato da foto

Entrada: foto de uma pessoa. Saída: rosto, cabeça ou corpo 3D no mesmo formato, com nariz, boca, olhos e medidas ainda editáveis.

Ideia central (do André): **guardar a silhueta da foto e modelar o 3D até caber nela**. A silhueta vira uma camada separada, o **molde**. Os controles e os presets ficam por baixo dela e continuam funcionando.

## Regras
- Rosto de referência só de pessoa gerada por IA ou da própria pessoa que pediu e autorizou. Nunca copiar o rosto de alguém identificável sem autorização.
- Não usar malha, textura ou medida do MetaHuman, nem SMPL/SMPL-X. Base livre: GNM Head v4 (Apache 2.0), ICT-FaceKit Light (MIT), Human Base Meshes (CC0).
- Modelo sempre com roupa esportiva ou vestido.
- Quem faz não dá nota. A nota é de um avaliador sem contexto, com a posição das imagens sorteada.
- Trabalho pesado no AndrePC, com a trava `C:\GPU\EM_USO.txt`. Nada salvo no Mac.

## Onde está
| Peça | Lugar no repo Ultra-Blender |
|---|---|
| Versão nativa: `ubpessoa` (Rust, cerca de 1 s por cabeça) | `ultra/pessoa`; o comando `molde` está no PR 110 até ser juntado |
| Protótipo em Python e gabarito | branch `testes`, `1.11/2026-12-25-1300-metabodygen/codigo` |
| Como MetaHuman, FaceBuilder, Headshot, FaceGen e Wrap fazem | mesma pasta, `pesquisa/` |

Se o `molde` já estiver no branch `ultra`, use só a versão nativa.

## 1. Escolher o que gerar
| Pedido | Fotos | Passos |
|---|---|---|
| só o formato do rosto | frente | 2, 4, 5, 7 |
| cabeça completa | frente e perfil; dois 45 graus ajudam | 2 a 7 |
| corpo inteiro (passou no teste sintético; falta foto real, 25/12/2026) | corpo de frente e de perfil, braços afastados 30 graus, roupa justa | 2 a 7, com o molde também no corpo |

Com uma foto só de frente, o perfil (nariz, queixo, nuca) é estimado. Diga isso ao entregar.

A foto precisa de fundo liso, rosto neutro, boca fechada, cabelo preso ou curto e lente longa (85 mm ou mais). Sem isso, gere ou peça outra: foto ruim estraga todos os passos seguintes.

## 2. Analisar a imagem
1. Câmera da foto: posição, direção, lente e deslocamento. Tudo depois é medido por essa câmera.
2. Forma base: pontos do rosto e ajuste do GNM. Daqui saem os controles.
3. Silhueta, uma máscara com quatro classes: fundo, pele, cabelo, roupa.
   - Fundo: distância ao fundo liso ajustado por polinômio. GrabCut comeu cabelo escuro.
   - Cabelo e pele: aprender as duas cores **na própria pessoa** (3 grupos de cor para cada) e cortar no meio. Limite fixo de cor falha em pele escura e em cabelo ruivo ou loiro.
   - Barba não é cabelo: só vale o que se liga ao topo da cabeça.
   - Rabo de cavalo ao lado do pescoço não é pescoço: tirar da silhueta.
4. Guardar silhueta e câmera junto da pessoa. É o molde original e serve para conferir depois.

**Confira a máscara com os olhos antes de seguir.**

## 3. Montar cabeça e corpo
Cole a cabeça medida no corpo guardando, em cada vértice, o índice da cabeça original. A emenda é onde o formato se perde: no nosso caso subia o queixo de 3 a 8 mm e engordava o pescoço. **Meça sempre a malha final contra a foto, nunca só o ajuste.**

## 4. Moldar
```sh
ubpessoa molde cabeca.obj camada.npy \
  --vista frente_cam.json frente_masc.png --vista perfil_cam.json perfil_masc.png \
  --presos presos.txt --contorno contorno.txt --malha-saida moldada.obj
ubpessoa malha pessoa.toml saida.obj --molde camada.npy
```
- Ordem: passo grosso (ombro, largura do pescoço, membros) e depois o fino. Um passo só torce ombro e braço.
- **Presos**: olhos, nariz e boca. O contorno não pode puxá-los.
- **Alvo por dentro**: queixo e mandíbula, que de frente ficam na frente do pescoço, seguem a cabeça medida.
- **Linha da mandíbula**: a silhueta de fora não vê essa borda, e a cabeça medida pode estar até 2 mm para dentro da foto. Ache a borda na foto (maior mudança de cor ao longo da normal, com programação dinâmica para a linha sair contínua) e na malha (o MAIOR degrau de profundidade entre queixo e pescoço; parar no primeiro salto deixa a linha 0,7 mm para dentro, porque o queixo é redondo), e leve uma até a outra (`jaw.py`). Se a malha pegar o contorno do pescoço no lugar do queixo, o salto de profundidade resolve.
- **Fora do contorno**: cabelo. A silhueta do cabelo molda o cabelo, não o crânio.
- Campo suave no espaço, para pele, olhos e dentes andarem juntos.
- Orelha com peso baixo, senão fica pontuda.

## 5. Conferir os controles
Some 6 mm e tire 6 mm da largura do nariz; faça o mesmo com 8 mm na boca, por cima do molde. O delta tem de ser o mesmo com e sem molde, mandíbula e pescoço não mexem, e o nariz não mexe quando se muda a boca.

## 6. Cabelo e pele
- Linha do cabelo: a borda da máscara levada para o couro cabeludo e descida uns 5 mm. A raiz é rala, e a cor só vira cabelo acima da linha real; sem isso a testa sai alta.
- Se as ondas do cabelo entram depois do molde, confira o contorno outra vez depois delas.
- Volume: esticar as mechas até o contorno externo do cabelo na foto. Limite 1,25 a 1,5; acima disso fica espetado.
- Fio solto (penugem): cortar logo depois do contorno, senão vira halo.
- Barba: tire os fios com raiz virada para baixo do queixo. A câmera não vê a pele deles, e a sombra vira uma faixa preta no contorno.
- Barba: densidade lida da foto, vértice por vértice, usando o menor valor entre os dois lados do rosto. Sombra escurece um lado só; barba escurece os dois.
- Luz antes da cor: renderize um grupo de luz por vez, pequeno e linear, e ache os pesos por mínimos quadrados contra a pele da foto (`luz_foto.py`). Depois, o que sobra em baixa frequência é cor da pele (`resid.py`). Na M4 e no H4 a claridade de todas as regiões do rosto ficou entre 91% e 111% da foto. Com luz fixa, o lado errado do rosto ficava até 2,5 vezes mais claro.
- Fio da linha do cabelo preso: nasce fino e sai deitado para o lado. Em pé e paralelo parece escova (`beira2.py`).
- Pele: projetar a foto na textura e igualar o tom só em baixa frequência, medindo no mesmo quadro da foto.
- Sobrancelha cortada ou borrada de um lado: veja a textura crua antes do preenchimento. Se a foto tem a ponta inteira, devolva o pedaço da crua, com o tom largo do lado claro (`cauda.py`).
- Lado do nariz escondido da câmera: copiar o lado iluminado, espelhado. O preenchimento automático deixa um contorno que parece sombra pintada.
- Têmpora na sombra tem cor de cabelo. Num rosto de frente, a borda de dentro do cabelo é quase igual dos dois lados; use o lado limpo como limite (sem isso cai uma mecha falsa no olho).
- Rabo de cavalo ao lado do pescoço engorda a silhueta: vale o lado limpo do pescoço.
- Pescoço e colo lisos: projetar a pele da própria foto pela câmera, como ganho sobre a cor do corpo (`pescoco.py`, `pescoco_b.py`). A sombra da foto vem junto, então serve para luz parecida com a dela.
- Cor do cabelo depois da luz: renderize só uma janela no alto da cabeça, em laço de 4 ou 5 voltas; o azul acerta o brilho, os outros canais acertam a cor (`cor_cab_g.py`). O erro caiu para menos de 4% em 11 de 12 pessoas. Cabelo cacheado engana a medida, porque o fundo aparece entre os cachos.
- Só o topo não basta: em homem de cabelo curto os lados saíam de 2 a 6 vezes mais claros que na foto. Meça topo e lado, 13 pontos para dentro do contorno (na borda o fundo vaza e engana), e escureça por altura média do fio (`cor_lado.py`).
- Fio solto fora do contorno: projete os fios de frente, ache a área cheia e troque o fio que sai de 2 a 5 mm por uma cópia do vizinho bom (`tufo.py`). A área cheia inclui o rosto: preencha entre a primeira e a última coluna, senão metade do cabelo conta como fora.
- Cabelo borrado quase sempre é imagem pequena com poucas amostras. A limpeza de ruído também apaga fio escuro: compare um recorte sem ela, com 300 amostras ou mais, antes de mexer no fio. Depois, junte mais as mechas e dê um tom a cada fio (`tom_fio.py`).
- Testa: tirar as manchas de tamanho médio e o fio de cabelo gravado na textura, mantendo o tom largo.
- Olho e cabelo: medir a cor na foto e no render, no mesmo lugar, e corrigir pela razão. Olho azul ou verde precisa disso, senão sai castanho-claro.
- Faça uma passada, meça, corrija e faça a segunda. Não ajuste cor no olho.

Protótipo em Python, na ordem: `forma1.sh p` (monta, silhueta, molde, linha do cabelo) > `le_barba.py p` > `doze.sh p` (retrato) > `iguala_cor.py p`, `iguala.py p`, `nariz.py p` e `testa.py p` > `doze.sh p` de novo.

## 7. Aceitar
Renderize com a câmera da foto e monte: foto | antes | depois. Antes de pagar avaliador, rode `mede_mapa.py` (repo UltraWeb, `troca/humano/kit`): diz, por região, quanto detalhe da foto sobrou e se a luz bate.

| Critério | Limite |
|---|---|
| contorno do rosto e do pescoço | média até 1 mm, p95 até 2,5 mm |
| linha do queixo e da mandíbula contra a foto (não contra a cabeça medida) | média até 0,6 mm |
| presos | até 0,1 mm |
| nota cega contra a versão anterior | vence nas duas ordens, nenhuma nota abaixo de 7 |

Número bom com imagem ruim é reprovado. Olhe também de perfil e a 45 graus: a silhueta de frente pode acertar com o perfil errado.

Entregue a folha de comparação, a tabela em mm e o que ainda falta.
