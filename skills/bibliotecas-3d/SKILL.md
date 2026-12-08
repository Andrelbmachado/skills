---
name: bibliotecas-3d
description: Use ao escolher biblioteca para Blender, modelagem 3D, animação, motion design, malha/LOD, GIS/terreno ou ligação com o Blender, em Python, Rust, JS/TS, C++, Julia ou Go.
---

# Bibliotecas 3D, motion e Blender

Pesquisa de 08/12/2026. Versões envelhecem: confira a versão atual antes de instalar. "?" ou "não confirmado" = não verificado. Nada aqui foi instalado ou testado.

## Por onde começar

| Preciso de | Usar | Detalhe |
|---|---|---|
| Agente controlando o Blender | Blender Lab MCP (um MCP ativo por vez) | references/python.md |
| Pegar erro de API antes de renderizar | fake-bpy-module-5.1 | references/python.md |
| Planta DXF, lotes, recortes | ezdxf + Shapely | references/python.md |
| Sol e câmera na mão | Sun Position + Camera Shakify | references/python.md |
| Letreiros e montagem | Pillow + PyAV | references/python.md |
| Reduzir polígonos e LOD | PyMeshLab, Open3D ou meshoptimizer | references/malha-lod.md |
| Booleanas robustas, CAD por código | manifold; build123d / CadQuery | references/malha-lod.md |
| Extensão nativa rápida no Blender | pyo3 + maturin + numpy; glam + manifold-csg | references/rust.md |
| Terreno, satélite, OSM | rasterio, GeoPandas, OSMnx, BlenderGIS | references/gis-terreno.md |
| Motion e vídeo por código | ver tabela | references/motion.md |
| 3D na web | three.js, React Three Fiber, Babylon.js | references/web-e-outras.md |

## Cuidados
- Blender 5.1 usa Python 3.13: não presuma que um pacote compilado para outra versão funciona.
- Licença comercial: Remotion é paga para empresa com mais de 3 funcionários; GSAP tem licença própria; Theatre.js studio é AGPL e está parado; CGAL e PyMeshLab são GPL. Confira antes de usar em trabalho de cliente.
- Instalar ou baixar qualquer coisa precisa do OK do André.
