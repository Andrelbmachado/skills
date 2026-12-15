---
name: guias-ia-repo
description: Use ao criar, revisar ou consertar os arquivos-guia para IA na raiz de um repositório (AGENTS, CONSTRAINTS, ARCHITECTURE, DECISIONS, HANDOVER, DEPENDENCIES, MODELS, MENTAL-MODEL, CHECKLIST), ou quando um repo do André não tem AGENTS.md.
---

# Guias para IA na raiz do repositório

Origem: lista de 15 arquivos (CONSTRAINTS, ARCHITECTURE, DECISIONS, FLOW, AGENTS/CLAUDE, HANDOVER, CHECKLIST, BUGS, ROADMAP, ROLLBACK, DEPENDENCIES, DIFFS, ENV.template, MODELS, MENTAL-MODEL) mandada pelo André em 15/12/2026. Primeiro uso: repo Ultra-Blender (branch `claude/project-thread-5n4q9v`), que serve de exemplo preenchido.

Regra em uma frase: **guia desatualizado orienta a IA errado, então só existe guia que tem dono e gatilho de atualização.**

## O pacote (9 arquivos, não 15)
| Arquivo | Muda | Conteúdo |
|---|---|---|
| `AGENTS.md` | raro | ordem de leitura, tabela "vou fazer X → leia Y", fluxo de toda tarefa, lista do que NÃO existe e onde está |
| `CLAUDE.md`, `GEMINI.md` | nunca | uma linha: "siga AGENTS.md" (`@AGENTS.md` no CLAUDE.md) |
| `CONSTRAINTS.md` | quando o dono dá/tira permissão | limites duros: licença, máquinas, dados proibidos, dinheiro, o que pede ok |
| `ARCHITECTURE.md` | quando módulo nasce/muda/mescla | camadas em 1 diagrama + tabela módulo → caminho → branch/PR |
| `DECISIONS.md` | só acrescenta | tabela D<n>: data, decisão, por quê, descartado |
| `HANDOVER.md` | fim de toda sessão | entradas no topo, máx. 10: feito, falta, armadilha, branch |
| `DEPENDENCIES.md` | ao adicionar dependência | permitidas com licença, proibidas, variáveis de ambiente (sem segredo) |
| `MODELS.md` | ao mudar formato/schema | mapa dos formatos e contrato mínimo; sintaxe completa fica na skill do formato |
| `MENTAL-MODEL.md` | nome novo | vocabulário, uma linha por termo |
| `CHECKLIST.md` | quando um erro escapou | "pronto" com evidência + seção "Voltar atrás" |

Os 6 que **não** viram arquivo (dobrar, não duplicar): ROADMAP → link do plano vigente no topo do HANDOVER; BUGS → issues + "Armadilhas" das skills `licoes-*`; DIFFS → `git log` + HANDOVER; ROLLBACK → seção do CHECKLIST; FLOW → seção do AGENTS + `fluxo-5-fases`; ENV.template → seção do DEPENDENCIES. Exceção: projeto com banco/API externa e segredos reais pode ter `ENV.template.md` só com nomes, nunca valores.

## Passos para criar
1. Ler antes de escrever: memória do projeto, README, `git branch -r` + PRs abertos (o código pode estar fora do `main`), `Cargo.toml`/`package.json`/`pyproject`, skills do repo. Não inventar: cada fato com fonte (arquivo, commit ou regra datada do André).
2. Se já existe `AGENTS.md`/`CLAUDE.md`: **integrar**, não duplicar (o novo AGENTS absorve o antigo e aponta para as skills que ele citava).
3. Copiar `modelos/*.md` desta skill e preencher. Cabeçalho obrigatório em cada um: `Atualizado: AAAA-MM-DD · Dono: ... · Atualizar quando: ...`.
4. Tamanho: cada guia ≤ 5 KB; detalhe longo fica em skill ou `docs/` e o guia só aponta.
5. Conferir fatos que viram contrato (nomes de campos, chaves de arquivo, variáveis): `git grep` no código, não na memória.
6. Rodar `scripts/checar_guias.sh <repo>`; commit no branch da tarefa; PR.
7. Registrar o pacote como decisão (linha D no DECISIONS) e primeira entrada no HANDOVER.

## Revisar um pacote existente
`scripts/checar_guias.sh <repo> [dias=14]` lista guia sem cabeçalho, guia mais velho que N dias, caminho citado que não existe mais e arquivo-guia > 5 KB. Corrigir o que der; o que depender do dono vai para o HANDOVER.

## Chama
- `guias-ia-rotina` (uso diário dos guias, início e fim de sessão).
- `decision-manager` para decisões grandes; `fluxo-5-fases` para item novo do Ultra Blender.
