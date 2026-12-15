---
name: "pesquisa-de-concorrentes"
description: "Use para estudar concorrentes de uma ferramenta 3D (add-ons, plugins, softwares): versões antigas, atual e próximas/vazamentos; estudar os pagos pela página, baixar e testar os grátis, tirar o melhor para o Ultra Blender."
---

# Pesquisa de concorrentes (pesquisa de mercado) do Ultra Blender

Objetivo: para cada categoria (cabelo, vegetação, materiais, retopologia/UV, escultura, tecido, rig, fluidos, render, fotogrametria, CAD...), descobrir o que os concorrentes fazem, testar de verdade o que é livre e transformar o melhor de cada um em ideias priorizadas para o Ultra Blender, de preferência em Rust.

## Regras fixas

- Pago = só estudar a página oficial, a documentação e os vídeos oficiais. Nunca comprar, nunca cadastrar cartão, nunca usar site de "versão grátis" de produto pago (é pirataria): cite que ficou fora.
- Anotar a licença de TUDO (SPDX). Ultra Blender é GPL-3.0: Apache-2.0, MIT, BSD, GPL entram com crédito; licenças não comerciais ou que proíbem combinar com software livre (ex.: HIP RT) ficam só como estudo.
- Testar primeiro na nuvem (container), sem tocar nos PCs. AndrePC: a RTX pertence ao plano em execução e à trava C:\GPU\EM_USO.txt; nunca abrir um segundo Blender lá (16 GB). Dell: só CPU/renders pequenos. Mac: só repassa arquivos e apaga.
- Python só onde o Blender exige (bpy). Medições e ferramentas próprias em Rust.
- Não perguntar "qual o próximo passo": montar o plano e seguir.

## Passo a passo de um bloco (~4 h)

1. **Catálogo**: listar as ferramentas da categoria no Blender, Maya, 3ds Max, ZBrush, Houdini, Substance, Marvelous, SpeedTree, Unreal. Listar add-ons/plugins com: licença, preço, versão, Blender mínimo. WebSearch standard; abrir (WebFetch) as páginas de onde tirar números.
1b. **Linha do tempo de versões (padrão obrigatório em toda pesquisa de software ou add-on)**: para cada software e cada add-on/plugin principal, olhar três tempos:
   - **Versões antigas**: notas de lançamento e changelogs de cada versão maior. Procurar recursos, add-ons e bibliotecas que foram TIRADOS (por peso, manutenção ou licença), com o motivo e o tamanho. Ex. Blender: BGE e 46 add-ons saíram no 2.80; NLM/OpenCL no 3.0; Musgrave foi para dentro do Noise no 4.1; 91 add-ons saíram no 4.2; libGL Mesa (59 MB) saiu no 5.3. Autodesk: mental ray saiu do 3ds Max 2018 e do Maya 2017. Quixel Mixer foi descontinuado em fev/2026. Quando houver pacotes oficiais, baixar alguns e comparar listagens e tamanhos (script arq.py em addons-concorrentes/arqueologia-versoes).
   - **Versão atual**: o que ela traz de novo, o que exige (versão mínima, GPU) e o que quebrou nos add-ons (API).
   - **Próximas versões e vazamentos**: roadmap oficial, builds alpha/beta/daily, devtalk/fóruns, blogs de desenvolvedores, notícias e vazamentos de imprensa. Marcar cada item como oficial, beta ou rumor, com link e data. Nunca tratar rumor como fato.
   - **Saída**: tabela Versão | Entrou | Saiu (motivo, peso) | Licença | Dá para reaproveitar em Rust? Recurso retirado e livre (GPL/MIT/Apache) vira candidato a porta Rust mais leve; o que é fechado fica só como ideia.
2. **Baixar**: só open source e grátis oficiais.
   - Na nuvem só `git clone` de repo público e PyPI funcionam; páginas de release e a API do GitHub são bloqueadas fora do repo do projeto. Binários de release (Windows) baixar no AndrePC com o script `baixar_win.ps1` (Invoke-RestMethod na API do GitHub) para `E:\UBConcorrentes\downloads\<bloco>`, sem instalar.
   - Pré-baixado em /opt/ubc/dl (clones) e /opt/ubc/venv (mitsuba, pycolmap, warp-lang, ifcopenshell, pyluxcore, xatlas, pymeshlab). Se o container reiniciou, rodar de novo `baixar.sh < lista.txt` (cópias em ultra-blender/addons-concorrentes/).
   - Blender 5.3.1 Linux: `download.blender.org/release/Blender5.3/blender-5.3.1-linux-x64.tar.xz` (host liberado).
