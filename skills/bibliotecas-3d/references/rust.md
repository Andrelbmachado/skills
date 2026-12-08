# Crates Rust para 3D, animação, motion e Blender (consulta: 2026-12-08)

Versão, data, licença e repositório: lidos da API do crates.io. "Atividade" = data do último release estável (commits não verificados).
`*` = ligação com o Blender inferida, não testada. Nada foi instalado ou compilado.

| # | Crate | Resolve | Licença | Versão (data) | Ligação com Blender | URL |
|---|---|---|---|---|---|---|
|1|pyo3|Módulos Python em Rust|MIT/Apache-2.0|0.30.1 (2026-10-14)|`import` direto no add-on*|https://crates.io/crates/pyo3|
|2|maturin|Gera os wheels|MIT/Apache-2.0|1.16.0 (2026-10-29)|Wheel em `wheels/` + `blender_manifest.toml`|https://crates.io/crates/maturin|
|3|numpy (rust-numpy)|Arrays NumPy sem cópia|BSD-2|0.30.0 (2026-10-15)|`foreach_get/set` → NumPy → Rust*|https://crates.io/crates/numpy|
|4|glam|Vetores, matrizes, quaternions|MIT/Apache-2.0|0.34.3 (2026-11-08)|Base do núcleo da extensão (converter eixos/ordem)*|https://crates.io/crates/glam|
|5|manifold-csg|Booleanas robustas (kernel C++ Manifold)|Apache-2.0/MIT|0.4.2 (2026-11-13)|Vértices/faces via PyO3*; exige cmake e C++|https://crates.io/crates/manifold-csg|
|6|gltf|Leitura de glTF 2.0 (malha, skin, animação)|MIT/Apache-2.0|1.4.1 (2024-05-10), parado|Arquivo exportado/importado pelo Blender*|https://crates.io/crates/gltf|
|7|meshopt|Simplificação, LOD, cache de vértices (FFI meshoptimizer)|MIT/Apache-2.0|0.7.0 (2026-10-17)|Pós-processo via PyO3 ou no glTF*|https://crates.io/crates/meshopt|
|8|openusd|USD nativo em Rust; crates de schemas (Geom, Shade, Skel)|MIT|0.9.0 (2026-11-20)|Troca por arquivo .usd*; maturidade não testada|https://crates.io/crates/openusd|
|9|wgpu|GPU portátil (Metal, Vulkan, DX12)|MIT/Apache-2.0|31.0.1 (2026-12-05)|Processo ou compute externo ao Blender*|https://crates.io/crates/wgpu|
|10|bevy|Engine: viewer em tempo real, animação, PBR|MIT/Apache-2.0|0.20.1 (2026-10-28)|Preview de glTF exportado*|https://crates.io/crates/bevy|
|11|parry3d|Colisão, ray cast, BVH, fecho convexo|Apache-2.0|0.31.1 (2026-09-18)|Consultas em malha via PyO3*|https://crates.io/crates/parry3d|
|12|ufbx|Leitura de FBX/OBJ (binding C)|MIT/Unlicense|0.11.7 (2026-12-06)|Pipeline fora do Blender*|https://crates.io/crates/ufbx|
|13|fidget|Superfícies implícitas/SDF com malha|MPL-2.0|0.5.1 (2026-09-27)|Gerar malha e enviar ao `bpy`*|https://crates.io/crates/fidget|
|14|vello|Renderizador 2D vetorial na GPU (motion design)|Apache-2.0/MIT|0.12.1 (2026-12-07)|Frames/overlays compostos no VSE*|https://crates.io/crates/vello|
|15|velato|Lottie sobre vello|Apache-2.0/MIT|0.13.0 (2026-12-07)|Renderiza Lottie para sequência de imagens*|https://crates.io/crates/velato|
|16|ipc-channel|Canais entre processos|MIT/Apache-2.0|0.23.2 (2026-12-05)|Só Rust↔Rust: precisa de extensão PyO3 no Blender*|https://crates.io/crates/ipc-channel|
|17|iceoryx2|IPC zero-copy por memória compartilhada|MIT/Apache-2.0|0.10.1 (2026-11-20)|Stream de malhas/frames*; binding Python não verificado|https://crates.io/crates/iceoryx2|
|18|opencascade|CAD B-rep (fillet, STEP)|LGPL-2.1|0.3.0 (2026-08-24)|Gerar/tesselar e importar*|https://crates.io/crates/opencascade|
|19|blend|Lê .blend sem abrir o Blender (sem escrita, sem compressão; descomprimir antes)|MIT|0.9.0 (2026-07-29)|Direta; suporte a 5.x não verificado|https://crates.io/crates/blend|
|20|splines|Curvas e keyframes interpolados|BSD-3|5.0.0 (2025-04-26)|Gerar keyframes para `bpy`*|https://crates.io/crates/splines|

Notas
- Blender 5.1 usa Python 3.13 (release notes oficiais): https://developer.blender.org/docs/release_notes/5.1/python_api/
- Wheels binários precisam existir por plataforma (manual): https://docs.blender.org/manual/en/latest/advanced/extensions/python_wheels.html
- `abi3` do PyO3 (um wheel para várias versões de Python): não verificado nesta pesquisa.
- Alternativas: mikktspace 0.3.0 (tangentes, 2022), tobj 4.0.5 (OBJ), baby_shark 0.3.12 (remesh), simple-easing 1.1.2, bevy_tweening 0.17.0, ozz-animation-rs 0.11.0 (MPL-2.0).

## O que eu usaria já
1. pyo3 + maturin + numpy: extensão nativa dentro do Blender.
2. glam + manifold-csg: matemática e booleanas.
3. gltf (leitura) + meshopt: otimização de assets exportados.
4. Para IPC, começaria com socket local simples (sugestão minha, fora da lista); iceoryx2 só se medir gargalo.
5. vello + velato para motion 2D; openusd só depois de testar ida e volta com o Blender.
