---
name: vinheta-optica-abertura
description: Reconstruir um filtro com fenda preso à câmera do Blender e medir sua transmissão em uma cena com profundidade de campo.
---

# Vinheta por recorte da pupila

Use quando o dump tiver um plano filho da câmera, material transparente com recorte e profundidade de campo. Exemplo em `scenes/erindale_still-life_geometry-nodes_demo.js`.

## Diagnóstico

1. Compare os pixels de cada cor em ambos os ID passes com as áreas de `dossier/index.json`. O material de substituição de `tools/idpass_ref.py` cobre toda a superfície da malha. Ele também desliga a profundidade de campo. Em Erindale, a vinheta cobre 518.400 pixels de cada passe, porém só 122.066 pixels da máscara do dossiê.
2. Confira o pai, a pose, a escala do plano e as ligações a partir de Material Output. Recrie os demais itens por meio do grafo, das vistas do dossiê e da referência colorida. O IoU da vinheta só valida o enquadramento do plano. Registre a limitação e os dois totais, inventário e itens medidos.
3. Para a lente AUTO, o campo angular do sensor corresponde à maior dimensão da saída. Se o dump foi medido em retrato e a captura em paisagem, use `2 * atan(tan(fov_y / 2) * altura / largura)`. Preserve posição e quaternion.

## Construção

Crie uma entidade para a pose da câmera com a inversa de `M.lookAt(eye, eye + fwd, up)`. Coloque o plano na pose mundial do dump e use `world.setParent(plano, suporte, true)` para preservar essa pose. A cada atualização, chame `ctx.applyCam()` e copie a pose ativa para o suporte. Assim o filtro acompanha qualquer movimento, inclusive a órbita. Os outros objetos permanecem no mundo.

Uma fenda entre duas retas paralelas recorta dois segmentos de um disco. Para uma pupila circular de lente fina, aproxime a projeção da pupila no filtro por outro disco. Isso é adequado para planos quase perpendiculares ao eixo óptico. Para uma inclinação forte, corrija a projeção elíptica antes da integração.

- O raio do disco em unidades locais é `R = f / (2 * N) * abs(1 - D / S) / escala`. Use a distância focal `f`, a distância do filtro `D` e a distância de foco `S` na mesma unidade, o número de abertura `N` e a escala uniforme da malha original.
- Calcule a coordenada assinada `x` perpendicular à fenda no espaço do objeto. Com plano local de lado 2, `p = 2 * (uv - 0.5)`. Confira o sinal do eixo V ao aplicar Vector Rotate.
- Seja `b` a meia largura da fenda. A fração de área além de cada borda corresponde ao segmento circular abaixo. Calcule a soma para as duas bordas. Quando `b >= R`, basta `segmento((b - abs(x)) / R)`.
- Para raio desprezível, use o próprio teste de recorte. Use composição alfa sobre a imagem linear. A mesma malha, com o nome Blender no campo `item`, participa dos três passes.

```js
function segmento(d) {
  const t = Math.max(-1, Math.min(1, d));
  return (Math.acos(t) - t * Math.sqrt(1 - t * t)) / Math.PI;
}
function opacidade(x, b, R) {
  if (R < 1e-8) return Number(Math.abs(x) > b);
  return segmento((b - x) / R) + segmento((b + x) / R);
}
```

## Verificação

Compare a opacidade média por região com a fração de pixels marcados em `dossier/Optical_Vignette/ref_mask.png`. Uma máscara amostrada com poucos raios apresenta ruído por pixel. Em Erindale, 6 colunas × 3 linhas e ângulo de 0,13439 rad deram erro absoluto médio de 0,0012 nas frações. Inverter o ângulo deu 0,064. Confira também a prancha, o SSIM e o tempo na imagem estabilizada.
