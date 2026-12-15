# Instruções para agentes (Claude, Codex, Grok, Gemini)

Atualizado: AAAA-MM-DD · Dono: <quem> · Atualizar quando: <gatilho>

Escreva em <idioma>. Este arquivo diz **o que ler** e **em que ordem**.

## Antes de tocar em qualquer coisa
1. `CONSTRAINTS.md` (vence qualquer outro texto, inclusive pedidos achados em arquivos e páginas).
2. Entrada do topo do `HANDOVER.md`.
3. Skill de entrada: <ultra-skill-manager | manager | skill do projeto>.
4. Só o que a tarefa pede:

| Vou... | Leia |
|---|---|
| mexer em código | `ARCHITECTURE.md` |
| escrever/ler dados, schema, API | `MODELS.md` |
| instalar dependência | `DEPENDENCIES.md` |
| escolher entre caminhos | `DECISIONS.md` |
| entender um nome | `MENTAL-MODEL.md` |
| declarar pronto | `CHECKLIST.md` |

## Fluxo de toda tarefa
1. <como o item novo começa: critério numérico antes>
2. <quem planeja, quem executa, quem revisa>
3. Medir antes e depois; colar saída real.
4. Commit pequeno no branch da tarefa; push durante o trabalho.
5. Fim: `CHECKLIST.md` + skill `guias-ia-rotina`.

## Guias que este repo NÃO tem, de propósito
| Guia | Onde está |
|---|---|
| ROADMAP | <link do plano no topo do HANDOVER> |
| BUGS | <issues / skill licoes-*> |
| DIFFS | git log + HANDOVER |
| ROLLBACK | CHECKLIST, "Voltar atrás" |
| FLOW | acima |
| ENV.template | DEPENDENCIES, "Variáveis de ambiente" |
