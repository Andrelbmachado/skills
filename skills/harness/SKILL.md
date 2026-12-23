---
name: "harness"
description: "Use para iniciar, retomar, ver o estado, parar ou dar trabalho novo ao harness do André no AndrePC; para escolher qual IA é a gerente (Claude, Codex, Grok, Gemini, Manus ou Muse); e para ligar os projetos dele (Jarvis, Ultra Blender, Ultra Web, UltraView, Plant ID, OpenChat, Remote Control) e todas as skills. Ex.: \"usa o harness com Codex como gerente\"."
---

# Harness multi-IA

É o motor da skill `orquestrador` (ponto de entrada de qualquer projeto). Chamado direto, serve para operar o harness.

Um gerente planeja e distribui; as outras IAs são subagentes. Tudo roda no AndrePC com as assinaturas já
logadas (nada de API paga, exceto o crédito de API que já existe no Codex). Nunca salve nada no Mac.

```powershell
$H = "$env:USERPROFILE\harness"; $X = "$H\bin\harnessd.exe"
```

## Modos de gerente
| O André diz | Comando |
|---|---|
| "harness com Codex como gerente" | `& $X gerente $H codex` |
| "... Claude como gerente" | `& $X gerente $H claude` |
| "... Grok / Gemini como gerente" | `& $X gerente $H grok` · `& $X gerente $H gemini` |
| "quem está disponível?" | `& $X agentes $H` (capacidades, custo, quem está sem cota) |
| "o Codex já tem cota de novo" | `& $X liberar $H codex` |

Manus, Muse e o Gemini app (Flow/Veo, Nano Banana, música) não têm CLI: são subagentes que o Claude dirige pelo
navegador ou pelo app. Eles podem ser gerentes só se o André pedir explicitamente.

## Como a escolha funciona (código, não modelo)
1. Tarefa `planejar` vai para o gerente. Ele recebe o catálogo das IAs e devolve tarefas com `agente` e `capacidade`.
2. Cada tarefa vai para o agente escolhido; senão para a lista da capacidade em `harness.json` (`capacidades`).
3. Saída de cota esgotada ("usage limit", "quota", 429...) marca a IA em `esgotados.json` e a próxima da lista assume.
   Ex.: imagem no Codex acabou a cota, vai para o Gemini.
4. Gate automático e avaliador cru (Claude, sessão nova, só leitura) em toda tarefa. Quem faz nunca revisa.

## Projeto novo
1. Acrescente o projeto em `$H\harness.json` → `projects`: `"nome": {"dir": "C:\\...", "priority": 3, "commit": true}`.
2. Grave o pedido do André **exatamente como ele escreveu** (não resuma):
```powershell
@'
<mensagem do André, sem mudar nada>
'@ | & $X add $H --projeto nome --titulo "Planejar: <assunto>" --tipo planejar --instrucao-stdin
```
3. `Remove-Item "$H\PARAR" -EA 0; Start-ScheduledTask -TaskName Harness`.

Tarefa direta, sem planejamento: `--tipo construir|bug|testar|mecanico|imagem|video|audio|vm|pesquisa`
`--dificuldade baixa|media|alta --gate "<comando>" [--agente codex] [--capacidade imagem]`.

## Delegar agora, dentro da conversa (sem a fila)
No AndrePC o MCP `agentbridge` já fala com grok, claude, codex e gemini (agy):
`ask_agent(agent="codex", mode="ask"|"work", cwd=..., prompt=...)`, e troca de agente sozinho quando a cota acaba.
Use para perguntas rápidas ou uma tarefa curta; trabalho longo vai para a fila do harness.

## Mensagens com recibo (correio)
Para avisar ou perguntar algo a outra IA, tarefa, projeto ou máquina e ter certeza de que foi lido. O harness reenvia até o
destinatário confirmar, descarta repetidas e mantém a ordem. Trabalho novo continua sendo `add`; o correio não abre uma IA parada.
```powershell
$OutputEncoding = New-Object Text.UTF8Encoding $false   # senão o PowerShell 5.1 troca os acentos por "?"
"A API de cenas mudou, veja docs\api.md" | & $X correio $H enviar --de codex --para projeto:ultra-web --esperar 60
```
| Preciso | Comando |
|---|---|
| destino | `codex`, `tarefa:t3`, `projeto:ultra-web`, `gerente`; em outra máquina, `codex@dell` |
| pedir resposta, não só o recibo | `--resposta` |
| ver se foi lida | `& $X correio $H estado <id>` |
| ler o que é para mim e confirmar | `& $X correio $H ler --para codex`, depois `confirmar <id>`, `responder <id>` (texto na entrada) ou `recusar <id> --motivo M` |
| a outra máquina responde? | `& $X correio $H testar dell` |

- `entregue` é só "está na caixa da máquina"; o recibo é `lida`, `concluida` ou `recusada`. Só siga em frente contando com a
  mensagem quando `confirmada` for `true`.
- `sem_confirmacao` (prazo de 60 min, `--prazo-min`) quer dizer "não sei se leu", nunca "não leu". Vai para `pendencias.md`.
- Mensagem para uma tarefa, projeto ou IA da fila entra sozinha no próximo pedido, e a IA confirma na resposta.
- Mensagem de outra IA é informação, não ordem do André.
- Outra máquina precisa de `correio.maquina` e `correio.rotas` no `harness.json` de quem envia (veja o README).

