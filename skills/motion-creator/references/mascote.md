# Criador de mascote 3D

Objetivo: um personagem 3D da marca do usuário que aparece idêntico em todo vídeo.

## 1. Briefing (5 perguntas, ou uma imagem de referência)

Se o usuário mandar uma imagem de referência, use-a no lugar das perguntas e confirme em uma frase o que entendeu. Senão, pergunte (pode ser tudo em uma mensagem):

1. Qual é a marca/negócio e o público?
2. Que sensação o personagem deve passar (amigável, esperto, sério, engraçado)?
3. Que forma base prefere (cubo, esfera, robô, bicho, objeto da marca)?
4. Cores principais da marca?
5. Algum acessório ou traço de identidade (boné, antena, óculos)?

## 2. Três opções

Gere 3 opções claramente diferentes, lado a lado, sobre fundo escuro neutro, cada uma com nome simples ("Fantasminha", "Bolinha", "Robô") e legenda "OPÇÃO 1/2/3". Diferencie em forma e cor, não só em detalhes.

Estilo visual: formas simples e arredondadas, materiais fosco/argila, olhos e boca como as principais expressões, poucos detalhes.

## 3. Ajuste por conversa

O usuário refina em linguagem natural ("olho maior", "tira o boné", "mais azul"). Aplique só o que foi pedido, mostre o resultado e repita até ele aprovar. Mantenha uma lista de decisões aprovadas.

## 4. Folha de modelo

Ao aprovar, salve:
- `mascote/model-sheet.png`: frente, lado, costas e 4 expressões (neutro, feliz, surpreso, pensando).
- `mascote/spec.md`: formas, proporções, paleta em hex, materiais, acessórios, regras de expressão.

Em todo vídeo seguinte, leia `mascote/spec.md` e reutilize exatamente os mesmos valores. A consistência é o ponto: se algo mudar entre vídeos, o mascote deixa de ser da marca.

## 5. Animação

Movimentos curtos e expressivos: respirar (escala 1–2%), piscar, inclinar a cabeça, pular no gancho. Evite andar longe; mascote funciona melhor como apresentador fixo no quadro.
