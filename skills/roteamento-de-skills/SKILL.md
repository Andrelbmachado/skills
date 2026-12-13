---
name: "roteamento-de-skills"
description: "Use no início de qualquer projeto e ao executar planos: escolhe e carrega sozinho as skills certas (superpowers e outras) a partir do plano, sem o usuário invocar."
---

# Roteamento de skills

Esta skill complementa `superpowers:using-superpowers`, que continua valendo. Ela vale para todas as fases e todos os projetos. O usuário não deve precisar invocar skills manualmente: o plano já diz quais usar, e você as carrega.

## Regra principal

1. **Existe plano?** Procure em `docs/superpowers/plans/` (ou no local que o usuário indicou). Se existir, leia a seção "Skills do projeto" e o campo "Skills" de cada tarefa.
2. **Antes de cada tarefa**, carregue com a ferramenta Skill todas as skills listadas nela, mais as da tabela de fases que se aplicam àquele momento.
3. **Não existe plano e o trabalho tem várias etapas?** Use `planejamento-com-skills` primeiro. Para tarefas pequenas, faça um inventário rápido das skills disponíveis, carregue as que se aplicam e siga.
4. Nunca pergunte ao usuário quais skills usar. Decida você, com base no plano e na lista de skills disponíveis.

## Mapa por fase (padrão quando o plano não especifica)

| Fase | Skills |
|---|---|
| Ideia nova ou pedido aberto | superpowers:brainstorming |
| Planejar | planejamento-com-skills (que usa superpowers:writing-plans) |
| Isolar trabalho | superpowers:using-git-worktrees |
| Executar plano | superpowers:executing-plans ou superpowers:subagent-driven-development |
| Várias tarefas independentes | superpowers:dispatching-parallel-agents |
| Escrever código | superpowers:test-driven-development + skill de domínio da tarefa |
| Bug ou falha | superpowers:systematic-debugging |
| Antes de dizer que terminou | superpowers:verification-before-completion |
| Revisão | superpowers:requesting-code-review, superpowers:receiving-code-review |
| Fechar branch | superpowers:finishing-a-development-branch |

Skills de domínio (Figma, docx, pdf, pptx, xlsx, design, etc.) entram quando a tarefa toca esse tipo de trabalho.

## Subagentes

Subagentes ignoram `using-superpowers`. Por isso, ao despachar um subagente, escreva no prompt dele os nomes exatos das skills da tarefa e diga para carregá-las com a ferramenta Skill antes de começar.

## Transparência

Ao começar cada tarefa, escreva uma linha: "Skills desta tarefa: a, b, c." Nada além disso. Se você carregou uma skill que o plano não listava, diga o motivo em meia frase.

## Precedência

Instruções diretas do usuário e do CLAUDE.md vencem as skills. Se o usuário disser para pular uma skill ou um passo, pule.