---
name: animar-logo-ilustrada
description: Use ao animar uma logo/ilustração vetorial com personagens, letreiro, luas e estrelas (SVG animado + MP4 em loop). Lições comparadas de Codex Sol 6.2 x Claude Opus 5.5 no projeto Brecholentas.
---
# Animar logo ilustrada (lições Brecholentas)

1. **Separe antes de animar**: rasterize, isole por cor, numere subcaminhos, ache bordas compartilhadas. Anime a mesma borda em todas as camadas vizinhas para não rasgar.
2. **Articulações = rotação em torno da junta** (perna gira no joelho, ~16°), nunca deslocamento linear (a canela "encolhe"). Confira o comprimento em várias poses. Revele/reconstrua o que fica atrás da parte móvel.
3. **Dedos**: deslocamento Bézier crescente da raiz à ponta, amplitude pequena (~7–11 u em 477×494); mão muito animada borra a borda.
4. **Luas**: duas pistas de rotação (fronteira dia/noite projetada + crateras que achatam na borda).
5. **Letreiro**: letras entram com leve inclinação/overshoot (Opus, expressivo) E placa preta sólida por baixo para nunca ficar fresta amarela; deixe a palavra inteira legível a maior parte do loop.
6. **Loop**: um único relógio periódico; compare o quadro N→0 com os vizinhos; exporte n/fps para n=0..N-1.
7. **Medir, não achar**: variação horizontal dos pés (Codex ~118 px x Opus ~12 px) mostrou qual coreografia lê melhor.
8. **Veredito do projeto**: coreografia = Codex (mais legível); entrada tipográfica = Opus. Combine as duas.
9. Sempre ver quadros ampliados (mãos, letreiro, luas) e checar 0 pixels amarelos dentro do letreiro; respeitar prefers-reduced-motion.
