# Pesquisa: harness de agentes de longa duração (15/12/2026)

## 1. Loop que não para: o que as fontes recomendam

| Prática | Fonte | Como entra no harness |
|---|---|---|
| Estado em arquivo, não no histórico do chat; ler o passo atual do estado ao retomar | Google ADK, "Build long-running AI agents that pause, resume…" (12/05/2026) | `state/loop.json` com passo atual; cada worker lê dele |
| Checkpoint a cada chamada de ferramenta (queda logo após a ação não perde progresso) | mesmo artigo ADK | journal append-only gravado com fsync a cada evento |
| Sessão de inicialização + arquivo de progresso + lista de tarefas em JSON (modelo edita só o campo `passes`) + commit git ao fim de cada sessão; nova sessão lê git log + progresso e roda um teste básico antes de seguir | Anthropic, "Effective harnesses for long-running agents" | `tasks.json` (só status muda), `progress.md`, commit por tarefa |
| Uma tarefa por sessão, deixando estado limpo; evita "declarar pronto cedo" | mesmo artigo Anthropic | worker = `claude -p` curto por tarefa, não uma sessão gigante |
| Regras gravadas em disco sobrevivem à compactação; lembrete só no prompt falhou (re-leram a spec em 0 de 24 execuções) | Google Cloud, "Designing better loops… multi-agent coding" (12/12/2026) | instrução original fica em arquivo e é colada pelo código em todo prompt |
| Gate no caminho (bloqueia) em vez de pedir cautela; laço de reparo com limite (2 ciclos) | mesmo artigo Google Cloud | avaliador reprova → volta ao executor no máx. 2x → escala para você |
| `claude -p --output-format json` devolve `session_id` e custo; `--resume <id>` retoma; `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` continua o turno interrompido; SIGTERM sai com 143; `--permission-prompts none` nega em vez de travar esperando permissão; `--max-budget-usd` limita gasto; `--bare` sobe mais rápido e sem carregar tudo | Claude Code docs, "Run Claude Code programmatically" | supervisor em Python chama `claude -p`, guarda session_id no journal, retoma em queda |
| Supervisor externo ao agente (o processo que reinicia não pode ser o mesmo que trava): heartbeat em arquivo, timeout por tarefa, retry com backoff exponencial + jitter, reinício automático no boot | prática padrão de sistemas (systemd/Task Scheduler/NSSM, Temporal "durable execution"); não é de uma fonte única de agentes | Agendador do Windows "ao iniciar" + "reiniciar se falhar"; watchdog mata worker sem heartbeat |

Causa provável do seu loop travar (a confirmar no inventário): o plano 24/48h roda dentro de uma sessão do Claude (lembretes/`/loop`), então quando a sessão morre, compacta ou fica esperando uma permissão, não há nada fora dela para retomar. A correção é tirar o laço do modelo e pôr num processo pequeno que só chama o modelo por tarefa.

## 2. O que o Google publicou: confirmado x não encontrado

**Confirmado nas fontes:**
- Google Research, "Towards a science of scaling agent systems" (blog + arXiv 2512.08296, 180 configurações): mais agentes não é sempre melhor. Coordenação centralizada ganhou 80,9% numa tarefa paralelizável (Finance-Agent), mas em tarefas sequenciais (PlanCraft) **todas** as variantes multiagente pioraram 39–70%. Agentes independentes amplificaram erros 17,2x; com orquestrador central, 4,4x (o orquestrador vira "gargalo de validação"). Muitas ferramentas aumentam o custo de coordenação.
- Google Developers Blog, contexto em ADK: "cada chamada de modelo e subagente vê o mínimo de contexto necessário". Agente-como-ferramenta recebe só instruções e artefatos, "sem histórico"; `include_contents='none'` passa só o prompt novo. Na transferência, falas de outros agentes são reescritas como "[For context]: Agent B said…" para o novo agente não achar que fez aquilo.
- Google Developers Blog, padrões multiagente em ADK: Generator e Critic (critic checa contra critérios fixos, laço até passar), Iterative Refinement com `max_iterations`, Parallel Fan-Out com **papéis diferentes** e chave de saída única por agente.
- Google Cloud blog (12/12/2026): avaliar com gabarito separado e **família de modelo diferente**; "não encadeie modelos idênticos em revisão sequencial"; enxame de 20 workers idênticos passou 81,2% dos checks padrão mas pegou **0 de 12** defeitos plantados; recomendam 3 a 4 papéis especializados com um Tech Lead.
- Google Research, "Prompt Repetition Improves Non-Reasoning LLMs" (Leviathan, Kalman, Matias, dez/2025): repetir o prompt inteiro melhora modelos **sem raciocínio** (Gemini, GPT, Claude, Deepseek), sem tokens de saída a mais. Não afirma ganho para modelos com raciocínio.
- Google Research, "Self-Consistency" (Wang et al., 2022): amostrar vários caminhos de raciocínio e ficar com a resposta mais consistente (votação) melhora raciocínio. É a base científica de "rodar várias vezes e comparar", mas é amostragem do mesmo modelo para respostas curtas e verificáveis, não 3 agentes completos.

**Não encontrado:**
- Nenhuma fonte do Google recomenda "rodar a mesma tarefa em 3 agentes e comparar". O mais próximo é self-consistency (votação de N amostras) e o padrão de papéis diferentes. O estudo de escala e o blog do Google Cloud apontam o contrário para cópias idênticas: amplificam erro ou concordam entre si.
- Nenhuma fonte do Google fala em repassar a instrução do usuário "verbatim" aos subagentes. O que existe é: contexto mínimo e explícito por subagente, regras gravadas em disco (não confiar no modelo para lembrar) e repetir o prompt literal. A regra de verbatim que você pediu é consistente com isso, mas é sua, não do Google.

**Consequência para o harness:** o avaliador cru é bem apoiado pelas fontes (contexto zero, critério fixo, de preferência outro modelo). "3 agentes" vale só como opção barata para tarefas curtas e verificáveis (votar), ou como 3 papéis diferentes; não como padrão para tudo, porque triplica custo e energia.

## Fontes
- https://research.google/blog/towards-a-science-of-scaling-agent-systems-when-and-why-agent-systems-work/
- https://arxiv.org/pdf/2512.08296v3
- https://developers.googleblog.com/architecting-efficient-context-aware-multi-agent-framework-for-production/
- https://developers.googleblog.com/developers-guide-to-multi-agent-patterns-in-adk/
- https://developers.googleblog.com/build-long-running-ai-agents-that-pause-resume-and-never-lose-context-with-adk/
- https://cloud.google.com/blog/topics/developers-practitioners/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding
- https://arxiv.org/abs/2512.14982v1
- https://arxiv.org/abs/2203.11171v2
- https://anthropic.com/engineering/effective-harnesses-for-long-running-agents
- https://code.claude.com/docs/en/headless.md