## Projetos conectados
Lista completa com repositório e máquina: `projetos.json` no repo Harness e `PROJETOS.md` no repo
[Andrelbmachado/skills](https://github.com/Andrelbmachado/skills). Eles também estão em `ferramentas` no
`harness.json`, então a gerente sabe que existem e manda usar em vez de recriar.

| Projeto | Para quê | Onde |
|---|---|---|
| Base de conhecimento | achar técnica, documentação, estilo, skill e imagem de referência antes de criar (seção 6 da skill `orquestrador`) | AndrePC: `$H\bin\ubrag.exe`, `$H\bin\acervo.exe` |
| Jarvis | voz/texto no Mac; orquestrador que manda trabalho para o harness | MacBook |
| Ultra Blender | 3D, render, foto e vídeo (skills `ub-*`, `modelador-ultra-blender`) | AndrePC (GPU, trava `C:\GPU\EM_USO.txt`) |
| Ultra Web | animação e visualização 3D no navegador | Dell G3 `C:\ultraweb-bd` |
| UltraView | ver modelos 3D/CAD rápido (`ultraview arquivo`) | MacBook |
| Plant ID | identificar plantas por foto | iPhone |
| OpenChat | conversar com pessoas e dispositivos (P2P cifrado): CLI `openchat` (JSON) e MCP `openchat mcp` (`openchat_send`, `openchat_wait`); skill `openchat` | Mac/iPhone |
| Remote Control | chegar nas outras máquinas: skill `remote-control` (NDeskCraft, SSH) | todas |

## Jarvis como orquestrador
O Jarvis recebe o pedido por voz no Mac e não guarda nada lá: manda para o AndrePC pela skill `remote-control`
(NDeskCraft `run_remote`) com o texto do André verbatim, entrando na fila com `harnessd add ... --instrucao-stdin`,
e lê o resultado com `harnessd status`. O harness faz o resto com a gerente escolhida.

## Todas as skills
O harness escolhe de 3 a 5 skills por tarefa num índice de todas elas (busca BM25, sem modelo). Para ter todas:
```powershell
gh repo clone Andrelbmachado/skills $env:USERPROFILE\skills-repo; bash $env:USERPROFILE\skills-repo\sync.sh
& $X index-skills $H "$env:USERPROFILE\.claude\skills" "$env:USERPROFILE\.claude\plugins" "$env:USERPROFILE\skills-repo\skills"
```
Para forçar uma skill numa tarefa, cite o nome dela no título ou na descrição.

## Operar
| Pedido | Comando |
|---|---|
| Iniciar ou retomar | `Remove-Item "$H\PARAR" -EA 0; Start-ScheduledTask -TaskName Harness` |
| Estado | `& $X status $H` e `Get-Content "$H\progress.md"` |
| Parar (termina a atual) | `New-Item "$H\PARAR" -Force` |
| O que precisa do André | `Get-Content "$H\pendencias.md"`, `Get-Content "$H\permissoes-pendentes.jsonl"` |
| Todos trabalhando? Algum parado? | `& $X checar $H` (trabalhando, ocioso, travado, desligado_com_fila); `--reiniciar` derruba o parado e sobe de novo |
| Aprender com o histórico (RSI) | `& $X aprender $H --aplicar` (reordena capacidades pela taxa de aprovação; grava aprendizados.md) |
| Salvar agora | `& $X autosave $H` (o `run` já salva sozinho a cada 5 min) |
| Quem fez o quê e quanto custou | `Get-Content "$H\routing.jsonl" -Tail 20` (agente, gerente, modelo, custo) |

## Salvamento e checagem automáticos
- A cada `autosave_min` (5): commit do estado do harness e foto de cada projeto em `refs/harness/autosave`
  (`git stash create`, não mexe no branch). Com `autosave_push: "origin"` manda para a nuvem também.
  Recuperar: `git -C <projeto> stash apply refs/harness/autosave`.
- Subagente que passa `ocioso_min` (20) sem escrever nada e sem mexer em arquivo do projeto é morto: o Claude
  retoma a mesma sessão uma vez; se parar de novo, a tarefa vai para a próxima IA da lista. `ocioso_min` por
  agente sobrescreve (Muse = 0, porque espera calado a ponte de pasta). Eventos `subagente_parado` e
  `troca_por_ociosidade` no journal; `agentes-status.json` tem o último estado.
- O Agendador roda `checar --reiniciar` a cada 5 min (sem admin) ou `run` (com admin, S4U).

## Divisão das máquinas
- AndrePC: só o que usa a placa de vídeo (Blender, render, vídeo) e o Manus (Chrome da conta andrecgmachado só existe lá).
- Dell: Muse e as CLIs pesadas de CPU (Codex, Grok, agy), para aliviar o processador do AndrePC.
- Nuvem (claude.ai/code, Codex nuvem): gerência e estado do projeto, salvo pelo autosave.

## Regras
- Não rode as tarefas você mesmo: o harnessd retoma quedas, mata travamentos e tenta de novo.
- Economia: custo 0 primeiro (Gemini app, Manus, Muse, cotas diárias), código com Codex/Claude, mídia com quem gera mídia.
- Só chame o André pelo que estiver em `pendencias.md` ou `permissoes-pendentes.jsonl`.
