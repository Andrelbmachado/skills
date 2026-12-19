---
name: guias-ia-rotina
description: Use no início e no fim de toda sessão de trabalho num repositório que tem AGENTS.md/HANDOVER.md (Ultra Blender e outros do André): ler os limites e a passagem de turno antes, escrever HANDOVER, DECISIONS e lições depois.
---

# Rotina dos guias de IA (início e fim de sessão)

O repo tem os guias da skill `guias-ia-repo`. Esta skill é o hábito que os mantém vivos. Sem o passo de fim, o pacote apodrece em uma semana.

## Início (antes de qualquer edição)
1. `AGENTS.md` → `CONSTRAINTS.md` → entrada do topo do `HANDOVER.md`. Sempre os três.
2. Pela tabela do AGENTS, só o guia que a tarefa pede (ARCHITECTURE para código, MODELS para formato, DEPENDENCIES para instalar algo, DECISIONS para escolher caminho, MENTAL-MODEL para nome estranho).
3. Conferir se a tarefa bate num limite do CONSTRAINTS (máquina reservada, trava da GPU, licença, projeto proibido, nuvem paga). Bate: não fazer; registrar no HANDOVER e seguir com o resto.
4. Guia contradiz o código ou a memória mais nova? O código e a regra mais nova do dono vencem; corrigir o guia nesta sessão.

## Com gerente + operários (regra do André 15/12: 1 Opus alto + até 5 Sonnet médio)
- **Gerente (Opus)** faz o início acima e põe em cada brief: as linhas do CONSTRAINTS que valem para aquela parte, o caminho/branch do ARCHITECTURE, o contrato do MODELS e o critério numérico. O operário não precisa ler os 9 arquivos.
- **Operários (Sonnet)** leem AGENTS + CONSTRAINTS e o que o brief mandar; devolvem evidência (saída colada) e uma linha "armadilha:" se perderam tempo.
- **Só o gerente escreve** HANDOVER e DECISIONS (evita 5 versões concorrentes). Ele revisa cada entrega contra o `CHECKLIST.md` e manda refazer dizendo onde errou.

## Fim (antes de dizer pronto)
1. `CHECKLIST.md` com evidência.
2. **HANDOVER**: entrada nova no topo (data/hora BRT, quem, branch, commit, feito, falta, armadilha). Manter no máximo 10 entradas.
3. **DECISIONS**: escolheu entre caminhos válidos? Linha D<n> nova. Desfez uma? Linha nova "substitui D<n>".
4. **Lições**: erro que custou tempo → linha na skill `licoes-<area>` (ou cria a skill e põe na tabela do `ultra-skill-manager`).
5. Guia que ficou falso por causa desta sessão (módulo novo, dependência, formato, permissão): corrigir e trocar a data `Atualizado`.
6. A cada 7 dias ou ao fechar um plano de 48 h: `guias-ia-repo/scripts/checar_guias.sh <repo>`.

## Armadilhas
- Não copiar o conteúdo de skills para os guias: guia aponta, skill ensina.
- HANDOVER não é diário: 6–10 linhas por sessão, para quem não viu nada.
- Nunca pôr segredo, senha ou token em guia (DEPENDENCIES lista só o nome da variável).
