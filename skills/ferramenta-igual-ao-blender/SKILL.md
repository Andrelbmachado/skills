---
name: ferramenta-igual-ao-blender
description: Use ao recriar em código (Rust/WASM/WGSL/JS) uma ferramenta ou operação do Blender (malha, UV, modificador, denoiser, path tracer, pincéis de escultura, Geometry Nodes, compositor) que precisa dar o mesmo resultado e ser mais rápida.
---

# Ferramenta igual ao Blender

Nasceu dos A/B de 12–13/12 no UltraWeb (Opus 5.5 x GPT 6.3 Astra): edição de malha rodada 1 (15/15 os dois), rodada 2 de generalização (Astra 17/17, Opus 16/17) e denoiser (Opus reimplementou o OIDN em Rust e passou o OIDN em SSIM e velocidade). Siga na ordem.

## 1. Referência antes do código
- Gere as referências no próprio Blender 5.3.1 (`-b --factory-startup --disable-autoexec`) com bmesh.ops, modificadores ou Cycles, gravando entrada, saída e meta.json (contagens, tempo do Blender).
- Grave coordenadas com precisão float32 completa (`%.9g`, nunca `%.6f`): vários desempates do Blender dependem dos bits (triangulação de polígono regular, dissolve na icosfera).
- EXR multicamada do Blender 5.x: cada passe é uma SUBIMAGEM. No OpenImageIO, `read_image(subimagem, mip, ...)`; ler com `read_image(0, ...)` devolve sempre a primeira camada e corrompe albedo/normal. Confira md5 das entradas antes de publicar: arquivos diferentes não podem ter o mesmo hash.
- Juiz automático: malha = V/F/E iguais + Chamfer <= 1e-4 + Hausdorff <= 1e-3; imagem = SSIM/PSNR na imagem exibida contra referência de muitas amostras, com o OIDN do Blender como linha de base.
- Já na rodada 1, inclua casos escondidos de generalização: outras malhas, seleções explícitas (índices de face, pares de vértices), outros parâmetros, uma cena de imagem que o implementador não vê. Sem isso os dois modelos fixaram a seleção no código.

- Antes do código, siga a skill fluxo-5-fases: ficha com critério numérico escrito antes do resultado, conjunto escondido, modo sombra e go/no-go registrado.
- Conjunto escondido NÃO pode estar no gerador do repo: na escultura as malhas "ocultas" estavam no gen_sc.py e o construtor validou nelas. Gere o oculto com um script fora do repo (malhas, vista e parâmetros novos).
- Operadores interativos do Blender (sculpt.brush_stroke) rodam sem tela só com janela: `xvfb-run -a -s "-screen 0 1280x800x24" blender --gpu-backend opengl --factory-startup --python ...`, timer como gerador (`yield 0.3` entre mudar vista/modo e o traço, senão a matriz da vista fica velha) e `override_location=True` (sem isso o toque usa location (0,0,0) e não move nada). O caminho exec dá 1 toque por amostra e usa o tamanho UNIFICADO da cena (100 px de diâmetro), não o `size` do pincel: grave o que o Blender realmente usou.
- Path tracer: exporte com `bmesh.ops.triangulate(quad_method='FIXED', ngon_method='EAR_CLIP')` (é a diagonal que o Cycles usa; BEAUTY muda normais de faceta em quads não planos e o seu render perde do Cycles por culpa do exportador). Meça os tempos do Cycles com a máquina livre (3 Blenders juntos inflaram 2–4x). Juiz "mesmo tempo": SSIM no orçamento = tempo do Cycles com 16/64 amostras e `vezes_cycles` pela curva log das amostras; brilho médio da imagem longa contra a ref pega viés.

