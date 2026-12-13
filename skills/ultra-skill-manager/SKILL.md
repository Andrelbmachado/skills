---
name: "ultra-skill-manager"
description: "Use no início de qualquer tarefa do Ultra Blender ou do UltraWeb: classifica a tarefa e chama as skills na ordem certa."
---

# Ultra skill manager

Skill que chama outras skills. Antes de agir, classifique a tarefa e invoque as skills na ordem; se uma skill listada não existir, siga o resumo dela.

| Tarefa | Skills, em ordem |
|---|---|
| Recriar cena/demo de referência | recriar-cena-por-item → code-modelator → presets por categoria (materiais) |
| Modelo orgânico (criatura, planta, corpo) | code-modelator (silhueta → esqueleto → inflar → detalhes) → recriar-cena-por-item (medição) |
| Material / render | presets por categoria (metal, vidro, líquido, madeira, pele, pelos) → medir SSIM numa esfera de teste |
| Comparar modelos (Opus × GPT/Astra) | mesma tarefa, mesmo ponto de partida, mesmo limite; medir no mesmo navegador e na mesma máquina; casos escondidos de generalização; a vencedora vira base |
| Otimizar ferramenta | implementar e medir → portar o laço quente para Rust → medir de novo |
| Recriar ferramenta/operação do Blender (malha, UV, modificador, denoiser) | ferramenta-igual-ao-blender → comparar modelos (A/B) se for difícil |
| Vídeo, áudio, SFX, chroma key, recorte por IA | ub-video (UBV + ubv/MCP; nunca bpy de strips nem filtergraph à mão) → medir contra verdade (alfa renderizado, LUFS) |
| Nós (GN, shader, compositor) | ub-nodes (UBN) |

## Depois de toda atividade
1. Comparar o resultado com a meta (gate por item, SSIM, tempo, tokens).
2. Se alguém perdeu ou errou: escrever a causa em uma frase e criar ou atualizar uma skill com a regra que evita o erro (ex.: recriar-cena-por-item nasceu do A/B de 12/12).
3. Acrescentar a nova skill na tabela acima, para ser invocada automaticamente da próxima vez.