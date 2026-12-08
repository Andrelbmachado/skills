---
name: melhorador-de-projetos
description: Use quando André pedir para melhorar, otimizar, deixar mais realista, mais rápido ou "100%" um projeto, software, render 3D ou linguagem/implementação existente. Ciclo medir → criticar contra lista humana → corrigir → retestar, com decisão de linguagem (Python/Rust) por medição.
---

# Melhorador de projetos e softwares

## Ciclo (repita até a lista passar inteira)
1. **Medir o atual.** Tempo, tokens (regra de métricas), qualidade objetiva (testes, PSNR, ruído) e uma nota humana honesta (ex.: "60% realista").
2. **Criticar pelo olho do usuário, não do computador.** Monte uma lista de sinais concretos de "falso/ruim" para o domínio. Para render 3D, use a seção "Ultra-realismo" da skill `render-3d-obra`. Cada crítica do André vira um item verificável da lista.
3. **Corrigir pelo maior defeito primeiro.** Um commit por defeito. Diff pequeno, sem reescrever tudo.
4. **Conferir barato antes do caro.** Exemplos: Solid View antes do Cycles, teste em baixa resolução antes do Full HD, teste unitário antes do e2e. Olhe a imagem ou a saída de verdade. Nunca afirme que está certo sem ver.
5. **Retestar no alvo real** (ex.: Dell G3 com a GPU) e medir o tempo de novo.
6. **Registrar a lição** (Experience Reflector): pegadinha comprovada → skill do domínio. Resultado → doc do projeto.

## Trocar de linguagem (Python → Rust/C++)
Só com medição. Faça um perfil, ache o gargalo e escreva um microbench da mesma rotina nas duas linguagens. Troque somente se o ganho for maior que 2× **e** a rotina pesar mais de 20% do tempo total. Exemplo: no Ultra Blender, o autotune em Rust não ganhou nada, porque o tempo é do Cycles.

## Pipeline "imagem → 3D" (quando o pedido envolver foto de referência)
Siga `docs/ultra-realismo-imagem-para-3d.md` do Ultra-Blender, nesta ordem:
1. Silhueta, profundidade, normais e classificação.
2. Material e luz em JSON.
3. Blueprint de 5 vistas pelo Codex.
4. Textura Full HD.
5. Modelagem com geometry nodes.
6. Costuras e UV.
7. PBR completo.
8. Crítica de luz.
9. Lista humana.

Baixar modelos ou texturas (Depth Anything, CLIP, Poly Haven) exige OK explícito do André.

## Entrega
Imagem ou resultado atual, tempo medido, o que mudou (defeito → correção) e o que ainda falta para 100%.

## Lições comprovadas (Ultra Blender, 08/12)
- Textura pelo Codex: `codex exec --skip-git-repo-check --sandbox workspace-write --json "<prompt de albedo seamless, luz plana>"` dentro da pasta de saída. Sem `workspace-write` ele gera em `~/.codex/generated_images/` mas não consegue salvar. ~40 s, ~77 mil tokens de entrada (a maior parte em cache). Registre com `log-metrics.sh`.
- Ciclo fechado foto × render (comparar a cor média do objeto e corrigir o albedo; com AgX use passo ao quadrado) converge em 2 a 3 voltas.
- Close-up é obrigatório na crítica: a vista geral escondeu anéis de madeira no tecido e o piso com efeito "cotelê".
- Toda mudança de luz ou geometria precisa de uma checagem automática que falhe alto (ex.: `CONFERE sol_pela_janela_pct`), porque erro de sinal não gera exceção.
- Teste com entrada realista, não só sintética: foto de produto gerada pelo Codex (30–40 s) expôs 5 falhas que a foto renderizada do próprio gerador escondia (sheen branco, verniz azulando a calibração, sombra do chão entrando na silhueta, altura em vista 3/4, pés claros).
- Calibração de cor: quando um canal chega a zero e o render segue claro naquele canal, o excesso é reflexo neutro (verniz, sheen); reduza coat/sheen em vez de insistir no albedo. Sheen de tecido tem a cor do fio (Sheen Tint).
- Medidas na silhueta: filtre pixels cinza (saturação < 0,08) antes de contar trechos, senão a sombra no chão vira "corpo" do objeto.
- Defeito estranho (faixa preta, mancha): ache o objeto com ray_cast da câmera pelo pixel antes de mexer em material.
- Ângulo da câmera pela foto: varra elevação × azimute com renders de 1 amostra (128 px, alfa), compare máscaras recortadas na própria caixa e BORRADAS (IoU puro é ruído com pés finos). Só aceite câmera alta com pico claro (+0,08 sobre a baixa); cadeira dá nota plana, mesa dá pico. Lente 85 mm (foto de produto); 50 mm abre os pés.
- Sheen de tecido com textura tingida: a cor do fio é a cor FINAL (tinta × média da textura), não a tinta; a tinta compensa o amarelado da textura e sai rosada nas bordas.
- Pés escuros com verniz refletem o estúdio e saem cinza: madeira escura sem coat.
- Heurística que só um caso do teste justifica (ex.: pé em bloco) deve ser limitada a esse tipo, e o teste de regressão de todas as fotos roda a cada mudança (a poltrona virou pé de bloco ao mexer no sofá).
- Exponha o estúdio ANTES de calibrar cor: renderize um cartão cinza 18% (override de material) e leve a mediana exibida a ~0,46. Sem isso o estúdio estourava em branco e a calibração escondia o erro escurecendo o albedo ~8×.
- Tinta × textura: divida pela média linear real da textura (medida), não por um valor suposto; com teto de 1 o albedo máximo ficava em 0,2.
- Calibração que oscila (0,80 ↔ 0,67): expoente do passo por canal, cortado pela metade quando o erro troca de sinal.
- Codex chamado de script: `codex exec ... < /dev/null`, senão fica parado lendo stdin.
- Mudança de contrato compartilhado (função usada por cena aprovada e por ferramenta nova): mantenha a conta antiga na cena aprovada e use a nova só na ferramenta, senão a fila de render muda o visual aprovado sem ninguém ver.
- Classificador (CLIP) só decide quando muito confiante e discorda da heurística: ViT-L/14 ≥ 0,85. O B/32 erra contagem (deu "1 almofada" num sofá de 3) e o L/14 chamou sofá de 2 lugares de poltrona a 0,66. Teste de regressão com um caso que só a rede acerta (poltrona de 1,2 m).
- `pip install transformers` depois do torch CUDA puxa o torch CPU do PyPI. Reinstale com `--force-reinstall --no-deps --index-url .../cu128` e confira `torch.cuda.is_available()`.
- Python rodado pelo Remote Control começa na pasta `received`, onde um `inspect.py` sombreava a biblioteca padrão: use `python -I` e `cd` antes.
- Super-resolução (Real-ESRGAN) serve para madeira e tapete; em trama fina (linho) inventa "folhas". Para textura seamless, repita os blocos em vez de ampliar.
- Blueprint para IA: medidas, UV e mapas saem da cena (determinístico); a IA só gera aparência. Marque a escala como estimada quando ela vem de uma foto.
