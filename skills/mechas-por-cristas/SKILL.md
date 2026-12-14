---
name: mechas-por-cristas
description: Inferir guias tridimensionais de pelagem a partir das cristas e dos sulcos no render quando o dossiê só triangula o suporte das curvas.
---

# Mechas por cristas

Use depois de `recriar-cena-por-item` e `nos-procedurais`. Em `hair_nodes-animal_fur_examples`, confira `unmeshable_units` em `item.json`. A máscara do dossiê inclui o pelo, mas a profundidade ortográfica mede a pele. A caixa do grupo e a caixa do objeto de suporte permitem limitar o comprimento e a altura das mechas. Confira as coleções no ID pass. Das quatro pelagens do inventário, só Highland Cattle aparece.

## Orientação e agrupamento

1. Separe escalas de agrupamento. Comece por mechas largas e use as mais finas nas regiões com contraste residual. Em cada escala, calcule as derivadas horizontais e verticais da luminância pelo operador de Sobel. Suavize os produtos das derivadas para construir o tensor de estrutura.
2. A normal de uma crista forma ângulo `a = atan2(2 Jxy, Jxx - Jyy) / 2`. A tangente no plano da imagem é `(-sin a, cos a)`. Resolva o sinal a favor do penteado observado. Ao estimar a curvatura por diferenças centrais, interpole seno e cosseno de `2a`. O ângulo da fibra repete a cada meia volta.
3. Procure extremos na perpendicular, refine o centro por parábola e teste um arco curto com a curvatura local. Favoreça mechas com resposta consistente ao longo do arco. Elimine duplicatas vizinhas dentro da mesma escala. Para cada mecha, estime uma classe de pigmento e sombra em uma paleta comum.
4. Converta o arco para o espaço do objeto com a lente e a pose do dump. Em uma pele arqueada, alterne o cálculo de profundidade e o da posição de mundo até estabilizarem. Meça o perfil da pele no dossiê. Distribua a distância das pontas à pele entre as camadas de acordo com a caixa do grupo. Essa distribuição é uma hipótese quando as curvas estão ausentes.
5. Construa as raízes sobre a própria pele. Ligue cada raiz ao arco por uma haste e faça uma varredura com seção variável, torção e ponta de largura zero. Complete o subpelo em toda a extensão do suporte. A orientação das seções é local à pele e permanece fixa quando o observador se desloca.

## Verificação

Use `python3 tools/ab9_fur.py` em `bd/` para gerar os parâmetros das guias da Highland Cattle. O JavaScript constrói a geometria em coordenadas de mundo. A textura dos fios pode ser calculada com UV transversal e distância ao longo da mecha.

Em enquadramento fechado, o pelo preenche quase todo o quadro nas duas vistas. Mesmo um paralelepípedo pode passar nos dois testes de ID. Confira também os perfis laterais, a continuidade das raízes, os reflexos e o SSIM. Um prisma completo por mecha aumenta o custo de rasterização no Chromium por software. Para pontas finas, use fitas torcidas 3D e compartilhe os dois vértices das seções internas entre trechos consecutivos. Meça o tempo em série.
