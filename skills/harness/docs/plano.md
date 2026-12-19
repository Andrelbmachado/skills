# Plano do harness 24/48h (v2, 16/12/2026)

Base: pesquisa.md (fontes) + testes da thread Ponytail/Goldfish (rust-tools/RESULTADOS.md).

## Como evitar que os erros se multipliquem
O estudo do Google mede o erro de vários agentes contra o de um agente só. Erro multiplica quando um modelo passa para outro um resumo do que entendeu (telefone sem fio) e ninguém confere no caminho. Regras do harness:
1. **Orquestrador é código, não modelo.** O supervisor (Rust) só agenda, cola texto e grava estado. Não reescreve nem resume nada, então não acrescenta erro.
2. **Instrução original colada verbatim** em todo prompt (executor e avaliador), lida do arquivo, nunca resumida.
3. **Um executor por tarefa, tarefas em série** quando dependem umas das outras (onde o estudo mostra -39 a -70% com vários agentes). Paralelo só para tarefas independentes, cada uma com sua saída.
4. **Gate determinístico primeiro**: testes, build, checagens ocultas, diff. Só o que passa vai para o avaliador.
5. **Um avaliador cru** (sem contexto, outro modelo/família quando houver). Teste de 16/12: 1 revisor sem contexto achou 38/40 falhas e não suavizou gravidade como o autor; vários revisores iguais só custaram mais.
6. **Laço de reparo com limite de 2 ciclos**; no 3º, para e chama você.

## Etapas (cada uma validada por avaliador cru antes da próxima)
| # | Entrega | Reaproveita | Validação |
|---|---|---|---|
| 0 | Inventário no AndrePC: skill de loop, permissões, memória, skills | — | lista + causa do travamento confirmada |
| 1 | Repositório Git `harness/`: `tasks.json` (só status muda), `journal.jsonl` (append + fsync), `progress.md`, `routing.jsonl`, `instrucoes/` (texto original) | memória atual do AndrePC | matar o processo no meio e ver retomar do ponto |
| 2 | Supervisor em Rust: chama `claude -p --output-format json`, guarda session_id, heartbeat, timeout que mata a árvore de processos, retry com backoff, `--resume` | orquestrador `egm-run` (19 testes, bug de timeout já corrigido) | teste de queda de energia simulada + travamento de worker |
| 3 | Sem pedir permissão: lista única aprovada antes; worker roda com `--permission-mode auto --permission-prompts none` (nega em vez de travar); o que foi negado vai para uma fila que você aprova de uma vez | skill de antecipação de permissões | rodar 2h sem nenhum prompt |
| 4 | Roteamento modelo/esforço: regra da gestao-modelo-esforco virando tabela lida pelo código; cada execução grava modelo, esforço, tokens, custo, resultado | gestao-modelo-esforco + `tokmeter` (300/300 com ccusage) | relatório `tokmeter compare` |
| 5 | Poucas skills por tarefa: índice das skills (nome + descrição) e o roteador escolhe até 3 a 5 por tarefa | roteamento-de-skills, ultra-skill-manager | contexto inicial do worker medido |
| 6 | Avaliador cru + Ponytail no executor | `egm-run`, hook Ponytail em Rust (63/63, ~8x mais rápido, 5x menos RAM; -45% linhas, +1,8% tokens) | spec com falhas plantadas |
| 7 | Inicialização automática (Agendador do Windows "ao iniciar" + reiniciar se falhar), README e lista de permissões | — | reiniciar o PC e ver continuar |

## Regra de parada
- **Pronto:** todas as tarefas de `tasks.json` com gate + avaliador aprovados, ou orçamento do dia/prazo atingido (salva e para).
- **Chama você:** reprovado 3 vezes na mesma tarefa, ação fora da lista de permissões que bloqueia o caminho, ou custo acima do teto. As outras tarefas continuam enquanto espera.

## Economia
Supervisor e medições em Rust (ms, poucos MB); worker com `--bare` quando não precisa de hooks; um avaliador, não três; Haiku/low para mecânico, subir só com evidência.
