---
name: tufos-em-terreno
description: Recuperar dois suportes ondulados, tufos de capim e margaridas de Point Instance com poses ausentes, preservando o enraizamento e as oclusões nas duas vistas.
---

# Tufos em terreno

Use após `recriar-cena-por-item`, `nos-procedurais` e `ajuste-de-instancias-em-duas-vistas`. No exemplo `ball-in-grass_geometry-nodes_demo` cada suporte do dossiê reúne solo e plantas. O ID pass separa as duas placas, a esfera e as duas espécies.

## Quantidade e posição

1. Subtraia o objeto emissor da quantidade de instâncias no dossiê. Com `N` plantas e `T` triângulos além dos que formam o solo, há `(T − 18N) / (626 − 18)` margaridas. A placa tem 24.389 tufos e 569 flores. A elevação tem 5.497 tufos e 135 flores.
2. Para reconstruir a superfície sob a vegetação, leia as alturas métricas na vista superior. Aplique o percentil 7 em janelas de 13 ou 21 amostras e compense o viés de inclinação pelo gradiente local. Onde a terra aflora, reforce as profundidades marrons. Estime as cotas das duas bordas retas visíveis por mínimos quadrados nas duas vistas. Confira se as depressões da superfície respeitam o limite inferior de ambas as silhuetas.
3. Detecte os miolos amarelos na planta. A mediana das profundidades fornece a posição do miolo e o plano das pétalas claras vizinhas dá a direção inicial da haste. Faça a interseção da haste com o terreno por iteração. Distribua os demais exemplares por área com semente fixa.
4. Guarde a coordenada XZ no solo e recalcule Y com as coordenadas baricêntricas da mesma triangulação do terreno. A rotação e o comprimento se aplicam ao tufo inteiro. Anime a direção preservando o comprimento e mantendo a raiz no triângulo.

## Otimizar as frestas

- No teste de cada pose, deduplique os fragmentos sobrepostos da mesma planta. A pilha de cada pixel guarda o obstáculo mais próximo de cada instância. Remover uma planta revela a próxima superfície na ordem de profundidade.
- Para classes finas, mantenha contadores de vizinhos por espécie. Na troca de pose, atualize o ganho de cobertura apenas quando a contagem muda entre zero e positivo. Some os acertos exatos nas duas câmeras e aumente o peso da classe dominante após recuperar as peças pequenas.
- Uma folha pode ser a segunda ou terceira oclusora do chão. Dê custo também às folhas ocultas em frestas com poucos obstáculos, para que a busca possa movê-las em etapas. Reavalie em WebGPU após quantizar as poses. A IoU estrita complementa o F-score de 2 px do avaliador.
- Em software, ordene os triângulos dos tufos da frente para trás e teste uma folha triangular por lâmina. Mantenha os protótipos completos, incluindo as cópias ocultas. A variação de cor pode usar um número aleatório por tufo e a luz estimada pela posição de cada vértice em uma grade alinhada ao Sol.

## Reproduzir

Em `bd/`, com Python, NumPy, SciPy, OpenCV e g++ C++17, rode `python3 tools/ab9_grass.py --output /tmp/campo.js`. Omitir `--output` atualiza a seção de dados da cena. As duas vistas participam do ajuste e não constituem uma terceira medição independente. A textura de vento e as cores da rampa são aproximações procedurais.
