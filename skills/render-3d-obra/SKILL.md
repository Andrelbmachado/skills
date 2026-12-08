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
