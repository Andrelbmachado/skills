# Bibliotecas 3D / animação / motion / Blender (sem Python e Rust)

Verificado em 2026-12-08 no GitHub, npm e páginas de licença. "Atividade" = último release (r) ou commit (c). NV = não verificado.

| # | Nome | Linguagem | Resolve | Licença | Atividade | URL |
|---|---|---|---|---|---|---|
| 1 | three.js | JS | Motor 3D web; carrega glTF do Blender | MIT | r187, 2026-10 | https://github.com/mrdoob/three.js |
| 2 | React Three Fiber | TS | three.js declarativo em React | MIT | 9.8.2, 2026-10; v10 beta, 2026-12 | https://github.com/pmndrs/react-three-fiber |
| 3 | Babylon.js | TS | Motor 3D completo | Apache-2.0 | r 9.38.1, 2026-12 | https://github.com/BabylonJS/Babylon.js |
| 4 | Remotion | TS | Vídeo por código em React | **Própria, PAGA** para empresa com fins lucrativos e mais de 3 funcionários (muda na 5.0) | r 4.0.549, 2026-12 | https://github.com/remotion-dev/remotion |
| 5 | GSAP | JS | Timelines e animação web | **Própria "no charge"**: comercial grátis; proibida em construtor visual que concorra com o Webflow | r 3.15.1, 2026-11 | https://github.com/greensock/GSAP |
| 6 | Motion | TS | Animação UI (React e JS) | MIT (extras pagos Motion+: NV) | r 15.0.1, 2026-12 | https://github.com/motiondivision/motion |
| 7 | Theatre.js | TS | Editor visual de keyframes | core Apache-2.0; **studio AGPL-3.0** | **Parado**: 0.7.2, 2024-05 | https://github.com/theatre-js/theatre |
| 8 | Motion Canvas | TS | Animações explicativas em vídeo | MIT | Lento: c 2026-07 | https://github.com/motion-canvas/motion-canvas |
| 9 | glTF-Transform | TS | Otimizar e editar glTF do Blender | MIT | r 4.5.1, 2026-09 | https://github.com/donmccurdy/glTF-Transform |
| 10 | Needle Engine | TS | Add-on do Blender que exporta cena para a web | **PAGA para uso comercial** (preço NV) | r 5.1.16, 2026-10 | https://engine.needle.tools/docs/blender/ |
| 11 | OpenUSD | C++ | Cenas e intercâmbio USD (Blender lê/grava) | TOST 1.0 (Apache modificada) | r 26.11.1, 2026-10 | https://github.com/PixarAnimationStudios/OpenUSD |
| 12 | OpenVDB | C++ | Volumes (fumaça, nuvens) | Apache-2.0 | r 14.0.0, 2026-10 | https://github.com/AcademySoftwareFoundation/openvdb |
| 13 | Alembic | C++ | Cache de geometria animada | BSD-3 | r 1.8.12, 2026-07 | https://github.com/alembic/alembic |
| 14 | MaterialX | C++ | Materiais portáveis | Apache-2.0 | r 1.39.6, 2026-12 | https://github.com/AcademySoftwareFoundation/MaterialX |
| 15 | Assimp | C++ | Importar/converter formatos 3D | Estilo BSD | r 6.0.6, 2026-11 | https://github.com/assimp/assimp |
| 16 | ozz-animation | C++ | Animação esquelética em runtime | MIT | r 0.17.0, 2026-08 | https://github.com/guillaumeblanc/ozz-animation |
| 17 | meshoptimizer | C++ | Comprimir e simplificar malhas | MIT | r 1.3, 2026-09 | https://github.com/zeux/meshoptimizer |
| 18 | Rive Runtime | C++ | Animação vetorial interativa | Runtime MIT; **editor pago**: Free com splash Rive, a partir de US$ 9/assento/mês, US$ 120 para receita acima de US$ 10M | r 2026-12 | https://github.com/rive-app/rive-runtime |
| 19 | Makie.jl | Julia | Visualização e animação 2D/3D | MIT | r 0.24.17, 2026-10 | https://github.com/MakieOrg/Makie.jl |
| 20 | qmuntal/gltf | Go | Ler e gravar glTF | BSD-2 | r 0.29.0, 2026-08 | https://github.com/qmuntal/gltf |

## Notas
- Blender: a API de add-ons é Python (conhecimento prévio, NV). De outras linguagens, integre por arquivos (glTF, USD, Alembic) ou chame o Blender pela linha de comando (NV).
- Swift: RealityKit (nativo Apple); SceneKit está **descontinuado** desde os sistemas 26. Para glTF: GLTFKit2 (MIT, r 0.5.15, 2026-01) https://github.com/warrenm/GLTFKit2
- Fora do top 20: anime.js (MIT, v5.0.0, 2026-12), Filament (C++, Apache-2.0, 2026-12), lottie-ios (Swift, Apache-2.0, 2026-06), g3n (Go, estilo BSD, 2026-11), Javis.jl (Julia, MIT, parado desde 2022).
