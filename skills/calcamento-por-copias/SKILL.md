---
name: calcamento-por-copias
description: Construir pedras de calçamento em prismas a partir de plantas ortográficas incompletas de um módulo repetido sobre uma rua quase plana.
---

# Calçamento por cópias

Em `blender-4.0-splash`, a planta de cada grupo mostra algumas pedras inteiras e outras cobertas por móveis ou pela bicicleta. A câmera rasante faz uma diferença de milímetros na altura da junta aparecer como uma faixa de pixels em toda a extensão da pedra.

1. Confira dimensões, número de vértices, escala e ângulos das cópias. Na praça há sete módulos com 1.700 vértices, dos quais dois giram 180 graus em torno de Y. Os dois ângulos têm cotas máximas ligeiramente diferentes. Verifique a coincidência das plantas depois de desfazer cada pose.
2. Converta a planta de cada grupo em pontos no mundo, descarte os pontos fora da caixa de cada cópia e reúna os demais no referencial comum. Use somente amostras válidas do PNG de 16 bits. Um valor zero representa ausência de dados.
3. Separe as pedras por componentes de proximidade no plano XZ. O raio de ligação precisa ultrapassar o passo da melhor planta e ficar abaixo da largura da junta. Aqui, 5,5 cm bastam para um passo de 5,01 cm. Filtre os grupos muito pequenos e avalie a convexidade das pedras antes de aproximar a borda. Uma pequena expansão comum compensa o recuo dos centros das amostras em relação ao contorno.
4. Use o quantil alto das cotas de cada bloco para estimar o topo. Desconte o abaulamento médio e considere a espessura típica nos casos em que a planta retém só a face inferior. Construa prismas fechados, com a base abaixo do solo e a face superior limitada pela caixa do módulo.
5. Ajuste a altura de cada tipo de pedra em todas as posições e nas duas vistas em conjunto. Pontue apenas os raios onde a referência mostra o módulo ou o piso. Um banco, uma roda ou uma folha à frente não fornece a altura da pedra. Na praça, a planta do piso tem desvio padrão de 2,4 mm. Mantendo os perfis comuns, permita um segundo ajuste de até 3 mm por assentamento. Descarte as pedras que ficam inteiramente enterradas.
6. Reaplique todas as poses. Conte incidências por aresta e confira a IoU estrita depois da quantização. Inspecione quais IDs aparecem nos excessos. Em Blender 4.0, o arbusto ao pé da árvore e os aros da bicicleta deixavam o calçamento aparecer através deles. Foi preciso corrigir também os objetos que o cobriam.

O procedimento está em `tools/ab14_40_paving.py`. A função `generate()` devolve os sete conjuntos com o piso em Y = 0,68 m. O ajuste usa as duas máscaras na autoria. O navegador usa os mesmos sólidos em todas as poses.