## 2. Implementar
- Leia os arquivos de referência pequenos e o script gerador antes de escrever. Faça tudo de uma vez e rode o juiz cedo; depure só o que falha.
- Critério do Blender lembrado pela metade é a causa nº 1 de erro. Compare escolha a escolha com a referência (qual diagonal em cada quad: teste de dobra 3D antes da regra área/perímetro, empate vai para 1-3) num script Python rápido antes de mexer no Rust.
- Testes de lado/sinal do Blender são em float32, epsilon 0, normal sem normalizar (bisect).
- Não declare um empate "impossível de desempatar" antes de tentar a ordem de criação do BMesh derivada do arquivo de entrada: no dissolve_ico o Opus desistiu e a Astra acertou.
- Normais de camada (solidify): ponderar pelo ângulo do canto, não média simples.
- Bevel em vértices com mais de 3 arestas: cuidado com a ordem dos segmentos; teste milhares de combinações.
- Construção geométrica: confira 1–2 vértices da referência num script antes de codar. Pontos a 29,96° em vez de 30° = interpolação linear + projeção, não arco.
- Proibido calibrar constante olhando a referência. Derive a fórmula e prove num caso fora do teste.
- Rode uma varredura de validade além do juiz (manifold, orientação, Euler, NaN, área zero): o juiz de distância não vê faces invertidas.
- Denoiser: reimplementar a rede pública do OIDN (pesos Apache-2.0 de RenderKit/oidn-weights) dá o resultado do Blender bit a bit se processar a imagem de baixo para cima como o Blender. Duas passadas (normal + espelhada) passam o OIDN sem ajuste por cena.

- Denoiser, placar final (13/12, mesma CPU, 3 cenas): Astra venceu por pontos (1,5x mais rápida que o Opus e melhor nas 2 cenas públicas), mas ficou abaixo do OIDN na cena escondida (0,99193 x 0,99203) porque trocou as redes auxiliares do OIDN por um pré-filtro feito à mão. O Opus, que usou o pipeline exato do OIDN, passou o OIDN nas 3. Regra: heurística própria no lugar de uma etapa treinada só vale se passar na cena escondida.
- Pesos de rede embutidos no HTML pesam (+9 MB com o OIDN large); carregar preguiçosamente e avaliar quantização medindo SSIM.

- Pincéis de escultura (Opus, 13/12, 36/36 exatos no cego): normais de vértice não atualizam durante o traço; pincéis Draw/Inflate/Blob acertam o raio na malha ORIGINAL; o raio do raio de mouse é recortado à caixa da malha (que só atualiza do 2º toque); força = força²·pressão na maioria (Grab usa força linear); Layer guarda fator por vértice; Elastic Grab = Kelvinlet regularizado em 3 escalas. Descubra cada regra com um toque isolado e mínimos quadrados, sem ler o código GPL.
- Path tracer (Opus, 13/12, 2–4x o Cycles no mesmo tempo): NEE+MIS, ReSTIR DI só com mais de 1 emissor (com 1 luz piora), grade espacial de luzes (metade potência global, metade potência/d²), BVH de 4 filhos com SSE, Sobol em tabela. Bugs de viés achados no modo sombra: raio de sombra que para eps antes da amostra deixa vazar a face de trás da luz; triângulo esférico (Arvo) degenera quando o ponto é coplanar à luz (use área).

- Geometry Nodes (Opus, 13/12, cego 13/13 em forma): exporte a árvore inteira (props + sockets com identifier + ligações) e a malha avaliada (`to_mesh` do objeto avaliado; sempre terminar em Realize Instances / Points to Vertices). Juiz em dois níveis: exato (índices) e forma (contagens + Hausdorff, ordem livre). Primitivos bit a bit exigem a mesma aritmética float (ângulo somado no cilindro, multiplicado no círculo). Quad dividido 0-2 (1-3 só se côncavo) e n-gono por recorte de orelhas. Casco convexo do Blender = btConvexHullComputer do Bullet em double. Subsurf = patches adaptativos do OpenSubdiv (Gregory, isolamento 3; Apache-2.0). Ruído = kernel do Cycles (Apache-2.0) + lookup3. Booleano exato: winding number; ordem de saída ainda difere.
- Rodada 1 reprovada no cego é normal: agrupe as falhas por tipo e mande ao construtor só a descrição dos tipos (não os arquivos do cego), para o cego continuar valendo na reavaliação.

