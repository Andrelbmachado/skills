# Harness 24/48h

Supervisor em Rust (`harnessd.exe`, 600 KB, alguns MB de RAM) que roda as tarefas dos seus projetos com `claude -p`,
uma por vez, valida cada uma com gate automático e avaliador cru, e grava tudo num repositório Git local.
O laço é código, não modelo: queda de energia, travamento ou erro de rede não param o trabalho.

## Instalar (uma vez, no AndrePC)
```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
```
Depois edite `%USERPROFILE%\harness\harness.json` com as pastas do Ultra Blender e do Ultra Web.

## Iniciar e retomar
Não precisa fazer nada: o Agendador chama `harnessd run` ao ligar o PC (sem login) e a cada 5 minutos.
Cada chamada derruba um supervisor travado, sai na hora se já houver um vivo, e retoma do estado em disco.
Pelo Claude Code: peça "inicia o harness" ou "estado do harness" (skill `harness`).

Manual: `harnessd run %USERPROFILE%\harness` · Parar: crie o arquivo `PARAR` na pasta · Estado: `harnessd status <pasta>`.

## O que fica na pasta (repositório Git, commit a cada tarefa)
| Arquivo | Para quê |
|---|---|
| `instrucoes/*.md` | sua instrução original, byte a byte; colada em todo prompt de executor e avaliador |
| `tasks.json` | fila; gravado com troca atômica + fsync |
| `journal.jsonl` | cada evento, append + fsync |
| `routing.jsonl` | quem fez o quê: modelo, esforço, skills, custo, segundos, gate, avaliador, resultado |
| `pendencias.md` | o que precisa de você (3ª reprovação) |
| `permissoes-pendentes.jsonl` | ações negadas, para aprovar de uma vez |
| `progress.md`, `heartbeat.json`, `skills-index.json` | resumo, batimento, índice das skills |

## Como uma tarefa anda
1. Escolhe a próxima pendente (prioridade do projeto, depois ordem; dependências respeitadas).
2. Roteia modelo e esforço pela tabela `routes`; reprovou 1x sobe esforço, 2x sobe modelo.
3. Busca 3 a 5 skills no índice (BM25, milissegundos, sem modelo).
4. Executor `claude -p` com `--permission-prompts none` e teto de custo; o session_id é gravado assim que aparece.
5. Gate (comando de teste) e avaliador cru (sessão nova, só leitura, outro modelo, sua instrução verbatim + relato).
6. Grava tudo e faz commit. Reprovado volta com os defeitos; na 3ª vai para `pendencias.md` e a fila segue.
7. Para quando a fila acaba, quando o orçamento do dia acaba (espera o dia seguinte) ou com o arquivo `PARAR`.

## Testes
`cargo test` (7 unitários) e `python3 e2e/run_e2e.py target/release/harnessd` (29 cenários com um claude falso:
queda com kill -9 no meio, executor travado com processo neto, falha de rede, permissão negada, reparo e escalonamento,
plano virando tarefas, orçamento, watchdog, dois supervisores).

## Para queda de energia de verdade
- BIOS: "Restore on AC power loss = Power On", para o PC ligar sozinho quando a luz volta.
- A tarefa do Agendador roda sem login (S4U), então não precisa de login automático.
