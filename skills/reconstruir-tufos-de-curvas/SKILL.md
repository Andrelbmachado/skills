---
name: reconstruir-tufos-de-curvas
description: Inferir quantas hastes há em um conjunto de curvas de Geometry Nodes e ajustar seu porte em coordenadas de mundo quando a câmera não resolve a silhueta de cada uma.
---

# Reconstruir tufos de curvas

Use depois de `recriar-cena-por-item` e `nos-procedurais`. Aplique a conjuntos de curvas que usam o mesmo perfil fechado e um número fixo de amostras por haste.

## Topologia

Siga os links antes de contar. Em `instance_attribtues`, Mesh Line tem 5 pontos por folha e Curve Circle tem resolução 3. Curve to Mesh liga os anéis consecutivos e deixa as extremidades sem tampas. Para `n` pontos e `m` vértices por anel, cada folha gera `n × m` vértices e `2 × (n − 1) × m` triângulos. Aplique as duas contas ao dump. Tanto `90 / 15` quanto `144 / 24` dão seis folhas. Se os números divergirem, confira tampas, subdivisões e mudanças de resolução antes de concluir quantas instâncias existem.

## Porte e curvatura

Use como origem da haste a posição capturada antes de Realize Instances. Para cada parâmetro `t` ao longo da folha, derive a altura e o avanço lateral da rotação definida pelo grupo. No exemplo, `r` é a distância da base ao centro dividida pelo raio de distribuição. Os dois Map Range determinam a escala e a abertura angular.

```text
escala = 1 − 0,61 r
ângulo = t × Curl × (0,2 + 1,8 r)
altura = t × Height × escala × cos(ângulo)
distância radial = r × Radius + t × Height × escala × sin(ângulo)
```

Comece com parâmetros da ordem de grandeza das dimensões do objeto. Quando a semente está ausente, estime os azimutes e resolva numericamente o raio de cada haste extrema no intervalo de 0 a 1. Projete a distância radial em X e Z pelo cosseno e seno do azimute. Ajuste a haste central pelo máximo em Y. Varra todos os anéis para conferir a caixa resultante, pois em curvas muito inclinadas o ponto mais alto pode ocorrer antes da ponta. Faça o perfil afilar na proporção indicada por Spline Parameter e Set Curve Radius.

## Conferência

Compare os extremos das posições geradas com `mesh.bbox` no mesmo espaço de coordenadas. Verifique a contagem de índices e de vértices. Registre quais entradas e cores precisaram de estimativa. Muitas distribuições cabem na mesma caixa.

Em ambos os passes de IDs de `instance_attribtues`, a moita de 12 cm ocupa zero centros de pixel a cerca de 194 m da câmera. Preserve a moita no lugar correto e conte no placar apenas os itens mensuráveis. Para avaliar uma fonte luminosa muito pequena sobre o solo, use `dpdx` e `dpdy` da posição de mundo para integrar a luz em pontos vizinhos da superfície. Examine o centro da mancha na prancha e compare também o PSNR. O SSIM global pode permanecer alto mesmo se o foco de luz estiver fraco.