- Compositor 5.x (Opus, 13/12, cego 14/14): árvore em `scene.compositing_node_group` (grupo com Group Output), render de cena vazia com `compositor_device='CPU'`; tempo do compositor = render com a árvore − render com passagem direta; meça em 4K (480x270 fica em décimos de ms). Mix no compositor é ShaderNodeMix: ligue as entradas RGBA e use a saída RGBA (outputs[0] é a de float). Exporte `mapping` (curvas) e `color_ramp` à parte: são ponteiros. Modelos achados: Bloom = pirâmide de Jimenez com média de Karis; Fog Glow = PSF fotópica de Spencer 1995 (Low/Medium = média de blocos); Lens Horizontal = R em x+5·disp, B em x−5·disp.

- Seleção/Edit Mode (Opus, 13/12, escondido 19/19, 18 exatos, ~40 min): grave cada caso como JSON com a entrada na ordem do BMesh, seleção inicial, histórico de seleção e elemento ativo; compare a seleção por índice quando a topologia não muda e por coordenada quando muda. Operadores que precisam de histórico (select_axis, merge FIRST/LAST, shortest_path) falham sem `bm.select_history`. Ordem de índice depois de operações destrutivas = simular a reutilização de slots livres do BMesh. select_random do Blender é reproduzível (gerador + embaralhamento). Escolha limiares que não selecionem quase tudo (FACE_AREA 0,2 no macaco = 498/500 faces: caso inútil) e confira que nenhum caso é identidade antes de publicar.

- Grease Pencil 5.3 (Opus, 13/12, escondido 19/20, renders 60-75x o Eevee): pela API Python o preenchimento NÃO vem do material (show_fill/show_stroke estão obsoletos): é do traço, `fill_id != 0` liga e `hide_stroke` esconde a linha; `start_cap/end_cap` são inteiros (0 redondo, 1 plano); depois de escrever pontos chame `drawing.tag_positions_changed()`; camada com `use_lights=False` para cor chapada. Eevee roda na nuvem com `apt install libegl1 libegl-mesa0 libgl1-mesa-dri`. Juiz de imagem para traços finos: SSIM sozinho aprova imagem vazia (0,98); exija também erro <= 5% do erro de uma imagem só com o fundo. Medições do construtor: raio em px = r·largura/ortho_scale (perspectiva: foco_px/profundidade de vista), suavidade = smoothstep((1-d/r)^(10s)), traço não escurece a si mesmo (união), tudo linear com sRGB no fim, DOTS espaçados s+r_k+r_{k+1} em espaço do mundo, grupo de preenchimento usa o material do 1º traço. Noise do GP: gerador não identificado.

- Deformadores e rig (Opus, 13/12, escondido 15/16, ~20x): exporte a `matrix_world` só DEPOIS de `view_layer.update()` (mudar loc/rot/esc não atualiza a matriz na hora; o construtor teve de refazê-la). Para skinning use pesos definidos por fórmula no gerador e grave-os na entrada. Achados: Lattice prende vizinhos na borda da grade; Simple Deform divide o fator pelo intervalo dos limites; IK legado fica exato limitando o erro do alvo a extensão/(2·ossos); pesos automáticos = Laplaciano cotangente por área, quads cortados na diagonal 0–2, só faces da frente bloqueiam visibilidade, corte <0,025 e rampa 2·(w−0,025) até 0,05.

