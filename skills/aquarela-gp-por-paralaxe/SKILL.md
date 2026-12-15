---
name: aquarela-gp-por-paralaxe
description: Modelar suportes de pintura parcialmente transparentes em duas vistas, distinguir Grease Pencil de pigmento impresso e diagnosticar colisões de RGB com a paleta do passe de IDs.
---

# Aquarela e Grease Pencil por paralaxe

Na abertura do Blender 4.3, a geometria do primeiro plano inclui lonas curvas e planos vazados por material. A planta ortográfica descreve só a área pintada em vários desses itens. No ID pass, o suporte inteiro volta a aparecer, incluindo espaços entre as pás e as folhas. Há também traços e preenchimentos Grease Pencil que permanecem com as cores originais.

1. Faça o inventário e meça as caixas com a câmera real. Separe os pixels que coincidem com a paleta daqueles que ficam dentro da tolerância de `item_score.py`. Uma coincidência exata isolada ainda pode ser tinta. Projete os oito cantos de cada caixa nas duas vistas. Descarte pontos espúrios na reconstrução geométrica e preserve os arquivos originais na medição.
2. Recupere a largura e altura das folhas retangulares por mínimos quadrados. Se `R` contém os dois eixos do plano no mundo, as três amplitudes da caixa são `abs(R) @ [largura, altura]`. Em lonas curvas, ajuste um plano médio às profundidades ortográficas e interpole os desvios da superfície em coordenadas métricas. Extrapole a curvatura pelos vazios do material. Modele os volumes separadamente com `casco-por-oclusao`.
3. Cruze as duas silhuetas, permitindo a continuação de cada folha atrás dos vizinhos mais próximos. Preserve seu recorte de pintura como atributo do material. O passe de IDs e a cor devem usar exatamente as mesmas malhas. Mantenha os suportes transparentes do inventário mesmo onde o material não deposita pigmento.
4. Para registrar os desenhos, separe resíduos da paleta por vizinhança. Para um plano de profundidade Z e uma matriz de projeção P, a homografia do plano para a tela é formada pelas colunas 0, 1 e `P[:,3]+Z*P[:,2]`. Busque a melhor correlação local dos traços na outra vista, penalizando distâncias incompatíveis com os suportes. Ajuste uma tangente robusta por pincelada para que correspondências isoladas não produzam pontas longas na órbita.
5. Extraia as duas bordas das pinceladas, preserve furos e triangule os caminhos. Uma linha escura entre duas regiões claras pode ser pigmento impresso no próprio material. Conserve o nome do suporte nesse caso. Os desenhos GP separados levam o nome correspondente no inventário. Registre quando a atribuição por família é aproximada.
6. Para a aquarela de base, ajuste centros de pigmento em células métricas de cada objeto por mínimos quadrados regularizados. Interpole a mistura na geometria, estimando as faces não observadas pelos tons locais. Ao reduzir as malhas, inclua cor e cobertura como atributos do simplificador. Preserve os bordos das linhas finas. Confira o custo no navegador após a redução.

## Verificação

Em `bd/`, `python3 tools/ab14_43.py --inventario` produz `shots/blender-4.3-splash/inventario.json`. Use `--proxy` para substituir a geometria pelas caixas e rode sem argumentos para voltar à montagem completa. Depois de `python3 build.py`, capture as duas vistas com `tools/shot.mjs` e use `tools/item_score.py` sobre os dois pares de PNG. Confira também a imagem e o tempo com `tools/score.py`.

A tolerância RGB pode atribuir pixels de tinta a controles sem malha. No quadro 121, o passe frontal contém 1.075 pixels aceitos como Camera_rotation_pivot e 1.748 como texture_control. Ambos são Empty. O limite do F-score de uma peça fina com `m` pixels na referência, dos quais `a` ficam dentro da caixa projetada com dois pixels de margem, é `2*a/(m+a)`. Documente o conflito e mantenha a pontuação oficial. Criar pontos de geometria sem relação com a peça altera o significado da cena.
