---
name: ultra-skill-manager
description: Use no início de qualquer tarefa do UltraWeb ou Ultra Blender (cena, modelo, material, render, comparação de modelos) para escolher e invocar, em ordem, as skills certas e registrar a lição no fim.
---
# Ultra skill manager

Skill que chama outras skills. Antes de agir, classifique a tarefa e invoque as skills na ordem; se uma skill listada não existir, siga o resumo dela abaixo.

**Sempre, em toda tarefa num repo:** `guias-ia-rotina` no início (AGENTS → CONSTRAINTS → topo do HANDOVER) e no fim (HANDOVER, DECISIONS, lições). Repo sem `AGENTS.md`: `guias-ia-repo` primeiro. Com gerente Opus + operários Sonnet, só o gerente lê o pacote inteiro e escreve HANDOVER/DECISIONS; cada brief leva as linhas do CONSTRAINTS que valem para aquela parte.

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
| Criar/revisar guias de IA do repo (AGENTS, CONSTRAINTS, ARCHITECTURE, DECISIONS, HANDOVER, DEPENDENCIES, MODELS, MENTAL-MODEL, CHECKLIST) | guias-ia-repo → checar_guias.sh → guias-ia-rotina |
| Item novo (ferramenta, comando, agente) | fluxo-5-fases → (domínio) → guias-ia-rotina (DECISIONS + HANDOVER) |
| Otimizar ferramenta | implementar e medir → portar o laço quente para Rust → medir de novo |

## Depois de toda atividade
1. Comparar resultado com a meta (gate por item, SSIM, tempo, tokens).
2. Se alguém perdeu ou errou: escrever a causa em uma frase e **criar ou atualizar uma skill** com a regra que evita o erro (ex.: recriar-cena-por-item nasceu do A/B de 12/12).
3. `guias-ia-rotina` (fim): entrada no HANDOVER, linha no DECISIONS se escolheu caminho, guia que ficou falso corrigido.
4. Acrescentar a nova skill na tabela acima, para ser invocada automaticamente da próxima vez.