- Curvas/booleano/decimate (Opus, 13/12, NO-GO após 3 rodadas, escondido 7/12): curva->malha sai exata (Bézier em f32 por diferenças progressivas, preenchimento 2D por scanline). Booleano EXACT exige predicados exatos (orient3d com fallback de precisão arbitrária) e o operando é levado ao espaço do objeto em float32; sem isso a fusão por tolerância junta vértices que o Blender separa. Decimate COLLAPSE e DISSOLVE dependem da ordem do heap do Blender e não saíram por dedução: num A/B novo, separe-os e gere mais casos simples (poucas arestas) para isolar a ordem. Limite de 3 rodadas por A/B; depois de usar o escondido no hillclimb, qualquer nova tentativa precisa de conjunto escondido novo.

- A/B 11 multires/dyntopo (GO, 9/10 escondido): dyntopo não é exato (ordem do BMesh), então o juiz mede nº de vértices ±20 %, aresta média ±15 % e distância ao vértice mais próximo (média ≤0,25 aresta, p95 ≤1). Ponha no escondido uma VISTA GIRADA e uma malha de poucos vértices (cubo): o espelho "no eixo Y do objeto" e "no ponto de saída do raio" empatam na vista frontal da esfera e só se separam aí. Quads do flood: diagonal "beauty". Multires de topo depois de subdividir não é o nível antigo; sobrou como pendência.

- A/B 12 curvas+booleano (retomada do NO-GO do A/B 10, GO 10/12 no escondido NOVO): quando o escondido mostra um tipo de falha que o público não cobre, gere CASOS DE TREINO públicos do mesmo tipo (fora do critério, outras formas) e mande ao construtor; sem referência ele só chuta. Booleano EXACT: limpar a matriz do operando (|x|, |x-1| < 1e-6 viram exatos), dissolver vértice de valência 2 com dobra < ~0,8°, triangular a face original (quad 0-2, n-gono por ear clipping par) e reunir. Curva cíclica: distribuir o ângulo de fechamento do transporte paralelo ao longo do laço.

- A/B 13 Decimate (GO 8/8 no escondido novo): quando o resultado depende da ORDEM interna do Blender (heap, arestas), exporte essa ordem na entrada (me.edges) em vez de deixar o construtor adivinhar por primitiva: um importador real também a teria. Para COLLAPSE o juiz é por tolerância (contagens ±1 %, Hausdorff ≤0,05, média ≤0,005), mas imitar a estrutura do BMesh (sentido v1/v2, ordem das listas de arestas/faces, normal da peça mantida, diagonal beauty em f32) acabou dando saídas exatas. DISSOLVE: o passo de vértices pula quem degeneraria a face.

- A/B 14 Knife Project/Bisect (GO 9/10 + cego extra 5/5): knife_project precisa de xvfb, cortador só de arestas selecionado DEPOIS de entrar no Edit Mode do alvo (senão entra junto e dá "No other selected objects"), e o cortador no plano z=0 quando a vista é girada. NUNCA cite parâmetros (centro, raio) de um caso escondido no brief do hillclimb, só o tipo; e não deixe o construtor ver a pasta de saídas do escondido. Se vazou, rode um cego EXTRA novo antes do GO.

## 3. Medir velocidade de forma justa
- Mesma máquina, melhor de N, sem E/S. A VM varia ~30%: diferença menor é empate.
- O tempo do bmesh.ops inclui a chamada Python (alguns µs): em malhas minúsculas o "vezes" fica inflado. Meça também 100k+ faces.
- Diga quando a velocidade depende da CPU (ex.: AMX bf16 da nuvem não existe nos PCs domésticos).
- Rust: tabela de arestas em buckets por vértice, nada de alocação no laço de faces, sem clone desnecessário, loads alinhados só em memória alinhada.

## 4. Fechar a rodada
- Placar, vezes por caso, minutos, tokens, erros de cada lado em uma frase.
- O vencedor vira base; o outro recebe o adendo com onde errou. Acrescente aqui a regra nova e publique no repo de skills.
