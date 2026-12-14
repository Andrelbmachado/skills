---
name: instancias-em-curva
description: Reconstruir esferas instanciadas ao longo de uma curva procedural com rampa de raio, distinguindo o avanço do nó Mesh Line da fase usada para separar materiais.
---

# Instâncias em curva

Use após `recriar-cena-por-item` e `nos-procedurais` quando o dump trouxer as operações de Attribute Math mas omitir os nomes dos atributos e os controles da Color Ramp.

## Recuperar a curva e a fase

1. Confira as frequências no modificador. Para testar a ordem de seno e cosseno, recupere pontos 3D das vistas ortográficas com `perfis-com-profundidade`. A normal da vista codifica os eixos direita, cima e **menos** a direção de avanço. Remapeie RGB para o intervalo de −1 a 1 e converta a normal para o mundo.
2. Nos maiores glóbulos, o centro é aproximadamente o ponto de superfície menos a normal vezes o raio máximo. Compare a distância desses centros às curvas candidatas com uma árvore de vizinhos próximos. Em Sine Tadpoles, a melhor sequência em eixos Blender foi `cos(2a), sin(1,5a), cos(1,01a)`. O erro mediano ficou abaixo de 3 mm com o raio inicial de 67 mm.
3. Para conferir o raio de cada trecho, projete a diferença entre a amostra e o centro candidato na normal. Rejeite valores com grande componente perpendicular. Agrupe os raios por fase para localizar o corte e o declive da rampa.
4. Refaça Mesh Line no Blender 2.93 com soma acumulada em precisão simples. Em JavaScript, use `a = Math.fround(a + passo)` com passo também arredondado. Com 10.000 pontos entre 1,68 e 101,68, o último ponto chega a aproximadamente 101,6869. A multiplicação direta pelo índice muda quais esferas caem de cada lado do módulo.
5. Use as contagens de triângulos por material para conferir a seleção após o corte. Aqui, 939.840 triângulos dourados divididos por 960 triângulos por esfera dão 979 esferas com o material das cabeças. O limiar da comparação é 1,2 e o ganho da rampa é 1,4. Uma rampa linear de 1 a 0 até a fase 0,3346 reproduz a seleção com `(a + início) % 0.5`. Os demais quadros servem para conferir a direção e a velocidade.

## Reduzir o custo sem perder a forma oculta

- Entre duas esferas de raios `r` e `s` separadas por `d`, se `|r − s| < d < r + s`, o círculo de interseção está a `x = (d² + r² − s²)/(2d)` do primeiro centro no eixo que liga os centros. O raio do círculo vale `√(r² − x²)`.
- Remova apenas as duas calotas internas. Construa o mesmo anel de cada lado e duplique as normais para preservar o relevo de cada esfera. Transporte a base entre os anéis vizinhos e mantenha a posição de cada vértice sobre a esfera correspondente.
- Quando as esferas estão separadas ou uma contém a outra, desenhe as superfícies completas. Em curvas fechadas, pule o corte se o ângulo entre os eixos superar o intervalo angular disponível entre os dois anéis.
- Reúna os trechos em uma malha com uma coordenada de material constante por esfera. A triangulação independe da câmera. Compare os dois passes de ID, inclusive nos vãos entre as pontas.
