---
name: ultra-skill-manager
description: Use no início de qualquer tarefa do UltraWeb ou Ultra Blender (cena, modelo, material, render, comparação de modelos) para escolher e invocar, em ordem, as skills certas e registrar a lição no fim.
---
# Ultra skill manager

Skill que chama outras skills. Antes de agir, classifique a tarefa e invoque as skills na ordem; se uma skill listada não existir, siga o resumo dela abaixo.

**Sempre, em toda tarefa num repo:** `guias-ia-rotina` no início (AGENTS → CONSTRAINTS → topo do HANDOVER) e no fim (HANDOVER, DECISIONS, lições). Repo sem `AGENTS.md`: `guias-ia-repo` primeiro. Com gerente Opus + operários Sonnet, só o gerente lê o pacote inteiro e escreve HANDOVER/DECISIONS; cada brief leva as linhas do CONSTRAINTS que valem para aquela parte.

**Sempre, em todo projeto:** `troca-de-conhecimento` no início (caixa de entrada do projeto; sem ficha, criar) e a cada etapa terminada (entregar aos outros projetos o que foi provado).

| Tarefa | Skills, em ordem |
|---|---|
| Recriar ou reparar cena/demo com o Opus | metodo-astra-para-opus → recriar-cena-por-item → (técnica do tipo de item, abaixo) |
| Recriar cena/demo de referência | recriar-cena-por-item → code-modelator → (materiais) presets por categoria |
| Demo com Shader ou Geometry Nodes | recriar-cena-por-item → nos-procedurais → casco-visual-dossier se houver malhas de perfil desconhecido |
| Cubos e esferas distribuídos sobre um perfil ou volume | recriar-cena-por-item → nos-procedurais → instancias-por-normais |
| Point Instance em curvas ou em grades do Blender 2.93 | recriar-cena-por-item → nos-procedurais → instancias-em-curva ou instancias-grade-legada |
| Ondas e gotas em uma grade | recriar-cena-por-item → perfis-com-profundidade → eixo-medial-e-relevo |
| Faixas separadas com deslocamento pela normal | recriar-cena-por-item → perfis-com-profundidade → faixas-por-paralaxe |
| Correntes e sombras de arame | recriar-cena-por-item → elos-e-sombras |
| Muitas peças da mesma cor em um grupo do dossiê | casco-visual-dossier → segmentar-grupos-por-caixas |
| Objetos em contato com materiais distintos em um grupo | casco-visual-dossier → segmentar-volumes-por-material |
| Instâncias parcialmente submersas em um recipiente | perfis-com-profundidade → instancias-sobre-liquidos |
| Luz em conjuntos de instâncias sobrepostas | nos-procedurais → luz-local-de-instancias |
| Grease Pencil sobre edifícios e veículos | recriar-cena-por-item → tracos-gp-sobre-volumes |
| Grease Pencil sobre partes articuladas | recriar-cena-por-item → tracos-em-planos-articulados |
| Tecido inflado ou almofada sem vista inferior | perfis-com-profundidade → volume-de-espessura-quadratica |
| Modelo orgânico (criatura, planta, corpo) | code-modelator (silhueta → esqueleto → inflar → detalhes) → recriar-cena-por-item (medição) |
| Objeto bilateral sem vistas ortográficas | recriar-cena-por-item → secoes-por-tangencia |
| Displace em grade com Sky Texture e sombras rasantes | recriar-cena-por-item → perfis-com-profundidade → sol-rasante-no-relevo |
| Bordado e ilha UV com arestas tubulares | recriar-cena-por-item → nos-procedurais → reticula-uv-por-perfis |
| Fagulhas de plasma, vidro ou tecido em simulação | recriar-cena-por-item → perfis-com-profundidade → fagulhas-por-inercia |
| Gramado com Point Instance em relevo | recriar-cena-por-item → nos-procedurais → ajuste-de-instancias-em-duas-vistas → tufos-em-terreno |
| Pelagem sem curvas-guia no dossiê | recriar-cena-por-item → nos-procedurais → mechas-por-cristas |
| Peças em repouso e esculpidas com textos pequenos | recriar-cena-por-item → perfis-com-profundidade → tecidos-e-letreiros |
| Esculturas e faixas grossas sobrepostas com seis vistas | recriar-cena-por-item → perfis-com-profundidade → secoes-por-fusao-ortografica |
| Lona delgada com planta esparsa | recriar-cena-por-item → perfis-com-profundidade → lona-por-quatro-bordas |
| Fios de cabelo sem guias no dossiê | recriar-cena-por-item → perfis-com-profundidade → fios-por-estereo |
| Árvore sem folhas e fagulhas em duas vistas | recriar-cena-por-item → perfis-com-profundidade → galhos-por-eixo-e-paralaxe |
| Olhos ou lentes inclinadas junto ao suporte | recriar-cena-por-item → perfis-com-profundidade → lentes-por-tangencia |
| Penteados com bustos instanciados e letras no plano | recriar-cena-por-item → nos-procedurais → perfis-com-profundidade → penteados-por-secoes |
| Chapas agrupadas com encaixes e oclusões | recriar-cena-por-item → casco-visual-dossier → perfis-com-profundidade → chapas-por-secao-e-visibilidade |
| Vale com vegetação sobre uma grade e câmera presa a um osso | recriar-cena-por-item → perfis-com-profundidade → tufos-em-terreno → grade-por-inversao-baricentrica |
| Folíolos repetidos e galhos com oclusões | recriar-cena-por-item → perfis-com-profundidade → folhagem-por-copias |
| Pedras e montanhas instanciadas junto ao solo | recriar-cena-por-item → perfis-com-profundidade → segmentar-grupos-por-caixas → relevo-por-contatos |
| Nuvem 4D sem atributos de pontos no dossiê | recriar-cena-por-item → nos-procedurais → splats-por-paralaxe |
| Interior com estantes, almofadas e esquadrias | recriar-cena-por-item → perfis-com-profundidade → marcenaria-por-secoes |
| Peças de muitas escalas em dossiês agrupados e parcialmente oclusos | recriar-cena-por-item → casco-visual-dossier → perfis-com-profundidade → casco-por-oclusao |
| Arquipélago com água rasa sob um plano de névoa | recriar-cena-por-item → casco-visual-dossier → perfis-com-profundidade → pigmentos-e-bancos-de-areia |
| Almofadas e armações em contato com estofados | recriar-cena-por-item → casco-por-oclusao → encaixes-de-estofados |
| Aquarela em suportes translúcidos e traços no passe de IDs | recriar-cena-por-item → tracos-gp-sobre-volumes → perfis-com-profundidade → aquarela-gp-por-paralaxe |
| Folhagem suspensa com emissores sem posições individuais | recriar-cena-por-item → nos-procedurais → perfis-com-profundidade → foliolos-por-esferas-mediais |
| Ramos e ferragens entre sólidos opacos em dois enquadramentos | recriar-cena-por-item → casco-por-oclusao → secoes-com-oclusores |
| Folhas e pétalas em trepadeiras e emissores elipsoidais | recriar-cena-por-item → nos-procedurais → perfis-com-profundidade → trepadeiras-por-paralaxe |
| Módulos de pedras repetidos sobre a rua | recriar-cena-por-item → perfis-com-profundidade → relevo-por-contatos → calcamento-por-copias |
| Rodas com raios finos que se cruzam | recriar-cena-por-item → perfis-com-profundidade → raios-cruzados-por-consenso |
| Material / render | presets por categoria (metal, vidro, líquido, madeira, pele, pelos) → medir SSIM por esfera de teste |
| Comparar modelos (Opus × GPT/Astra) | mesma tarefa, mesmo ponto de partida, mesmo limite; medir no mesmo navegador; vencedora vira base |
| Criar/revisar guias de IA do repo (AGENTS, CONSTRAINTS, ARCHITECTURE, DECISIONS, HANDOVER, DEPENDENCIES, MODELS, MENTAL-MODEL, CHECKLIST) | guias-ia-repo → checar_guias.sh → guias-ia-rotina |
| Item novo (ferramenta, comando, agente) | fluxo-5-fases → (domínio) → guias-ia-rotina (DECISIONS + HANDOVER) |
| Otimizar ferramenta | implementar e medir → portar o laço quente para Rust → medir de novo |

## Depois de toda atividade
1. Comparar resultado com a meta (gate por item, SSIM, tempo, tokens).
2. Se alguém perdeu ou errou: escrever a causa em uma frase e **criar ou atualizar uma skill** com a regra que evita o erro (ex.: recriar-cena-por-item nasceu do A/B de 12/12).
3. `guias-ia-rotina` (fim): entrada no HANDOVER, linha no DECISIONS se escolheu caminho, guia que ficou falso corrigido.
4. Acrescentar a nova skill na tabela acima, para ser invocada automaticamente da próxima vez.
