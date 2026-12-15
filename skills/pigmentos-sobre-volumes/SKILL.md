---
name: pigmentos-sobre-volumes
description: Recriar objetos pintados por Geometry Nodes que levam IDs diferentes em cada família de pinceladas e aparecem por trás de materiais translúcidos.
---

# Pigmentos sobre volumes

Em Gold, do Blender 4.2, o dossiê dos nós de pintura tem caixas de tamanho zero. O grupo de modelagem original traz seis vistas do peixe com profundidades válidas. O passe de IDs mostra o traçado das escamas, mas também substitui por superfícies opacas as placas de luz e as partículas translúcidas. A área de um dos raios sobe de 14.558 pixels no recorte do dossiê para 452.802 no ID.

1. Compare os IDs com as áreas de cada grupo, as caixas e a contagem de instâncias. Separe os objetos de suporte, os traços aplicados e as superfícies translúcidas. Conserve o identificador de cada família de tinta. Um modificador que devolve apenas instâncias pode ter vértices avaliados iguais a zero.
2. Reconstrua em metros os pontos das profundidades ortográficas do suporte. Para cada região pintada obtenha os encontros proximal e distal com o suporte. Complete dados ausentes por vizinhança, filtre ruído e mantenha o verso ao fechar o volume. Procure pele sob a nadadeira em vez de abrir um vão na silhueta do peixe.
3. Trace as curvas a meia altura entre amostras do passe de IDs. Preserve ilhas, fendas e pequenas manchas isoladas. Triangule o domínio dos pigmentos com amostras adicionais nas cristas. Atribua espessura às passadas de tinta no espaço da peça, usando o relevo do suporte e a largura local do traço.
4. A luz varia sobre várias famílias de tinta do corpo. Ajuste coeficientes de funções radiais de suporte compacto em torno dos centros das regiões 3D. Limite a densidade de centros pelo tamanho do detalhe. Compartilhe o campo entre os traços da mesma pele e crie campos próprios para cada nadadeira e olho. Calcule o acabamento das escamas e das pinceladas com posição e normal no shader.
5. As lâminas de luz continuam no mundo com a pose do dump e material translúcido. O recife atrás delas aparece no dossiê e na órbita. Verifique o plano de corte antes de corrigir uma divergência no ID. Em Gold a câmera do Blender começa a 1 m e o UltraWeb a 5 cm. Uma ponta do feixe fica a menos de 84 cm na órbita, sobre parte do coral em leque.
6. Refaça as medições com o mesmo conjunto de objetos nas duas vistas e na imagem. Confira a IoU estrita de cada tinta. A tolerância nas peças finas pode esconder manchas trocadas entre traços vizinhos.

Em `bd/`, use `python3 tools/ab13_42.py --inventario` para a tabela de objetos e áreas. `--proxy` substitui as formas pelas caixas. Sem argumentos o programa reconstrói os volumes, os pigmentos e os coeficientes de luz. Rode `python3 build.py` após cada geração. `--conferir` compara as duas capturas de IDs locais sem tolerância de contorno.
