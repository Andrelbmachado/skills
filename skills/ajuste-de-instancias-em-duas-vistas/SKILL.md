---
name: ajuste-de-instancias-em-duas-vistas
description: Recriar distribuições de Geometry Nodes quando o dump informa os protótipos e as quantidades, mas omite as transformações. Ajustar sólidos completos às duas vistas de IDs com apoio na profundidade e nas normais do dossiê.
---

# Ajuste de instâncias em duas vistas

Use depois de `recriar-cena-por-item` e `nos-procedurais`, quando vários milhares de instâncias diferentes compartilham poucos protótipos. É preciso conhecer a escala das vistas ortográficas, a pose real da câmera e o pivô da órbita. Se o nó de distribuição e a semente forem suficientes para recuperar as poses exatas, prefira reproduzir o nó.

## Construção

1. Siga as ligações até Group Output e identifique os objetos usados em cada Point Instance. Confira as áreas dos IDs nas duas vistas. Em `pebble_scattering`, três dos sete modelos de pedra participam da dispersão.
2. Separe o suporte das peças na planta do dossiê. Um ponto do solo prevê a altura dos vizinhos pelo seu plano tangente. Quando só um ou dois vizinhos têm profundidade compatível, há uma descontinuidade. Rejeite a amostra e estime a superfície sob a peça prolongando os planos dos vizinhos válidos.
3. Reconstrua cada protótipo uma vez. Converta pixels válidos de todas as vistas ortográficas em pontos 3D relativos ao centro do objeto. Para formas convexas, intercepte o casco convexo com raios quase uniformes na esfera, depois triangularize o casco reduzido. Para concavidades, use a interseção de volumes da skill `casco-visual-dossier`.
4. Encontre máximos locais da transformada de distância em cada ID. Comece pelas regiões maiores. Em cada região proponha posições próximas ao relevo, rotações e escalas uniformes compatíveis com a classe. Projete o mesmo protótipo nas duas câmeras e compare os IDs após o teste de profundidade.
5. Mantenha uma lista de fragmentos por pixel nas duas vistas. Ao modificar uma instância, remova seus fragmentos e recupere a superfície anterior. Aceite a proposta se reduzir o erro total, incluindo penalidades por criar instâncias e afastá-las do solo. Atribua mais peso às classes menores quando uma classe dominante esconder seus erros.
6. Repita a busca nas áreas ainda sem explicação. Em um aglomerado denso, a transformada de distância tem muito menos máximos do que há pedras. Só o ajuste dos candidatos iniciais deixou os seixos médios abaixo de 0,82 nas duas vistas. Testar apoios nos resíduos recuperou a classe.
7. Guarde os protótipos, o relevo e as transformações em coordenadas de mundo. Use os mesmos sólidos na imagem e no ID pass. Meça novamente depois de quantizar os dados. O placar estimado pelo ajuste não inclui a precisão do WebGPU nem a classificação de peças finas de `item_score.py`.

Para o Chromium por software, passe de 50 vértices e 96 faces por protótipo a 14 vértices e 24 faces se o custo do quadro ficar alto. Ajuste novamente as transformações depois da simplificação. Meça primeiro em resolução nativa. Ao testar o redimensionamento interno do UltraWeb, ajuste tanto a propriedade `ctx.world.settings.render.up` quanto `ctx.R.setUpscale`. A sincronização do editor lê a primeira e pode desfazer uma chamada isolada à segunda. Confira a resolução interna efetiva e o adaptador no arquivo `shot.json`.

As duas projeções restringem a geometria, mas não determinam todos os centros nas zonas ocultas. O número de instâncias reconstruídas para o enquadramento pode diferir do total da cena Blender. As duas vistas usadas no ajuste não são uma terceira vista de validação independente.

## Reproduzir o caso dos seixos

Em `bd/`, use Python com NumPy, SciPy e OpenCV e um compilador g++ C++17 em CPU little-endian. O primeiro comando grava uma variante de auditoria em `/tmp`. Para atualizar os dados da cena, omita `--output`. Um ciclo de autoria depende da CPU e das versões do compilador e das bibliotecas. A versão em JS já traz as transformações e dispensa essa etapa ao renderizar.

```bash
python3 tools/ab6_pebbles.py --cycles 16 --output /tmp/pebble_scattering.js
python3 build.py
export BD_SWIFTSHADER=1
id=pebble_scattering
node tools/shot.mjs "$id" 5 --idpass 1
python3 tools/item_score.py --id "$id" --ref ref/$id/idpass_f121.png --web shots/$id/id_t5.png
node tools/shot.mjs "$id" 5 --idpass 1 --orbit 20 --odist 2.2482
python3 tools/item_score.py --id "$id" --ref ref/$id/idpass_o20_f121.png --web shots/$id/o20_id_t5.png --web-ids shots/$id/o20_ids_web.json --tag o20
node tools/shot.mjs "$id" 5
python3 tools/score.py --id "$id"
```
