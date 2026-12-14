---
name: secoes-por-tangencia
description: Recuperar um sólido bilateral quando só há caixa e duas silhuetas em perspectiva, sem profundidades ortográficas. Use para bustos, manequins e peças de revolução assimétricas no plano sagital.
---

# Seções por tangência

Em `vdm_brush_demo`, o perfil da nuca aparece na órbita, mas quase se confunde com a testa na câmera. O dump traz a caixa da malha de controle, com Multires em nível 4 no render. As medidas desse volume servem de estimativas iniciais.

1. Passe a posição e o quaternion do dump a `ctx.cam`. Para sensor AUTO e formato original quadrado, o campo do dump coincide com o campo horizontal. Em paisagem, calcule `2*atan(tan(fov_y/2)*altura/largura)`. Confira a caixa ou o elipsoide nas duas vistas antes de introduzir concavidades.
2. Separe o modelo em poucos volumes que se interceptam, como busto e cabeça. Para cada um, defina de baixo para cima a altura Y, o semieixo em X, a frente e o verso em Z. A coordenada do centro e o raio em Z são a média e a semidiferença dos extremos. A simetria em X completa a parte oculta. Adote medidas coerentes mesmo nas partes que não aparecem em nenhuma foto.
3. Localize transições entre pixels vizinhos de cada máscara, nos dois eixos. Não inclua o corte da borda do quadro. Amostre ambos os lados do contorno. Selecionar um ponto em cada quatro ao varrer linhas com duas transições descarta um dos lados e cria uma saliência na nuca.
4. Lance raios a partir de cada câmera pelas transições. Em cada cota `h`, use `p = olho + direção * (h - olho.y) / direção.y`. Para a elipse de raios `a,b` e centro `z`, calcule `a * (hypot(p.x/a, (p.z-z)/b) - 1)`. Num raio tangente, o mínimo entre todas as seções é zero. Um mínimo negativo revela excesso de volume. O positivo aponta falta de volume. Se os raios forem quase horizontais, troque o eixo das seções.
5. Ajuste largura, frente e verso conjuntamente por mínimos quadrados, com penalidade sobre o desvio dos parâmetros e sobre sua segunda diferença. Adense as seções por interpolação cúbica. Preserve raios positivos. Na calota, interpolar os raios ao quadrado mantém a curvatura do polo. Una os campos por mínimo suave e extraia uma única malha com `ctx.org.sdf`. Verifique que cada aresta pertence a duas faces.
6. Use o relevo local para as órbitas e pregas. Só então ajuste o material. Compare o erro por região nos dois passes após cada redução de resolução. O busto passou de 0,706 e 0,732 com elipsoide para 0,986 e 0,982 com seções e 41 mil triângulos.

O procedimento não determina o formato exato das partes ocultas nas duas vistas. Registre as hipóteses e prefira o dossiê métrico quando disponível.
