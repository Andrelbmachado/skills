# Edição de vídeo falando

Para quando o usuário envia um vídeo dele falando para a câmera (modo "Você no vídeo") ou só o áudio (modo "Só voz").

## 1. Transcrever com tempo por palavra

Verifique o que existe no ambiente (`which whisper`, `pip list | grep -i whisper`, faster-whisper) e instale se faltar (`pip install --break-system-packages faster-whisper`). Gere JSON com início e fim de cada palavra. Extraia o áudio com ffmpeg antes (`-vn -ac 1 -ar 16000`).

## 2. Cortar erros e silêncios

- Silêncio maior que ~0,4 s entre palavras: reduza para ~0,15 s.
- Repetições e recomeços ("é... quer dizer", frase dita duas vezes): fique com o último take bom da frase.
- Preencha com corte seco ou um leve zoom de 5–8% alternando entre planos para esconder o corte.
- Mostre ao usuário um resumo curto do que foi removido (quantos segundos, quantos takes). Não apague o original.

## 3. Seis tipos de legenda palavra por palavra

Pergunte qual prefere ou escolha pelo estilo do vídeo e diga qual escolheu.

1. **Karaokê**: linha de 3–5 palavras, a palavra atual muda de cor.
2. **Pop**: uma palavra por vez, grande, entra com leve escala.
3. **Caixa de destaque**: palavra atual com fundo em bloco colorido.
4. **Sublinhado**: frase inteira, sublinhado que anda palavra a palavra.
5. **Minimal**: linha pequena branca com sombra, sem animação forte.
6. **Palavra-chave**: legenda discreta, mas as palavras de impacto aparecem grandes no centro.

Regras: máximo 2 linhas, fonte grotesca pesada, contraste com contorno ou sombra, dentro da área segura (não cobrir o rosto nem a interface do app).

## 4. Motion junto com o usuário

- Recorte o usuário (ou use o vídeo inteiro) e coloque elementos de apoio nas laterais ou no fundo: números, ícones, setas, termos-chave.
- Cada elemento aparece quando a palavra correspondente é dita.
- Nunca cubra o rosto e não ponha mais de um elemento de apoio por vez.

## 5. Modo só voz

Use os tempos por palavra para dividir o roteiro em cenas; cada cena entra na palavra de abertura e sai antes da próxima. Troque de cena na pausa natural, não no meio de uma ideia.
