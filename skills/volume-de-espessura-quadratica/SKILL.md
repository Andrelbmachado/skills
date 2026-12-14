---
name: volume-de-espessura-quadratica
description: Recriar o volume fechado de uma peça inflada ou acolchoada com profundidades métricas de várias direções, mesmo quando falta uma vista do verso.
---

# Volume fechado a partir da espessura

Em `cloth_internal_air_pressure`, a caixa do dossiê acertou a posição mas deixou os cantos retos e o travesseiro alto demais. Obteve IoU de 0,565 na câmera e 0,593 na órbita. A planta mostra nove depressões e as elevações revelam a curvatura inferior. Há dois pontos da peça para cada vertical interior no referencial da costura. Isso permite representar as duas faces pelas raízes de uma única equação.

1. Converta as profundidades de todas as vistas em metros. Use o centro de cada pixel e descarte o fundo antes de converter. Os vetores `right_yup`, `up_yup` e `forward_yup` do dossiê levam as amostras ao mesmo espaço.
2. Localize no topo os mínimos de altura de cada fileira. Meça a direção das fileiras em 3D e ortonormalize os eixos. Transforme o conjunto de amostras para esse sistema local. Normalize X e Z pelo intervalo entre depressões.
3. Ajuste o campo `F(x,y,z) = y² − A(x,z)y − B(x,z)`. Para cada amostra, a equação `A y + B = y²` é linear nos coeficientes das funções A e B. Use um polinômio suave para A e uma grade de B-splines cúbicas para B. Penalize as segundas diferenças dos controles do spline. Só espelhe B quando as elevações confirmarem a simetria. Mesmo assim, preserve a assimetria de A para reproduzir a inclinação e a torção.
4. Verifique os dois lados. A altura média é A/2 e a espessura é a raiz de `A² + 4B`. No limite externo o discriminante se anula e a superfície fecha. Verifique que ele fica negativo além da borda e positivo nos pontos de costura interiores que ainda têm espessura. Se um raio cruza mais de duas faces, divida a peça em trechos antes do ajuste.
5. Extraia o nível zero com `ctx.org.sdf` e confira a topologia da malha. No travesseiro cada aresta pertence a duas faces e a característica de Euler vale 2. Meça novamente os dois passes e a foto, inclusive depois de reduzir a resolução de extração.

Em `bd/`, execute `python3 tools/ab10_pillow.py` para imprimir o quaternion e os coeficientes usados em `scenes/cloth_internal_air_pressure.js`. O script precisa de NumPy, SciPy e Pillow. A forma descreve o instante do dossiê. Para animar mudanças de pressão, seria necessário simular o tecido ou ajustar amostras adicionais.
