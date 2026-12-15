---
name: ub-polyhaven
description: Use para pôr textura PBR, HDRI ou modelo CC0 da Poly Haven numa cena do Ultra Blender com o comando ubph (Rust), sem Python.
---
# ub-polyhaven

1. Achar: `ubph buscar <termos> [--tipo hdri|textura|modelo] [--limite N] [--json]`. Pode buscar em português (tijolo, madeira, concreto, asfalto, terra, areia, grama, pedra, céu, nublado, pôr-do-sol, árvore, cadeira...).
2. Aplicar direto: `ubph aplicar <id> --blend CENA.blend [--objeto NOME] [--res 1k|2k|4k] [--escala N] [--saida NOVA.blend]`.
   - textura: cria material `<id>` com todos os mapas ligados e põe no objeto (ou nos selecionados).
   - hdri: vira o mundo (Environment Texture -> Background).
   - modelo: importa glTF/.blend/.fbx com as texturas inclusas.
3. Só baixar: `ubph baixar <id> [--res 2k] [--fmt jpg|png|exr|hdr] [--destino PASTA]` imprime o manifesto JSON com o caminho de cada mapa.
4. Cópia local primeiro: passe `--local PASTA` ou defina `UBPH_LOCAL` (cópia da Poly Haven do André no Drive). Só vai à internet se o item não estiver lá.

Regras
- Comece em 1k/2k; 4k+ só para close. Árvores e objetos distantes: depois de importar, use `ub impostor` (padrão do UB para LOD).
- Poly Haven é CC0: não precisa crédito, mas registre o id usado na cena.
- Erro "não está no catálogo": rode `ubph catalogo --atualizar` ou confira o id com `buscar`.
- `UBPH_BLENDER` aponta o Blender quando ele não está no PATH.