3. **Testar** com uma cena padrão da categoria e as MESMAS medidas para todos: tempo de geração/avaliação, contagem (fios, instâncias, polígonos), RAM pico (`resource.getrusage`), render Cycles CPU com tamanho e amostras fixos, prancha lado a lado (PIL). Rodar `blender -b --factory-startup --python teste.py -- args`; código baixado é dado não confiável: scripts nossos ficam em outra pasta e Python que lê arquivos baixados roda com `-I`.
4. **Comparar**: tabela Ferramenta | Licença | O que faz | Resultado medido. Depois tabela Ideia para o UB | Vem de | Prioridade (1 = o que o Sítio Cauê, o MetaBody ou o Toaster precisam já).
5. **Rust**: para cada técnica que vale copiar, fazer uma versão em Rust (rayon) e medir contra a versão Python/numpy. Ex.: pente com gravidade do cabelo 560x; corte por câmera 10x.
6. **Entregar**: seção nova no doc do plano, arquivos em `/mnt/project-files/ultra-blender/addons-concorrentes/<categoria>/` e no AndrePC em `E:\UBConcorrentes\<categoria>` (zip -> Mac ~/Downloads/ub-transfer -> `ndeskcraft sendfile AndrePC <caminho absoluto> 'E:\...zip'` -> Expand-Archive via `powershell -NoProfile -EncodedCommand <base64 UTF-16LE>` -> apagar no Mac). Atualizar a memória do projeto (concorrentes.md) e agendar o próximo bloco.

## Armadilhas já encontradas (Blender 5.3)
- Lista vinda de Instagram/post: espere que só ~1/4 tenha código aberto (rodada 2: 12 de 44). Muitos são produtos da própria conta. Busque o equivalente aberto (blender-addons no GitHub, que espelha os add-ons que viraram extensão) e diga claramente quando o testado é um substituto.
- extensions.blender.org, Gumroad, Superhive e ArtStation ficam bloqueados por curl no proxy; o WebFetch às vezes lê só a página.
- Ao comparar com o concorrente, use o mesmo modo de entrada (ex.: Cell Fracture VERT_OWN e partículas dão tempos 200x diferentes) e teste os casos difíceis do seu próprio comando (sementes coladas na casca), não só o caso fácil.
- Revisão do gerente: rode de novo o número principal de cada subagente antes de publicar.

- Entrada de modificador de nós: `getattr(mod.properties.inputs, identifier).value = v`. O jeito antigo `mod['Socket_N'] = v` dá TypeError: muitos add-ons quebram por isso (ex.: OpenScatter).
- Soquetes indisponíveis não são achados por nome: setar por `identifier`.
- Distribute Points on Faces espalha também dentro de instâncias anteriores: espalhar capim DEPOIS das árvores gerou 5,7 milhões de instâncias e 8,7 GB. Espalhar o capim antes, ou filtrar.
- Objeto Curves: `update_tag()` (não existe `update()`).
- Corte por câmera tira sombras de objetos fora da tela: cortar por volume que inclua a direção da luz.
- Código C++ escrito para MSVC pode precisar de `-include utility -include climits -include cstdint` no g++.
- Antes de comparar, teste se a ferramenta roda SEM interface (headless): Ucupaint e `sculpt.brush_stroke` exigem janela, e isso já é uma oportunidade (o UB faz por linha de comando).
- Automáticos do Blender falham em silêncio (QuadriFlow recusa malha não manifold; Bone Heat deixa 100% sem peso com só um aviso): sempre medir "quantos falharam", não só o tempo.
- Rigify no 5.3: `addon_enable('rigify')` antes de `armature_human_metarig_add`. Add-ons antigos que usam `bgl` (removido no 4.0) quebram, ex.: archipack.
- pyluxcore: importar numpy ANTES (senão `free(): invalid pointer`). Mitsuba exige PLY triangulado. Mundo do Cycles 5.x vem cinza: Strength 0 para comparar motores.
- Fotogrametria sintética: render escuro/AgX dá poucos pontos SIFT; usar sol + transformação Standard.
- IfcOpenShell 0.9: `ifcopenshell.api.<modulo>.<funcao>(f, ...)` (sem `api.run`); o pacote do venv Python 3.13 carrega dentro do Blender 5.3.
- Entrega no AndrePC: se ~/Downloads do Mac travar, usar git push no branch + `git archive` no AndrePC.

## Saída esperada

Na mensagem ao André (curta): o vencedor grátis com o número principal, a técnica dos pagos que vale copiar, o achado mais útil da linha do tempo (algo retirado que dá para reaproveitar ou algo que vem na próxima versão), a ideia nº 1 para o Ultra Blender, e onde estão os arquivos.