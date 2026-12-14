---
name: reticula-uv-por-perfis
description: Recuperar uma ilha UV subdividida e as suas arestas tubulares pelas normais da planta, e aplicar um bordado à superfície correspondente.
---

# Retícula UV por perfis

Use quando Geometry Nodes separa faces, abre uma ilha UV no plano, converte as arestas em curvas e junta os tubos às próprias faces. Confira antes os itens, a câmera e os materiais conforme `recriar-cena-por-item` e `nos-procedurais`.

1. **Conte os quadriláteros.** Com Split Edges e Curve to Mesh de seção circular de resolução N, cada quadrilátero contribui com quatro vértices da face e quatro anéis de N vértices. Em `geometry_nodes_sample_uv_surface`, o dossiê traz 185.856 vértices no nível de subdivisão de render. São 1.408 faces, pois 185.856 / (4 + 4 × 32) = 1.408. O inventário do viewport tem um nível de subdivisão a menos.
2. **Separe as abas.** Conte as cristas de profundidade em vários cortes da planta. Perto das bordas superior e inferior há 33 cristas transversais. O centro mostra 41. Os cortes longitudinais têm 41 cristas e as quatro colunas extras de cada lado ocupam 16 linhas. Confirme a soma 32 × 40 + 2 × 4 × 16 = 1.408.
3. **Estime os eixos pelos tubos.** Para um pixel que vê a superfície de um tubo circular de raio r em metros, calcule N = RGB / 127,5 − 1 na imagem de normais. Na convenção da planta, a projeção do eixo fica próxima de (x + 0,5, y + 0,5) − (Nx, −Ny) × r / m_por_pixel. Exclua normais rasantes e pontos de cruzamento. As faces semitransparentes às vezes faltam no passe ortográfico. Conte as cristas dos tubos e mantenha as faces entre elas.
4. **Ajuste duas famílias de curvas.** Inicie com os picos dos cortes. Associe as amostras a no máximo 1,5 px de cada previsão e ajuste perfis suaves de x por z e de z por x, estreitando o limite até 0,9 px. Guarde apenas guias transversais esparsas. A interseção de dois perfis quase ortogonais converge por substituição alternada. Converta os cruzamentos para o mundo com os vetores e a escala do dossiê. Una as faces vizinhas e use só um tubo por aresta compartilhada.
5. **Repouse o bordado sobre o modelo.** Ajuste primeiro a frente e o verso do suporte com as duas profundidades ortográficas. Meça os traços no espaço desenvolvido do tecido. Em cada eixo de letra, amostre por comprimento de arco e disponha fios em arcos transversais que entram no tecido pelas pontas. Use a mesma superfície para a peça e para posicionar os fios. Compare a união do suporte e das letras para separar erro do contorno externo de erro nas letras. Confira a IoU estrita das letras nas duas vistas mesmo quando o avaliador aplica tolerância de 2 px.

## Conferência numérica

Em `bd/`, execute `python3 tools/ab9_shirt.py` com Pillow, NumPy e SciPy. A saída JSON contém os 19 ajustes quadráticos interiores e as estimativas iniciais das guias. Revise os dois extremos adicionais do crachá por extrapolação do perfil. Nas abas do mapa UV, confira as guias que se interrompem em cada entalhe. Nesses pontos falta apoio de um lado da curva e dois picos próximos podem se fundir. No arquivo JS as guias já incluem a revisão manual.
