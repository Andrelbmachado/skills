# Produção e render

## Stack

1. Verifique primeiro o que existe: `node -v`, `ffmpeg -version`, `python3 -V`.
2. Se houver uma skill Remotion disponível (`remotion:remotion-best-practices` e relacionadas), use-a: composições em React, render para MP4 com `npx remotion render`. É o caminho padrão para texto animado, legendas e gráficos.
3. Alternativas: HyperFrames (HTML → vídeo) se o usuário preferir; para cenas 2D simples, HTML/CSS + captura de quadros + ffmpeg.
4. Cenas 3D: three.js renderizado quadro a quadro (headless) ou imagens geradas pelo mascote + câmera virtual 2.5D (parallax e zoom), que fica mais leve e consistente.

O workspace tem rede limitada: npm e pip funcionam, downloads de outros sites podem ser bloqueados. Se um arquivo de fonte ou asset não baixar, use fontes do sistema ou peça que o usuário anexe.

## Parâmetros

- 1080×1920, 30 fps, H.264, `yuv420p`, áudio AAC 192 kbps.
- Codifique com `-preset veryfast -crf 20` salvo pedido de qualidade máxima.
- Áudio: normalize para ~-14 LUFS; música sempre ~12 dB abaixo da voz.

## Som (modo do zero)

Pergunte ou escolha: sem som, efeitos (whoosh/pop nos cortes), áudio em alta do app (deixe o vídeo sem áudio e diga ao usuário para adicionar no app), música do usuário, ou voz dele. Não invente áudio licenciado.

## Organização

```
motion-<tema>/
  roteiro.md
  src/ ...
  out/video.mp4
  out/posts/*.png
```

## Checagem antes de entregar

1. `ffprobe` para confirmar resolução, duração e áudio.
2. Extraia 3–4 quadros (`ffmpeg -ss T -i out/video.mp4 -frames:v 1 q.png`), incluindo o primeiro (gancho) e o último (chamada), e olhe cada um.
3. Procure: texto cortado, sobreposição, quadro vazio, legenda fora da área segura, cor fora da paleta.
4. Corrija, rerrenderize e só então envie com `SendUserFile`.
