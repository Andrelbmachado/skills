---
name: "planejamento-com-skills"
description: "Use ao planejar qualquer projeto ou tarefa de várias etapas: faz o plano (superpowers writing-plans) já definindo quais skills cada tarefa vai usar, sem o usuário invocar nada."
---

# Planejamento com skills

Esta skill estende `superpowers:writing-plans`. Ela vale para todos os projetos. O objetivo é que o plano já diga quais skills serão usadas em cada etapa, para o usuário não precisar invocá-las uma a uma.

**Anuncie ao começar:** "Usando planejamento-com-skills para criar o plano e mapear as skills."

## Passo 1: inventário de skills

1. Releia a lista de skills disponíveis na sessão (a lista de skills do contexto).
2. Se o projeto tiver skills próprias, plugins ou skills de organização, confira também com ListSkills ou SearchSkills (carregue com ToolSearch se necessário).
3. Descarte as que não têm relação com a stack ou o objetivo do projeto. Stack habitual do usuário: Swift (iPhone e macOS), com telas desenhadas no Figma e explicadas por ele; também Python, C, JS, HTML, CSS, Java, PHP, SQL, Shell e Assembly.

## Passo 2: escrever o plano

Carregue `superpowers:writing-plans` com a ferramenta Skill e siga tudo o que ela pede (cabeçalho, estrutura de arquivos, tarefas pequenas, TDD, auto-revisão). Acrescente apenas o seguinte.

### Seção "Skills do projeto" no cabeçalho

Logo depois de "Global Constraints", inclua:

```markdown
## Skills do projeto

| Fase | Skills | Por quê |
|---|---|---|
| Antes de codar | superpowers:brainstorming | ... |
| Execução | superpowers:test-driven-development, ... | ... |
| Bugs | superpowers:systematic-debugging | ... |
| Fim | superpowers:verification-before-completion, superpowers:requesting-code-review | ... |
```

### Campo "Skills" em cada tarefa

Depois de **Interfaces**, em cada tarefa:

```markdown
**Skills:** nome-exato-da-skill (motivo em meia linha), outra-skill (motivo)
```

## Regras de mapeamento

- Skills de processo vêm primeiro (brainstorming, TDD, systematic-debugging, verification-before-completion, requesting-code-review). Depois as de domínio.
- Telas vindas do Figma: inclua as skills de Figma disponíveis (por exemplo figma-use e as de design-to-code ou implement) na tarefa que implementa a tela, junto com a skill da linguagem ou plataforma, se existir.
- Documentos e arquivos (docx, pdf, pptx, xlsx): inclua a skill do formato na tarefa que gera o arquivo.
- Use o nome exato da skill como aparece na lista. Nunca invente nome.
- Só liste uma skill se ela realmente se aplica. Se nenhuma se aplica, escreva "Skills: nenhuma".
- Não repita em todas as tarefas as skills que já estão na tabela de fases, a menos que a tarefa dependa delas de forma específica.

## Auto-revisão extra

Além da auto-revisão do writing-plans, confira:

1. Toda tarefa tem o campo Skills preenchido.
2. Todos os nomes de skills existem de fato na lista.
3. Nenhuma tarefa de tela do Figma ficou sem skill de Figma, quando existe uma disponível.

## Entrega

Ao entregar o plano, avise em uma linha que as skills listadas serão carregadas automaticamente na execução (veja a skill roteamento-de-skills). Não peça ao usuário para invocar skills.