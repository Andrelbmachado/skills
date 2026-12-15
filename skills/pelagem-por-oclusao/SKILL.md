---
name: pelagem-por-oclusao
description: Ajustar mechas densas de várias famílias sobre uma pele reconstruída quando o dossiê não contém as curvas e há dois passes de IDs calibrados.
---

# Pelagem por oclusão

Use depois de `mechas-por-cristas` e `fios-por-estereo`. No splash 5.2 há seis famílias de curvas sem malha no grupo Neck. A lista de materiais indica pelos curtos, cerdas e vibrissas. A órbita desloca o enquadramento dos olhos para a orelha e a nuca. Só uma faixa na têmpora aparece nas duas vistas.

1. Confirme as caixas em Y-up e a projeção com o sensor da câmera. Aqui o dump mede 1000 × 500 e a lente é de 250 mm. Para o quadro de 960 × 540, a distância focal em pixels é `960 * 250 / 36`. Confira as máscaras de cada família. A máscara do grupo pode incluir a cabeça inteira.
2. Reconstrua o sólido de suporte pela interseção das profundidades ortográficas. Quando duas vistas opostas medem a mesma superfície, pode haver uma abertura na base do busto. Feche a junção pelo lado interno. Na dobra entre o focinho e a bochecha, use o primeiro encontro próximo ao calcular a profundidade da raiz. Suavizar os dois lados juntos enterrou as raízes e deixou uma faixa sem pelo.
3. Some os tensores de estrutura de cada família de curvas e da luminância, quando disponível. Procure cristas longas primeiro, variando ângulo, largura e posição transversal. Ajuste um pigmento e uma inclinação de luz ao longo de cada haste. Deixe um fio continuar por baixo de outras mechas. Para isso, incremente sua camada a partir da camada mais profunda que ele cruza.
4. Estime o centro, a tangente, a largura transversal e o folículo no espaço da peça. Uma haste curta no plano tangente e uma ligação estreita até a pele permitem várias camadas sobrepostas. Quantize os centros em micrômetros. Com uma teleobjetiva, um pequeno erro na posição das bordas de duas cerdas troca o ID nos cruzamentos.
5. Mantenha uma lista ordenada de interseções por raio das duas câmeras de autoria. Na região comum, retire uma mecha por vez e estime a altura na qual ela explica melhor as duas observações. Conserve o folículo, o comprimento e a largura. Use as dimensões da pelagem para limitar a busca. Reinsira a mecha nas duas listas antes de testar a seguinte. Na leoa, os dois grupos de pelo curto atingiram IoU de 0,87 e 0,89 na órbita depois de resolver a ordem dos cruzamentos. Antes do ajuste ficavam abaixo de 0,60.
6. No JavaScript, construa as fitas a partir dos parâmetros de mundo. Agregue a luz dos folículos em células de alguns milímetros para iluminar a pele nos intervalos entre as mechas. Ordenar os tufos espacialmente e converter a cor nos vértices diminui o custo no SwiftShader. Refaça os passes de ID e confira também a IoU sem a tolerância para fios.

Em `bd/`, execute `OPENBLAS_NUM_THREADS=1 python3 tools/ab13_52.py` e depois `python3 build.py`. A autoria usa NumPy, SciPy, scikit-image, Pillow, OpenCV e g++ com C++17. O primeiro programa compila em uma pasta temporária os ajustes de guias e de paralaxe e atualiza a seção de autoria da cena. Os mapas de profundidade e a referência de cor ficam fora do runtime.
