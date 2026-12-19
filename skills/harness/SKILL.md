---
name: "harness"
description: "Use para iniciar, retomar, ver o estado, parar ou dar trabalho novo ao harness 24/48h do André no AndrePC (supervisor harnessd que roda tarefas com claude -p, avaliador cru e estado em Git)."
---

# Harness 24/48h

O harness roda sozinho no AndrePC: o Agendador do Windows chama `harnessd run` ao ligar e a cada 5 min.
O laço é código (Rust), não modelo. Você só opera ele. Pasta: `%USERPROFILE%\harness` (`$H` abaixo).

```powershell
$H = "$env:USERPROFILE\harness"; $X = "$H\bin\harnessd.exe"
```

| Pedido | Comando |
|---|---|
| Iniciar ou retomar agora | `Remove-Item "$H\PARAR" -EA 0; Start-ScheduledTask -TaskName Harness` |
| Estado | `& $X status $H` e `Get-Content "$H\progress.md"` |
| Parar (termina a tarefa atual e para) | `New-Item "$H\PARAR" -Force` |
| O que precisa do André | `Get-Content "$H\pendencias.md"`; permissões: `Get-Content "$H\permissoes-pendentes.jsonl"` |
| Custo e modelos usados | `Get-Content "$H\routing.jsonl" -Tail 20` |

## Se ainda não estiver instalado
`powershell -ExecutionPolicy Bypass -File "$env:USERPROFILE\skills-repo\skills\harness\harnessd\dist\install.ps1"`
Depois ponha em `$H\harness.json` as pastas reais dos projetos. Código e testes: `skills/harness/harnessd` no repo de skills.

## Trabalho novo (regra verbatim)
A instrução do André vai para o harness **exatamente como ele escreveu**. Não resuma nem reescreva.
Grave o texto pela entrada padrão; o próprio harnessd salva os bytes:

```powershell
@'
<cole aqui a mensagem do André, sem mudar nada>
'@ | & $X add $H --projeto ultra-blender --titulo "Planejar: <assunto>" --tipo planejar --instrucao-stdin
```

- Use `--tipo planejar` para pedidos grandes: o harness quebra em tarefas pequenas com gate e executa em ordem.
- Tarefa direta: `--tipo construir|bug|testar|mecanico --dificuldade baixa|media|alta --gate "<comando de teste>"`.
- Projetos e prioridade ficam em `$H\harness.json` (Ultra Blender = 1, termina antes do Ultra Web).

## Regras
- Não rode as tarefas você mesmo: deixe o harnessd rodar. Ele já retoma quedas, mata travamentos e tenta de novo.
- Só chame o André pelo que estiver em `pendencias.md` (3 reprovações) ou `permissoes-pendentes.jsonl`.
