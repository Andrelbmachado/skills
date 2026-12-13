---
name: ultra-skill-manager
description: Use no início de qualquer tarefa do UltraWeb ou Ultra Blender (cena, modelo, material, render, comparação de modelos) para escolher e invocar, em ordem, as skills certas e registrar a lição no fim.
---
# Ultra skill manager

Skill que chama outras skills. Antes de agir, classifique a tarefa e invoque as skills na ordem; se uma skill listada não existir, siga o resumo dela abaixo.

| Tarefa | Skills, em ordem |
|---|---|
| Recriar cena/demo de referência | recriar-cena-por-item → code-modelator → (materiais) presets por categoria |
| Geometry Nodes e shaders | recriar-cena-por-item → nos-procedurais → perfis-com-profundidade ou casco-visual-dossier para peças ocultas |
| Distribuição de instâncias | nos-procedurais → grade-por-profundidade para grades, particulas-em-disco para emissores planos, instancias-por-normais para sólidos repetidos ou ajuste-de-instancias-em-duas-vistas para dispersão no terreno |
| Vinheta física e abertura da câmera | vinheta-optica-abertura → recriar-cena-por-item para medir o filtro e a cena |
| Modelo orgânico (criatura, planta, corpo) | code-modelator (silhueta → esqueleto → inflar → detalhes) → recriar-cena-por-item (medição) |
| Material / render | presets por categoria (metal, vidro, líquido, madeira, pele, pelos) → medir SSIM por esfera de teste |
| Comparar modelos (Opus × GPT/Astra) | mesma tarefa, mesmo ponto de partida, mesmo limite; medir no mesmo navegador; vencedora vira base |
| Otimizar ferramenta | implementar e medir → portar o laço quente para Rust → medir de novo |

## Depois de toda atividade
1. Comparar resultado com a meta (gate por item, SSIM, tempo, tokens).
2. Se alguém perdeu ou errou: escrever a causa em uma frase e **criar ou atualizar uma skill** com a regra que evita o erro (ex.: recriar-cena-por-item nasceu do A/B de 12/12).
3. Acrescentar a nova skill na tabela acima, para ser invocada automaticamente da próxima vez.
