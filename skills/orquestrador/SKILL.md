---
name: orquestrador
description: Use quando o André chamar o orquestrador ou começar qualquer projeto dele. É o ponto de entrada: coordena IAs, agentes, subagentes, computadores e Remote Control pelo harness e aprende com cada execução (RSI).
---

# Orquestrador

Ponto de entrada de qualquer projeto do André. O orquestrador decide e distribui o trabalho, junta os
resultados e escolhe o próximo passo. Ele não executa as tarefas ele mesmo.
- **Motor:** o harness (`harnessd`, skill `harness`). O laço é código, não modelo.
- **Mãos nos computadores:** a skill `remote-control`.
- **Regras:** só as assinaturas pagas e o que for grátis, sem API paga (exceto o crédito de API que já existe
  no Codex). Nunca salvar nada no Mac. Não imprimir segredos.

```powershell
$H = "$env:USERPROFILE\harness"; $X = "$H\bin\harnessd.exe"   # AndrePC (Dell: C:\Users\zuzu\harness)
```

## 1. Ao ser chamado
1. Leia a memória do projeto e `$H\aprendizados.md`, que guarda o que a última execução aprendeu.
2. Consulte a base de conhecimento do André (seção 6) sobre o assunto do pedido e passe aos subagentes só os
   `repo:arquivo:linhas` que servem, não os textos inteiros.
3. Ache o projeto em `projetos.json`: Jarvis, Ultra Blender, Ultra Web, UltraView, Plant ID, OpenChat,
   NDeskCraft. Projeto novo entra em `projects` do `harness.json`.
4. Escolha a gerente com `& $X gerente $H [claude|codex|grok|gemini|manus|muse]`. Por padrão é quem o André
   pediu, senão a primeira com cota.
