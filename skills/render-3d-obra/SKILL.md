---
name: render-3d-obra
description: Use ao criar, revisar ou renderizar maquete 3D/vídeo de empreendimento (Blender, Solid View, render ultra realista, obra animada). Lista de erros já cometidos e a conferência obrigatória antes de renderizar.
---

# Render 3D de empreendimento: não repetir erros

## Ordem obrigatória
1. Estrutura completa e detalhada em **Solid View** (Workbench), com vários itens.
2. Conferir Solid View: **topo + os 4 lados + percurso da câmera**. Rodar a checagem automática abaixo.
3. Só então materiais, céu, vegetação detalhada; quadros de teste (início, meio, fim e perto da fachada).
4. Medir tempo de 2 quadros em resolução cheia antes de prometer prazo.
5. Render final em computador de GPU (nunca no Mac). Sequência que pula quadros prontos e repete se o Blender cair.
6. Depois de tudo pronto: assistir/amostrar o vídeo, listar erros, corrigir, renderizar de novo.

## Posicionamento (conferir sempre)
- Árvore/arbusto/capim **nunca** em rua, calçada, rampa, piso de pátio ou vaga. Árvore de calçada vai na grama, ao lado da calçada, não no meio dela.
- Excluir plantas por polígono (rua, calçada, pátios, lote, quadra, piscina), com folga do raio da copa/tronco.
- Tudo apoiado na elevação real do terreno: nada flutuando nem enterrado.
- Nada sobreposto ou atravessado (muro x entrada de carro, borda de piso no ar, peças removidas deixando buraco).
- Calçada na frente **e** na lateral até o fim do muro. Entrada de carro e de pedestre, portaria e cancela onde houver veículo.
- Muro, guia e faixa seguem a curva da rua; pintura da via gerada a partir do eixo (sem faixa torta ou subindo).
- Veículos: conferir colisão em todo o percurso; entram animados (não aparecem parados do nada); portões, cancelas e docas abrem.

## Realismo
- Prédios e casas: janelas como nas fotos/vídeos reais, nunca janela em toda parte. Casas em ~5 variações.
- Árvore perto da câmera em alta definição; low poly só longe.
- Sol com sombra marcada, céu azul com nuvens, névoa fraca só no horizonte.
- Vidro de fachada reflete céu e rua. Interior visível: recepção, poltronas, mesa, tapete, mesas de trabalho.
- Telhado com condensadoras/exaustores. Luzes quentes na frente.
- Pintura no piso (ex.: símbolo PCD) plana, com círculo, legível para quem olha da rua. Nunca extrudada.
- Câmera estável, sem tremor forte. Filtro de filmagem leve (grão temporal, vinheta fraca); vinheta forte escurece o céu.

## Desempenho (Blender Cycles, 12 GB de vídeo)
- `texture_limit_render` não pode ser sobrescrito por auto-ajuste: texturas 4K/6K estouram memória.
- Contagem de triângulos: uma vez por malha, não por instância (com 700 mil instâncias a montagem leva minutos).
- Repetir objetos por instância de coleção.

## Comunicação
- Mandar só a versão atual, com nome claro (qual é foto e qual é 3D).
- Não afirmar que está certo sem ter olhado a imagem.

## Checagem automática
Antes do render, contar plantas dentro de cada polígono de piso (esperado: 0) e colisões de veículo (esperado: "sem colisao"). Imprimir `CONFERE ...` no log e não seguir com valor diferente de zero.

## Ultra-realismo para olho humano (André, 2026-12-08: quarto v1 = "60%")
PSNR/ruído não medem realismo. Antes de entregar, passe a lista abaixo no render (cada falha volta para a etapa certa):
- Escala real: tábua 15–20 cm, parede 15–25 cm, rodapé 7–10 cm, assento 42–45 cm, porta 80×210.
- Todo material com micro-relevo (bump) e rugosidade variável; peças repetidas variam tom/veio por instância (atributo na malha).
- Toda aresta com bisel 1–5 mm. Nada solto: trilho, cordão, junta, apoio.
- Material físico nomeado (alumínio, látex fosco, linho, nogueira), nunca "indefinido". Móvel real, nunca cubo/primitivo.
- Janela: requadro, caixilho, vidro, peitoril, exterior visível (nunca preto/vazio). Vidro fino com `visible_shadow=False`, senão o sol vira cáustica e o cômodo escurece.
- Câmera 1,4–1,6 m, lente 20–35 mm, DOF leve; AgX contraste médio.
- Conferir Solid View em 3 vistas: principal, close do móvel principal, topo sem teto. Volume (poeira) some no Workbench (`hide_render`).
- Pegadinha: `bpy.ops.object.transform_apply(scale=True)` também aplica posição e rotação (padrões True). Se for deformar a malha depois, subtraia o centro.
- Referência: Ultra-Blender `examples/room_ultra.py` e `docs/ultra-realismo-imagem-para-3d.md` (pipeline foto → blueprint → textura → UV → PBR).
- Luz natural: rode um `CONFERE sol_pela_janela_pct` (raios da janela até o sol, atravessando vidro/volume). 0% = persiana/vidro bloqueando sem erro. Em 08/12 um sinal trocado na inclinação da persiana em Geometry Nodes apagou o sol inteiro.
- Volume (poeira) só onde há feixe (prisma janela→piso); no cômodo todo mancha as paredes de ruído.
- Tecido sem UV: nada de Wave Texture em coordenada de objeto (vira anel de madeira em superfície curva); use ruído fino no bump ou trama via UV/bake.
- Faces coincidentes (peitoril com topo no mesmo z da parede) saem PRETAS no Cycles. Uma peça assenta sobre a outra, nunca no mesmo plano. Ache a origem com ray_cast pela câmera (pixel → objeto).
- Exterior pela janela: foto (Codex) como plano emissivo a ~9 m, escala por um objeto de medida conhecida (muro 2,2 m), centrada para onde a câmera olha, laterais espelhadas (PINGPONG), céu médio acima. Sem sombra (`visible_shadow=False`) e fora da checagem do sol. Chão 3D externo com `visible_transmission=False` (o vidro mostra o chão via transmissão, não câmera).
- Volume mesmo só no feixe precisa de ≥30 min no Dell; a 10 min mancha parede e piso. Padrão: sem poeira.
- Caixilho metálico (Metallic 1) reflete o chão escuro e vira faixa preta: use alumínio pintado (dielétrico).
- Poeira com sol baixo (fim de tarde): o prisma do feixe até o piso passa de 7 m, fura a parede e engloba a câmera (quarto inteiro em névoa). Corte o feixe na parede oposta e reduza a densidade com o seno da elevação (12° → ~1/3).
- Piso de madeira: textura de foto por tábua (deslocamento por tábua), nunca veio procedural de Wave; em vista rasante vira "cotelê".
