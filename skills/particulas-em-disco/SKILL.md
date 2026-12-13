---
name: particulas-em-disco
description: Estimar o estado de um emissor planar de partículas esféricas com centros sobrepostos, raio físico e câmera ortográfica conhecidos.
---
# Partículas em disco

Use depois de `nos-procedurais` se o nó Instance on Points tiver contagem e protótipo conhecidos, mas o dump omitir os centros.

1. Verifique o histórico. Meça o IoU entre o ID do emissor e o `ref_mask` do dossiê, além de medir um colisor rígido para controlar a pose. Em Index of Nearest esses valores são 0,4344 e 0,9924. Os estados das partículas diferem apesar da mesma posição do colisor. Preserve a referência de validação, publique as duas medições oficiais e explique a divergência.
2. Converta o raio físico para pixels com a escala ortográfica. Para esferas facetadas meça também a distância do centro às arestas. Procure máximos de correlação com um disco de centro positivo e coroa negativa. Suprima candidatos próximos e estime cada pico por uma parábola nas duas direções.
3. Procure novas partículas nas regiões descobertas. Refine os centros juntos. Em cada ponto de borda, aplique a correção só à partícula de centro mais próximo. Assim, uma vizinha parcialmente oclusa mantém o próprio centro e o raio continua sendo o valor do nó.
4. Recupere as coordenadas no plano físico conhecido. Se o grafo tiver uma rampa de cor ausente no dump, agrupe a cor mediana do núcleo das partículas, descartando a borda e limitando a contribuição especular. Calcule a luz na superfície do protótipo.
5. Complete o emissor fora do campo pelo número de instâncias e por amostragem com distância mínima. Exclua o volume do colisor. Registre a quantidade medida e a estimada. Use um sólido fechado para cada partícula e valide a mesma distribuição nas duas vistas.

Para reproduzir o quadro 120 em `bd/`, execute `python3 tools/ab6_particles.py` com NumPy, SciPy e OpenCV. O gerador substitui apenas a tabela entre os marcadores em `scenes/index_of_nearest.js`. Depois rode `python3 build.py`, os dois passes de ID e a captura de cor. A reconstrução se limita ao quadro analisado.
