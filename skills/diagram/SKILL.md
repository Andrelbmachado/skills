---
name: diagram
description: "Use quando o André pedir para ver, em tempo real, o que os agentes e subagentes do Claude Code estão fazendo, como um diagrama de nodes conectados (\"diagram\", \"abre o diagrama\", \"mostra os agentes\"). Também para desligar o painel."
hooks:
  UserPromptSubmit:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  PreToolUse:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  PostToolUse:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  PostToolUseFailure:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  SubagentStart:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  SubagentStop:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  Notification:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  Stop:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  StopFailure:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
  SessionEnd:
    - hooks:
        - type: http
          url: "http://127.0.0.1:7878/hook"
          timeout: 2
---

# diagram: agentes ao vivo em nodes

Ao carregar esta skill, os hooks acima passam a mandar cada evento desta sessão (pedido, ferramenta,
subagente, fim) para o `diagramd`, um servidor local de ~450 KB que desenha o mapa no navegador.
Gerente à esquerda; cada passo cresce para a direita; subagentes abrem uma faixa tracejada abaixo;
quando o gerente volta e cria coisas novas, os nodes descem; cada pedido novo começa uma linha abaixo.

## 1. Subir o servidor (idempotente)

Windows (PowerShell):
```powershell
& "$env:USERPROFILE\.claude\skills\diagram\diagramd.exe" start
```
Git Bash / macOS / Linux:
```bash
"$HOME/.claude/skills/diagram/diagramd" start   # no Windows: diagramd.exe
```
Imprime `http://127.0.0.1:7878/`. No macOS, na primeira vez: `codesign -s - -f diagramd && xattr -c diagramd`. Se o binário não existir, avise o André e aponte para `diagram/README.md` do repositório Harness.

## 2. Abrir o painel ao lado do chat (automático, sem perguntar)

Logo depois do passo 1, na mesma resposta, abra o painel você mesmo:

1. **App desktop do Claude (navegador embutido / painel Browser):** use a ferramenta de navegador embutido
   que estiver disponível (ex.: `navigate`/`tabs_create` do Browser) para abrir `http://127.0.0.1:7878/`.
2. **Se só houver a ferramenta de preview (`preview_start`)**: garanta em `.claude/launch.json` da pasta da sessão
   uma configuração `diagram` (crie o arquivo se faltar, sem apagar as outras), rode `diagramd stop` e chame `preview_start` com ela:
   ```json
   {"version": "0.0.1", "configurations": [
     {"name": "diagram", "runtimeExecutable": "<HOME>/.claude/skills/diagram/diagramd", "runtimeArgs": ["serve"], "port": 7878}
   ]}
   ```
   (troque `<HOME>` pelo caminho real; no Windows, `diagramd.exe`). Aí o próprio painel Browser sobe e mostra o servidor.
3. **Fora do app** (terminal puro): `diagramd open` abre no navegador padrão.

Não peça confirmação. Responda em uma linha: "Painel aberto em http://127.0.0.1:7878/".

## Uso no painel
- Arrastar move, roda do mouse dá zoom, **seguir** acompanha o node mais novo, **ajustar** mostra tudo, **limpar** zera.
- Clique num node para ver entrada e saída. Borda tracejada = rodando; sólida = ok; contorno duplo = erro; pontilhada = esperando você.

## Desligar / modo permanente
- "desliga o diagrama": `diagramd stop`. Os hooks da skill saem sozinhos com `/clear` ou ao fechar a sessão (falhar o envio não bloqueia nada).
- Hooks de skill não disparam dentro de subagentes: o diagramd lê o transcript do subagente (`.../subagents/agent-<id>.jsonl`) a partir do `SubagentStart` e desenha as ferramentas dele do mesmo jeito.
- "diagrama sempre ligado" (todas as sessões e subagentes, sem chamar a skill): `diagramd install` grava os mesmos hooks em `~/.claude/settings.json`; `diagramd uninstall` remove só os dele.
- Porta diferente: `--port N` em todos os comandos (e troque a URL acima).

O que fica na máquina: só a pasta da skill (`diagramd` + `SKILL.md`). Nada é gravado em disco pelo servidor.
