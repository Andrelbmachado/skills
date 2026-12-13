---
name: motion-creator
description: Cria vídeos de motion design verticais (Reels/TikTok/Shorts, 9:16) e posts/carrosséis em PNG a partir de um assunto, de um áudio, de um vídeo do próprio usuário falando ou só de um nicho. Inclui estúdio de estilos, mascote 3D da marca, edição de vídeo falado (corte de erros e silêncios + legenda palavra por palavra), storyboard 3D e "referência vira estilo" (analisa um vídeo que o usuário curtiu e transforma em estilo reutilizável). Use sempre que o usuário pedir vídeo com motion, animação para Instagram/TikTok/Reels, vídeo com legenda animada, mascote animado, carrossel ou post no mesmo padrão visual, storyboard de vídeo, ou mandar um link/vídeo de referência para copiar o estilo. Use mesmo que ele não diga "motion" — se quer um vídeo curto animado e bonito sem timeline, é esta skill.
---

# Motion Creator

Transforma ideias em vídeos curtos com cara de estúdio, sem timeline, keyframe ou plugin. O usuário pede; você escolhe estilo, escreve o roteiro, anima, renderiza e entrega o MP4 (e, se pedido, os PNGs de post/carrossel no mesmo visual).

Por que isso importa: o usuário quer postar com frequência sem pagar motion designer, sem aprender After Effects e sem cara de template. Então o resultado precisa ter direção de arte própria (cor, luz, corte, tipografia coerentes), não animação genérica.

## Passo 0 — Descobrir o ponto de partida

Identifique qual dos 4 modos se aplica (pergunte só se for realmente ambíguo, no máximo uma pergunta):

| Modo | O usuário entrega | Você faz |
|---|---|---|
| **Do zero** | O assunto | Escreve roteiro, define estilo, anima tudo. Pergunte o som: sem som, efeitos, áudio em alta do app, música dele ou a voz dele |
| **Só voz** | Um áudio | Transcreve com tempo por palavra e encaixa cada cena exatamente na fala |
| **Você no vídeo** | Vídeo dele falando | Corta erros e silêncios, põe legenda palavra por palavra e motion junto com ele |
| **Nem ideia** | O nicho | Propõe 3 ideias de vídeo, cada uma com gancho e estilo; ele escolhe uma e segue como "Do zero" |

Se o usuário mandar um link do YouTube/Instagram ou um vídeo de referência, vá para **Referência vira estilo** antes de tudo.

## Fluxo comum a todos os modos

1. **Estilo.** Leia `references/estilos.md` e escolha (ou proponha 2 e deixe o usuário escolher) o estilo que combina com o assunto. Cada estilo traz regras de cor, luz, corte e tipografia — siga-as; é isso que evita a cara de template. Se existir estilo salvo em `references/estilos-do-usuario/`, ele tem prioridade.
2. **Mascote (opcional).** Se o vídeo tem personagem ou o usuário pediu, leia `references/mascote.md`. O mascote precisa aparecer idêntico em todo vídeo.
3. **Roteiro.** Gancho nos primeiros 2 segundos, uma ideia por cena, fecha com chamada clara. Duração padrão 20–40 s. Mostre o roteiro curto e siga em frente, a menos que o usuário tenha pedido para aprovar antes.
4. **Produção.** Leia `references/producao.md` para a stack, resolução, render e checagem de qualidade.
5. **Entrega.** Envie o MP4 com `SendUserFile` e uma linha de contexto (estilo usado, duração). Se pediu post/carrossel, envie também os PNGs. Não recapitule os passos.

Formato padrão: vertical 1080×1920, 30 fps, MP4 H.264. Mude só se o usuário pedir (quadrado 1080×1080 para feed, 16:9 para YouTube).

## Edição de vídeo falando

Leia `references/video-falado.md`. Em resumo: transcrever com tempo por palavra, cortar silêncios longos e takes errados, aplicar 1 dos 6 tipos de legenda e adicionar motion complementar sem cobrir o rosto.

## Storyboard 3D

Quando o usuário quiser planejar um vídeo antes de produzir, ou pedir "storyboard", leia `references/storyboard.md`. Entrega uma prancha única com personagem, cenário, 8 planos, câmera, luz e metadados.

## Referência vira estilo

Quando o usuário mandar um vídeo (arquivo ou link do YouTube/Instagram) dizendo que gostou:

1. Baixe o vídeo automaticamente (yt-dlp ou o que estiver disponível), sem perguntar.
2. Extraia quadros (1 a cada ~0,5 s e nos cortes) e olhe-os de verdade.
3. Transcreva o áudio com tempo por palavra.
4. Entenda como o vídeo funciona: ritmo de cortes, tipografia, paleta, tipo de movimento, estrutura do roteiro, uso do gancho.
5. Salve como estilo novo em `references/estilos-do-usuario/<nome>.md` no mesmo formato de `references/estilos.md` (amostra, regras de cor, luz, corte, tipografia, quando usar).
6. Produza o vídeo pedido usando esse estilo, sem copiar marca, personagem ou texto do original — o que vira "estilo seu" é a linguagem visual, não o conteúdo.

Se o download falhar por rede, diga isso em uma frase e peça que o usuário anexe o arquivo.

## Posts e carrosséis

Mesmo padrão visual do vídeo, em PNG 1080×1350 (carrossel/feed) ou 1080×1920 (story). Reutilize paleta, tipografia e mascote. Primeiro slide é o gancho, último é a chamada. Máximo de ~25 palavras por slide.

## Regras de qualidade

- Texto na tela sempre legível: contraste alto, dentro da área segura (≈150 px de margem no topo e ~250 px embaixo, onde a interface do app cobre).
- Um movimento principal por cena; evite tudo mexendo ao mesmo tempo.
- Corte a cada 1,5–3 s no ritmo normal; mais rápido só no gancho.
- Depois de renderizar, extraia 3–4 quadros do MP4 e olhe-os antes de entregar (texto cortado, sobreposição, quadro vazio). Corrija e rerrenderize se achar problema.
- Escreva o conteúdo em português do Brasil, salvo pedido diferente.
