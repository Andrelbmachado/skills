---
name: fragmentos-por-planos-de-suporte
description: Recriar estilhaços convexos, chanfros e grupos de fraturas quando só alguns itens têm vistas individuais no dossiê.
---

# Poliedros de uma cena de impacto

Use depois de `recriar-cena-por-item`. A implementação de referência é `tools/ab7_impact.py`. Use NumPy, SciPy, Pillow e OpenCV.

## Triagem

1. Separe os IDs que têm um dossiê individual, os que aparecem só num grupo e os que não ocupam pixels. O nome da pasta e o nome do objeto podem diferir. Use a lista `objects` de cada `item.json`.
2. Verifique o que encobre cada falha. No impacto da rodada 7, duas caixas no primeiro plano cobriram 289.992 pixels. A referência dá aos mesmos pedaços 40.676 pixels. Os objetos atrás deles só puderam ser avaliados depois de corrigir esses dois volumes.
3. Calcule o centro da caixa em coordenadas de mundo. Para recuperar as dimensões da caixa local a partir da caixa alinhada ao mundo, resolva `abs(R) @ tamanho_local = tamanho_mundo`, com R a matriz da rotação do dump. Isso se aplica quando a caixa exportada é a das oito quinas transformadas. Quando a solução for degenerada, mantenha a caixa de mundo.

## Forma e profundidade

- Para um fragmento convexo isolado, converta as profundidades das seis vistas em uma nuvem no espaço da cena. Retire um pixel da borda das máscaras para evitar saltos de profundidade. Construa o fecho convexo e simplifique-o acrescentando a cada passo o ponto de maior distância aos planos atuais. Para o impacto bastaram tolerância de 3 mm e até 55 pontos.
- Para um caco pequeno sem vista individual, interseccione a caixa orientada com o chão e os planos de suporte conhecidos. Uma reta de suporte da silhueta tem coeficientes `(a,b,c)`. Se P projeta o vetor relativo ao olho em pixels homogêneos, o meio espaço tem normal `(a,b,c) @ P` e passa pelo olho. Omita perfis com poucos pontos, especialmente quando uma das vistas mostra menos de um quarto da área da outra. Esse perfil pode ser só uma fresta entre dois objetos mais próximos. A espessura é limitada também pela caixa original e pelo solo.
- Resolva o maior raio interno por programação linear. Exija volume positivo ao intersectar os semiespaços. Se o ajuste for inviável, recue para a caixa sobre o solo. Em cacos sem cobertura alguma, use as medidas locais e registre a aproximação.
- Quando o objeto é um grupo côncavo, um fecho único apaga as fendas. Separe as faces externas por normal e continuidade, ajuste os planos em profundidade métrica, reduza os contornos e acrescente um segundo anel para o chanfro. Complete as bases internas, inclusive onde não há elevação inferior. Faça a triangulação depois de fechar cada parte.

## Validação

Cada aresta orientada deve ter sua reversa. Meça o volume assinado de cada sólido. Na captura final, mantenha o mesmo conjunto de peças e os mesmos atributos de material nas três imagens. Declare se as duas silhuetas orientaram o ajuste. Recalcule o IoU estrito mesmo nas peças avaliadas por similaridade com tolerância de dois pixels.
