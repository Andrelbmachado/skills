---
name: "harness"
description: "Use para iniciar, retomar, ver o estado, parar ou dar trabalho novo ao harness do André no AndrePC; para escolher qual IA é a gerente (Claude, Codex, Grok, Gemini, Manus ou Muse); e para ligar os projetos dele (Jarvis, Ultra Blender, Ultra Web, UltraView, Plant ID, OpenChat, Remote Control) e todas as skills. Ex.: \"usa o harness com Codex como gerente\"."
---

# Harness multi-IA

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

## Projetos conectados
Lista completa com repositório e máquina: `projetos.json` no repo Harness e `PROJETOS.md` no repo
[Andrelbmachado/skills](https://github.com/Andrelbmachado/skills). Eles também estão em `ferramentas` no
`harness.json`, então a gerente sabe que existem e manda usar em vez de recriar.

| Projeto | Para quê | Onde |
|---|---|---|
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
| Quem fez o quê e quanto custou | `Get-Content "$H\routing.jsonl" -Tail 20` (agente, gerente, modelo, custo) |

## Regras
- Não rode as tarefas você mesmo: o harnessd retoma quedas, mata travamentos e tenta de novo.
- Economia: custo 0 primeiro (Gemini app, Manus, Muse, cotas diárias), código com Codex/Claude, mídia com quem gera mídia.
- Só chame o André pelo que estiver em `pendencias.md` ou `permissoes-pendentes.jsonl`.
