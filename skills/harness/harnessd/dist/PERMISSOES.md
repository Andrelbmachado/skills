# Permissões para aprovar de uma vez

1. **Instalar o harness no AndrePC**: copiar `harnessd.exe` e a skill `harness`, criar `%USERPROFILE%\harness` (Git) e registrar a tarefa "Harness" no Agendador (ao ligar + a cada 5 min, sem login).
2. **Workers sem perguntar**: `claude -p --permission-mode auto --permission-prompts none`. O classificador do modo auto decide cada ação; o que ele negaria vai para `permissoes-pendentes.jsonl` em vez de travar o loop.
3. **Commits automáticos** nos repositórios do Ultra Blender e do Ultra Web depois de cada tarefa aprovada (`"commit": true` em `harness.json`; nunca faz push).
4. **Gasto**: até US$ 4 por tarefa e US$ 40 por dia (ajustável em `harness.json`).
5. **Avaliador** com o modelo Opus em modo só leitura (`Read`, `Grep`, `Glob`, `git diff/log/status/show`).
6. Opcional: revisores externos (Codex, Grok) em `external_reviewers`, se estiverem instalados no AndrePC.
