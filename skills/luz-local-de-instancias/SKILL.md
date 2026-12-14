---
name: luz-local-de-instancias
description: Estimar a iluminação de peças pequenas e sobrepostas quando o dossiê reúne as instâncias e faltam o HDRI e as rampas. Calibrar o material na normal local do sólido.
---

# Luz local de instâncias

Use depois de `recriar-cena-por-item`, `nos-procedurais` e `ajuste-de-instancias-em-duas-vistas`. A técnica serve para uma cena estática com centenas de objetos convexos sob iluminação distante ou oclusão parcial. Ela não recupera um HDRI nem permite mudar a iluminação da cena com exatidão.

1. Rasterize os protótipos com o Z-buffer das duas vistas. Antes de estimar a luz, refaça a pilha de fragmentos na ordem de emissão dos sólidos. Isso torna os empates de profundidade independentes da ordem de otimização. Na vista da foto guarde o índice da instância mais próxima, sua classe e a profundidade recíproca. Calibre cada família somente com amostras em que a classe coincide com o ID da referência. Um erro de oclusão entre a salsa e o arroz pode clarear o talo inteiro.
2. Para cada amostra, calcule o ponto 3D com a câmera do dump. Subtraia o centro da instância, aplique a rotação inversa e desfaça a escala. No modelo elipsoidal normalizado, a direção radial aproxima a normal. Nos outros casos use as normais interpoladas do protótipo.
3. Ajuste a resposta RGB por mínimos quadrados regularizados na base de harmônicos esféricos reais dessa direção. Inclua só o termo ambiente nas peças quase ocultas. Acrescente as ordens 1, 2 e 3 conforme o número de amostras permita. As faces não observadas têm apenas uma extrapolação. Para peças totalmente ocultas use a cor típica do material atenuada pelo ambiente.
4. O plano de corte de uma fruta tem normal constante. Trate a casca e o corte separadamente. Modele nervura, cavidades e sementes por raio e ângulo locais. No prato, estime o perfil da sombra em função da distância aos centros dos alimentos e do ângulo em torno da borda. Mantenha os parâmetros ligados às peças.
5. Em JS, agrupe as instâncias de cada família em uma malha. Use `colors` para transportar a coordenada local e `uvs` para o índice da instância. Passe os coeficientes ao shader via `MP`. O shader dispensa imagens, coordenadas de tela e arquivos externos. A iluminação permanece fixa quando a câmera gira.
6. Compare a IoU estrita após a quantização dos centros. Em macrofotografia a 90 mm, um centésimo de milímetro já desloca a borda de vários grãos. No Chromium de software, ajuste novamente as poses se reduzir o número de faces do protótipo. Compare também a prancha e o tempo por quadro. A amplitude das nervuras e o serrilhado das folhas podem reduzir o SSIM apesar de uma boa identificação dos materiais.

## Efeito no Taco Rice

A primeira tentativa usava a cor típica de cada ingrediente e uma direção de luz comum. O SSIM foi 0,3253. Ajustar a luz por peça elevou o SSIM a 0,5903. Os pedaços visíveis ainda eram arredondados demais e as nervuras competiam com a luz difusa. Reduzir o tamanho dos lóbulos, a amplitude da textura e o número de faces de cada grão, com novo ajuste das poses, levou a 0,7045. O custo das três versões também variou com a carga do Chromium.

## Repetir o caso Taco Rice

Em `bd/`, use Python com NumPy, SciPy, OpenCV e g++ com C++17, em CPU little-endian. O comando de autoria substitui somente a seção de dados de `scenes/taco-rice_geometry-nodes_demo-scene_by_sakura.js`. A ordem das propostas pode variar com a versão do compilador, a CPU e a biblioteca padrão. Para repetir a medição da cena entregue, comece em `build.py`. Para conferir a autoria sem substituir a cena, use `python3 tools/ab10_taco.py --output /tmp/taco.js` e compare os dois arquivos.

```bash
python3 tools/ab10_taco.py
python3 build.py
export BD_SWIFTSHADER=1
id=taco-rice_geometry-nodes_demo-scene_by_sakura
node tools/shot.mjs "$id" 2.9583 --idpass 1
python3 tools/item_score.py --id "$id" --ref "ref/$id/idpass_f72.png" --web "shots/$id/id_t2.9583.png"
node tools/shot.mjs "$id" 2.9583 --idpass 1 --orbit 20 --odist 1.0391
python3 tools/item_score.py --id "$id" --ref "ref/$id/idpass_o20_f72.png" --web "shots/$id/o20_id_t2.9583.png" --web-ids "shots/$id/o20_ids_web.json" --tag o20
node tools/shot.mjs "$id" 2.9583
python3 tools/score.py --id "$id"
```
