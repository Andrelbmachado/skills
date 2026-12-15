---
name: splats-por-paralaxe
description: Aproximar um palco e uma nuvem animada quando o dump contém os nós de splatting e a trajetória da câmera, mas omite os pontos e seus atributos.
---

# Splats por paralaxe

Use depois de `recriar-cena-por-item` e `nos-procedurais`. Em `4D_Gaussian_Splatting-Nunchucks_and_cat`, o dossiê tem zero vértices únicos e seis vistas vazias. A caixa de 188 m envolve a câmera. O proxy e o cenário completo ocupam o quadro inteiro em ambos os passes. Nesse caso, a IoU verifica apenas a cobertura. Confira a estrutura e a pose também no render de cor.

1. Avalie as F-curves de localização, rotação e lente para as exposições disponíveis. Converta para Y-up. Verifique a pose no quadro de controle contra `scene.json` e compense o deslocamento entre canais locais e pose mundial. A diferença de altura em `KeyCameara` é de −0,697 m. A câmera usa o sensor vertical de 24 mm.
2. Escolha pontos estáticos identificáveis entre quadros. Para cada um, encontre o ponto 3D que minimiza a soma dos quadrados das distâncias às retas de observação. Com origem O, direção unitária d e matriz P = I − d dᵀ, empilhe os sistemas P X = P O e resolva por mínimos quadrados. Verifique os resíduos em pixels nas imagens originais. Em `bd/`, execute `python3 tools/ab12_splat.py` para conferir o pilar e o refletor do galpão.
3. Para partes móveis, comece com quadros próximos em que a velocidade seja menor. Ajuste as articulações em metros, usando a posição triangulada como estimativa inicial e a extensão dos membros para resolver profundidades ambíguas. Modele inclusive os lados ocultos. A posição de uma junta pode mudar bastante entre dois renders.
4. Forme roupas com séries de anéis em torno dos ossos. Verifique a ordem dos eixos locais com o produto vetorial. Ao calcular as normais depois do relevo, um referencial invertido troca luz e sombra. Compare também as poses dos quadros vizinhos.
5. A partir da posição, normal e tangentes de cada região sorteie grãos orientados no mundo. Interpole a cor difusa e os brilhos sobre o volume opaco e use outro material com `blend=true` para os grãos, com opacidade proporcional a exp(−k · (u² + v²)). Use uma semente determinística. Mantenha o mesmo conjunto de sólidos e grãos nos dois passes.
6. Se os atributos da nuvem 4D estiverem ausentes, registre quais propriedades tiveram de ser estimadas, quais quadros ancoram a pose e que a animação é aproximada. Meça o tempo em série, com o adaptador e a resolução anotados.
