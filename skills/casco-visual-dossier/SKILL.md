---
name: casco-visual-dossier
description: Use ao recriar em código um objeto da cena de referência (pano, roupa, mãos, cama, peças finas) quando o esqueleto/silfit não passa no gate por item; monta o sólido pela interseção das silhuetas ortográficas do dossier (planta/elevação).
---
# Casco visual do dossier (lição da rodada 3, monstro: 4 → 23/24 itens)

Modelagem por planta e elevação: cada vista ortográfica do dossier (front, left, top, iso) extruda seu contorno 2D ao longo do próprio eixo; o objeto é a interseção. Dado compacto (contornos com ~60–200 pontos por vista), nunca vértices do .blend.

## Passos
1. **Contornos**: `findContours` na máscara de cada vista, `approxPolyDP` com 0,7–1 px, convertidos para metros no plano da vista (u = p·R, w = p·U, com `right_yup`/`up_yup`/`center_yup`/`m_per_px` do item.json). Furos (máscara com fendas): `RETR_CCOMP` + regra par-ímpar.
2. **Grupo do dossier com vários objetos**: separe os contornos por objeto (centro da bbox projetado na vista). Contorno que funde dois objetos: subtraia o disco do outro (ex.: dentes = grupo − olho) em vez de usar o contorno fundido.
3. **Campo**: SDF 2D de cada contorno numa grade (≈320 células no lado maior), amostrado bilinear; casco = max das vistas; `O.sdf({t:'field', f, bb})` com res 120–320 (resolução tem de ver a peça mais fina).
4. **Volume fantasma** (concavidades que nenhuma vista vê): abra com prisma de corte do contorno de outra peça a partir de um plano (`carve`), esfera de corte (`cut`) ou recorte por plano (`clip`); fendas finas: corte ao longo do raio da câmera e no plano de profundidade certo.
5. **Aparência**: suavize o casco (Taubin λ/μ) para tirar facetas; confira que o IoU não caiu.
6. **Medir** com idpass + item_score a cada lote; 10 min por item no máximo.