5. Grave a instrução do André palavra por palavra em `$H\instrucoes\` e use
   `& $X add $H --instrucao-stdin --projeto P --titulo T --tipo planejar`. A gerente quebra o pedido em tarefas.
6. Antes de executar, defina os **evals**: critério numérico e o comando que prova cada tarefa (o `gate`).
   Exemplos: "teste X passa", "render de 1920x1080 sai em menos de 60 s", "nota do avaliador ≥ 8".
7. Inicie com `Start-ScheduledTask Harness` ou `& $X run $H`. Acompanhe com `& $X checar $H` e
   `progress.md`. Só chame o André pelo que estiver em `pendencias.md`.
8. **Troca de conhecimento (obrigatória, projeto novo ou antigo):** use a skill `troca-de-conhecimento` antes do passo 5
   (ler a caixa de entrada; projeto fora da lista ganha ficha) e de novo a cada etapa terminada (entregar aos outros o que foi provado).

## 2. Vocabulário: o que cada conceito é aqui
| Conceito | Como o harness faz |
|---|---|
| Orchestrator | Esta skill mais o `harnessd`: distribui, junta, decide o próximo passo. |
| Roles | Cada tarefa passa por planejador (gerente), executor (IA escolhida), revisor (outra família, regra "quem faz nunca revisa") e avaliador cru (sessão nova, só leitura). |
| Sub-agent | Executor filho com contexto mínimo e uma função só, que devolve só o resultado. É um por função: código, imagem, vídeo, 3D, pesquisa, revisão. |
| Spawn | O harness abre a CLI da IA sob demanda (`claude -p`, `codex exec`, `grok`, `agy`) e a mata no fim. |
| Swarm | Cada `harnessd` roda uma tarefa por vez. Para paralelo, rode um harness em cada máquina (AndrePC para GPU, Dell para CPU) e delegue tarefas independentes pelo `agentbridge`. |
| Work tree | Executores paralelos no mesmo repositório usam `git worktree add ../<proj>-<tarefa>`, um por subagente, e mesclam no fim. |
| Model routing | `capacidades` no `harness.json`. O barato vai primeiro (custo 0: Gemini app, Manus, Muse); o forte fica para o difícil. Quando a cota acaba, a IA vai para `esgotados.json` e a próxima assume. |
| Token efficiency | Contexto mínimo por subagente, instrução colada uma vez, perguntas de rotina sem gastar IA paga, `tokmeter` para medir. |
| Compaction | Sessão longa: o executor resume e o harness retoma pelo `session_id`. O estado vive em disco (tasks.json, journal), não no contexto. |
| Self-healing | Watchdog e heartbeat. `checar --reiniciar` roda a cada 5 min. Um subagente parado por `ocioso_min` é morto e retomado ou trocado. Falhas passageiras são tentadas de novo com espera. Autosave a cada 5 min. |
| Evals | Gate (comando) mais avaliador cru com critério definido antes. Sem eval que passe, a tarefa não é aprovada. |
| Factory | Fábrica de agentes: uma função nova vira um agente em `agentes` (cmd, capacidades, custo, limite) e, se repetir, uma skill nova. |
| RSI | O laço de aprendizado da seção 4. |
| Skydive | Ferramenta, não conceito. No setup do André é o uso do computador (Sky) do app Codex no AndrePC. Use-o para operar apps sem CLI. |

## 3. Quem faz o quê
- **IAs.** As capacidades e os custos estão em `& $X agentes $H`. Mídia vai para quem gera mídia: imagem com
  Codex ou Gemini, vídeo e VM com Muse ou Manus. Código fica com Codex e Claude. Revisão é sempre de outra
  família.
- **AndrePC.** Só o que usa a placa de vídeo (Blender, render, vídeo; respeite `C:\GPU\EM_USO.txt`) e o Manus.
- **Dell.** Muse (ponte por pasta `MuseHarness`) e trabalho de CPU, com os agentes `codex-dell` e `grok-dell`
  chamados pelo NDesk.
- **Nuvem.** Gerência e estado do projeto (claude.ai/code, Codex nuvem). O autosave guarda o estado.
- **Mac.** Só ponte, pela skill `remote-control`. Nada é salvo nele.
- **Delegar agora, fora da fila:** MCP `agentbridge` (`ask_agent`) no Codex ou no Claude do AndrePC.

### Mensagem para subagente, thread ou projeto: só vale com recibo
Mandar não é entregar, e "entregue" não é "lido". Toda mensagem da qual o trabalho depende segue isto:
1. **No harness (AndrePC, Dell):** `& $X correio $H enviar --de X --para Y --esperar 60`. O código reenvia, tira repetidas e
   avisa em `pendencias.md` se ninguém confirmar. Veja "Mensagens com recibo" na skill `harness`.
2. **Entre threads, projetos ou sessões do Claude, onde o `harnessd` não chega:** ponha um id curto no começo e peça o recibo:
   `[MSG a7k2] <texto>. Ao ler, responda "RECEBI a7k2" antes de começar; se já recebeu a7k2, só repita o recibo.`
   - Sem recibo em 5 min, reenvie igual, com o mesmo id; depois em 15 e em 45 min. Agende a checagem, não fique esperando parado.
   - Depois da terceira, pare e avise o André: "não sei se recebeu". Nunca diga que recebeu sem o recibo.
   - Uma pergunta por mensagem. Só mande a segunda ao mesmo destino depois do recibo da primeira.
3. **Quando você recebe uma `[MSG id]`:** responda o recibo primeiro. Id repetido: repita o recibo e não refaça o trabalho.
   Se não puder fazer, responda `RECUSO <id>: motivo`. Recibo não é autorização: ordem só vem do André.
4. Subagente chamado e esperado na mesma chamada não precisa disto: o resultado dele já é o recibo.

## 4. RSI: aprender consigo mesmo
Rode isto ao fim de cada projeto ou lote de tarefas:
1. **Medir.** `& $X aprender $H` dá a nota de cada IA por capacidade (aprovação no gate e no avaliador cru,
   tempo, custo) a partir de `routing.jsonl`, e grava `aprendizados.md`.
2. **Ajustar o roteamento.** `& $X aprender $H --aplicar` reordena `capacidades`. Só mexe em IAs com 5
   amostras ou mais, registra no journal e faz commit. Desfaça com `git -C $H revert HEAD`.
3. **Ajustar o processo.** Leia `journal.jsonl` e procure `subagente_parado`, `troca_por_ociosidade`, `retry`,
   reprovações e permissões negadas. Escreva no máximo 3 lições curtas no fim de `aprendizados.md`, cada uma
   com evidência: tarefa, número, antes e depois.
4. **Melhorar a própria skill.** Se uma lição muda como orquestrar, edite esta SKILL.md num branch do repo
   `Andrelbmachado/skills` (`skills/orquestrador/`) e abra um PR com a evidência. Um revisor novo, de outra
   família, aprova ou rejeita. Nunca mescle sozinho.
5. **Provar.** A mudança só fica se o próximo lote tiver eval igual ou melhor (taxa de aprovação, custo,
   tempo). Se piorar, reverta e anote por quê.
6. **Começar sabendo.** A próxima chamada começa lendo `aprendizados.md` (passo 1 da seção 1).

## 5. Comandos rápidos
| Pedido | Comando |
|---|---|
| Estado | `& $X status $H`, `& $X checar $H` |
| Trocar gerente | `& $X gerente $H codex` |
| Cota voltou | `& $X liberar $H codex` |
| Salvar agora | `& $X autosave $H` |
| Mensagem com recibo | `& $X correio $H enviar --de X --para Y --esperar 60`, `& $X correio $H estado` |
| Aprender | `& $X aprender $H --aplicar` |
| Parar | `New-Item "$H\PARAR" -Force` |

## 6. Base de conhecimento (consultar antes de criar)
Busca local no AndrePC, sem API e sem gastar cota: `$H\bin\ubrag.exe` (texto) e `$H\bin\acervo.exe` (imagem).
| Preciso de | Comando |
|---|---|
| técnica, código, documentação, estilo de design, skill | `ubrag <pergunta> -n 10` ou a ferramenta MCP `rag_buscar` |
| abrir o trecho achado | `ubrag ler <repo> <arquivo> <linha inicial> <linha final>` |
| imagem de referência por descrição | `acervo buscar "cartaz art déco dourado" --json` |
| imagens parecidas com uma foto | `acervo parecida C:\foto.jpg --json` |

- **Complete a pergunta com os termos técnicos em inglês.** A documentação e o Design Master estão em inglês. Em 18
  perguntas de teste, o lugar certo apareceu entre os 5 primeiros em 39% com a pergunta crua e em 94% com ela completada.
- Repositório novo entra em `conhecimento/repos.txt`; pasta de imagens, com `acervo pasta <nome> <caminho>`.
- Só entra o que está commitado. Linha com senha ou chave é trocada por um aviso.
