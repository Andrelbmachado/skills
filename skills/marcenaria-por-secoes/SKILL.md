---
name: marcenaria-por-secoes
description: Reconstruir uma sala com móveis agrupados no dossiê, vãos em paredes, estantes abertas, livros e estofados sobre pedestais finos.
---

# Marcenaria por seções

Em `flat-archiviz`, a caixa da porta inteira cobriu o vidro e a caixa da
estante cobriu os livros. Só 2 de 56 itens passaram na primeira medição.
A geometria de cada elemento interno também decide o placar das peças atrás dele.

1. Confira o tamanho do sensor, o ajuste AUTO e a proporção da captura.
   O campo vertical do dump de Flat corresponde a 1800 × 1100. Em 960 × 540
   a mesma lente de 50 mm e sensor de 36 mm dá
   `2*atan(36*540/(100*960))`. Passe `p` e `q` intactos a `ctx.cam`.
   Aplique o corte de 2 m e o deslocamento vertical à projeção da câmera
   ativa e de sua órbita. O corte permite fotografar através da parede externa.
2. Separe por eixo os picos de profundidade das elevações. Picos repetidos
   na frente e no verso identificam as faces dos montantes. Os intervalos em Y
   num corte entre montantes dão altura e espessura das barras. Na estante,
   os últimos 10 mm dos 20 mm de cada barra apoiam a prateleira. Recrie
   o perfil em L e deixe os vãos abertos. Para caixilhos, diferencie o marco,
   as folhas e a guarnição pelas profundidades sucessivas da seção.
3. Em cada fileira de livros, acompanhe na planta a menor coordenada X
   e a altura de cada lombada ao longo de Z. Descontinuidades em qualquer das
   duas medidas delimitam volumes. Filtre por caixa **antes** de calcular a
   mediana de cada intervalo. Em Flat a transição de `mesh_1` para `mesh_2`
   incluiu um livro da outra prateleira. A largura aparente passou de 27
   para 37 pixels e o IoU caiu a 0,736. Para a cor use um pigmento por
   volume, medido na elevação perpendicular à lombada.
4. Nas junções estofadas, funda seis profundidades ortográficas e limite o
   campo de cada constituinte pelas caixas e pelas seções de contato. Duas
   superfícies próximas que se ocultam em todas as vistas pedem uma estimativa
   de espessura. Para almofadas coloridas, compare a distância espacial ao
   tecido da própria peça com a distância ao tecido vizinho. Reserve uma
   margem milimétrica nas bordas onde o tecido escurece nas dobras.
5. Confira o pedestal sob o móvel nas duas vistas. Um erro vertical de
   3 mm no assento pode esconder um pixel em toda uma borda de 5 px.
   Para distinguir altura de largura, intersecte o raio da borda com o plano
   de apoio conhecido. Compare as cotas de vários pontos antes de corrigir
   a espessura da base, o chanfro ou o plano de contato do assento.

Para reproduzir os dados de autoria, em `bd/` execute
`python3 tools/ab12_flat.py`, seguido de `python3 build.py`. O código usa
apenas o dossiê ortográfico e as caixas do inventário. As medidas das peças
rígidas estão em metros no JS. O procedimento dos estofados combina
`segmentar-volumes-por-material` com `perfis-com-profundidade`.
