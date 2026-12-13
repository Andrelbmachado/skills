---
name: ultra-skill-manager
description: Use no início de qualquer tarefa do UltraWeb ou Ultra Blender (cena, modelo, material, render, comparação de modelos) para escolher e invocar, em ordem, as skills certas e registrar a lição no fim.
---
# Ultra skill manager

Skill que chama outras skills. Antes de agir, classifique a tarefa e invoque as skills na ordem; se uma skill listada não existir, siga o resumo dela abaixo.

| Tarefa | Skills, em ordem |
|---|---|
| Recriar cena/demo de referência | recriar-cena-por-item → code-modelator → (materiais) presets por categoria |
| Demo com Shader ou Geometry Nodes | recriar-cena-por-item → nos-procedurais → casco-visual-dossier se houver malhas de perfil desconhecido |
| Barra ou grade de gomos com espalhamento subsuperficial | iluminar-relevos-translucidos |
| Cacos espalhados, caixas rotacionadas, dossiê parcial | fragmentos-por-planos-de-suporte |
| Membro articulado com ossos visíveis pelo material | volume-articulado-raio-x |
| Fratura de sólido por cortes sucessivos com Geometry Nodes | fratura-por-planos |
| Superfície subdividida com relevo calculado por índice | subdivisao-limite-e-relevo |
| Tufo de folhas estreitas com perfil de curva | reconstruir-tufos-de-curvas |
| Modelo orgânico (criatura, planta, corpo) | code-modelator (silhueta → esqueleto → inflar → detalhes) → recriar-cena-por-item (medição) |
| Material / render | presets por categoria (metal, vidro, líquido, madeira, pele, pelos) → medir SSIM por esfera de teste |
| Comparar modelos (Opus × GPT/Astra) | mesma tarefa, mesmo ponto de partida, mesmo limite; medir no mesmo navegador; vencedora vira base |
| Otimizar ferramenta | implementar e medir → portar o laço quente para Rust → medir de novo |

## Depois de toda atividade
1. Comparar resultado com a meta (gate por item, SSIM, tempo, tokens).
2. Se alguém perdeu ou errou: escrever a causa em uma frase e **criar ou atualizar uma skill** com a regra que evita o erro (ex.: recriar-cena-por-item nasceu do A/B de 12/12).
3. Acrescentar a nova skill na tabela acima, para ser invocada automaticamente da próxima vez.
