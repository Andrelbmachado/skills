---
name: "fluxo-5-fases"
description: "Use antes de começar qualquer ferramenta, agente ou item novo do Ultra Blender/UltraWeb/Toaster: priorizar na matriz, escrever o critério numérico antes, hillclimb com evals, modo sombra, go/no-go registrado e dono."
---

# Fluxo de 5 fases (item novo → padrão)

Origem: resumo de um post de Felipe Salinas sobre como FDEs constroem agentes (não é documento oficial da Anthropic; o método é que é bom). Adaptado ao Ultra Blender em 13/12/2026. Regra em uma frase: **primeiro provar que o item merece ser feito, depois provar que ele merece confiança, e só então ele substitui a ferramenta do Blender.**

Cada item tem uma **ficha** (modelo no fim) gravada em `docs/fichas/<item>.md` no repo ultra-blender e uma linha na tabela de fichas do plano 48 h vigente. Não perguntar ao André qual o próximo passo: a matriz decide.

## Fase 1. Priorizar
1. Dar nota 1 a 5 em **valor** (aproxima as metas do André: render em tempo real nível Unreal, sítio com muitas árvores, Toaster mais rápido que Cycles, MetaBody) e em **viabilidade** (dá para medir com a régua, roda na RTX 5070/16 GB, base aberta pronta, cabe em 1 a 3 rodadas).
2. Quadrante: valor ≥ 4 e viabilidade ≥ 4 = **fazer agora**; valor ≥ 4 e viabilidade ≤ 3 = **pesquisar/fatiar** (quebrar até uma fatia ter viabilidade 4); valor ≤ 3 e viabilidade ≥ 4 = **encaixar** quando sobrar máquina; resto = **backlog** (anotar o motivo, não construir mesmo assim).
3. Formato: passo fixo e sempre igual (exportar, converter, medir, renderizar fila) = **automação determinística** em Rust/`ub`, sem agente. Só vira agente/LLM o que exige julgamento (escolher entre caminhos válidos: diagnosticar regressão, modelar por referência, decidir preset).

## Fase 2. Descobrir e desenhar
1. Estudar como o Blender (e o melhor concorrente, ver skill pesquisa-de-concorrentes) faz hoje: código, parâmetros, onde gasta tempo.
2. Escrever o **critério de aceitação com número ANTES de ver qualquer resultado**, na ficha e no plano: métrica, cena(s) da régua, valor, máquina. Ex.: SSIM ≥ 0,98 vs referência 2048 amostras; tempo ≤ 0,67x Cycles padrão; RAM < 14 GB, VRAM < 11 GB; fps ≥ 30 a 1440p; IoU por item ≥ 0,9. Critério escrito depois do resultado não vale.
3. Definir os **evals**: cenas fixas da régua (E0) + casos escondidos de generalização que o construtor não vê. Script de avaliação pronto (avalia.sh, ub forense) antes do código.

## Fase 3. Construir, avaliar, provar
1. Protótipo mínimo; laço quente em Rust quando medir lento (skill ultra-skill-manager, linha "Otimizar ferramenta").
2. **Hillclimb**: rodar evals → agrupar falhas por TIPO (ex.: escuro por saltos, ruído por clamp, névoa lavada, pose errada) → corrigir só a peça daquele tipo → rodar de novo. Cada tipo de falha resolvido vira linha na skill de lições do domínio (licoes-toaster, recriar-cena-por-item...). Tarefa difícil: duelo Opus × Astra (skill duelo-de-modelos), a vencedora vira base.
3. **Modo sombra**: com o critério batido nos evals, rodar o item AO LADO da ferramenta do Blender nos demo files oficiais e nas cenas reais (nunca no Sítio Cauê), sem substituir nada. Placar por cena (tempo, SSIM, RAM, falhas) em `docs/sombra/<item>.csv`. Mínimo: 1 rodada completa de 6 h ou 10 cenas sem regressão.

## Fase 4. Entrar no ar (go/no-go)
- **Go** só se: critério da Fase 2 batido nos evals E no modo sombra, sem regressão nas outras cenas da régua, números conferidos (superpowers:verification-before-completion). Registrar na ficha: data, commit, números, quem decidiu.
- O que sai para fora do projeto (publicar, PR para autor de terceiro, nuvem paga, trocar padrão no Sítio) pede o ok do André. Virar padrão dentro do Ultra Blender pode ser decidido pela thread dona, com a evidência registrada.
- **No-go**: anotar o tipo de falha que ficou e voltar à Fase 3 ou mandar ao backlog.

## Fase 5. Sustentar
- Todo item no ar tem **dono** (thread ou skill) escrito na ficha.
- O dono roda a regressão da régua a cada rodada de 6/8 h e no fim de cada plano de 48 h; queda abaixo do critério = volta para modo sombra (o padrão anterior volta).
- Expandir aos poucos: primeiro cenas da régua, depois demo files, depois cenas reais grandes.
- Item sem dono degrada em silêncio: na revisão da última hora do plano, listar itens sem dono e dar um.

## Modelo de ficha
```
# <item>
Quadrante: valor X/5, viabilidade Y/5 → fazer agora | fatiar | encaixar | backlog
Tipo: automação determinística | agente
Como o Blender faz: ...
Critério (escrito em AAAA-MM-DD, antes do resultado): <métrica> <valor> em <cenas> na <máquina>
Evals: <cenas fixas> + <casos escondidos>; script: <caminho>
Hillclimb: rodada N — falhas por tipo — correção — números
Sombra: <csv>, de <data> a <data>, resultado
Go/no-go: <data>, <commit>, <números>, <quem>
Dono: <thread/skill>; última regressão: <data> <números>
```
