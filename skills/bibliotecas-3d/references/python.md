# Python para Blender 5.1 (Windows, RTX 5070): vídeos imobiliários por script

Consultado em 08/12/2026 (PyPI, GitHub, projects.blender.org, extensions.blender.org). Nada foi instalado nem testado: "compatível" significa o que a fonte declara.

Legenda: **OK** = declarado ou há wheel para Python 3.13 (o Python do Blender 5.1); **prov.** = "X ou mais novo" ou Python puro, sem citar 5.1; **?** = não verificado.

Nos comandos (PowerShell):

```powershell
$PY  = "C:\Program Files\Blender Foundation\Blender 5.1\5.1\python\bin\python.exe"
$MOD = "$env:APPDATA\Blender Foundation\Blender\5.1\scripts\modules"
# "pipB X" na tabela = & $PY -m pip install --target $MOD X
# "ext X"            = blender --online-mode --command extension install -s -e X
```

Cuidado: `--target` pode trazer um numpy que se sobrepõe ao do Blender. Confira a pasta após instalar (ou use `--no-deps` e instale só o que faltar).

| # | Nome | Resolve | Licença | Versão / atividade | 5.1 | Instalação | URL |
|---|---|---|---|---|---|---|---|
|1| bpy | Blender como módulo, fora da interface (render e testes em lote) | GPL-3.0 | 5.3.0 (10/11/26); série 5.1 até 5.1.2 | OK (Python 3.13) | `py -3.13 -m pip install bpy==5.1.2` (em venv) | https://pypi.org/project/bpy/ |
|2| Blender Lab MCP (oficial) | Agente executa Python no Blender e consulta a documentação da API | GPL-3.0 | v1.0.3 (11/09/26) | OK, exige 5.1+ (fonte secundária) | add-on + servidor, pela página oficial (comando **?**; a página deu 403) | https://projects.blender.org/lab/blender_mcp |
|3| MCP for Blender (ahujasid, comunidade) | Ponte MCP: viewport, criação de cena, assets Poly Haven | GPL-3.0 | 2.5.0 (04/12/26) | ? | `uvx mcp-for-blender setup` | https://github.com/ahujasid/mcp-for-blender |
|4| fake-bpy-module-5.1 | Autocomplete e checagem de API no editor | MIT | 20260730 | OK (específico) | `pip install fake-bpy-module-5.1` (no editor, não no Blender) | https://pypi.org/project/fake-bpy-module-5.1/ |
|5| ezdxf | Ler planta ou loteamento DXF e gerar geometria (DWG precisa converter antes) | MIT | 1.4.5 (16/10/26) | OK | pipB `ezdxf` | https://pypi.org/project/ezdxf/ |
|6| Shapely | Lotes, ruas, offsets, recortes, áreas | BSD-3 | 2.2.0 (07/10/26) | OK | pipB `shapely` | https://pypi.org/project/shapely/ |
|7| Pillow | Letreiros, tabelas, selos e texturas geradas | MIT-CMU | 13.0.0 (16/10/26) | OK | pipB `pillow` | https://pypi.org/project/pillow/ |
|8| PyAV | Montar, ler e codificar vídeo via FFmpeg | BSD-3 | 19.0.2 (21/10/26) | OK (wheel abi3) | pipB `av` | https://pypi.org/project/av/ |
|9| pyproj | Converter UTM/SIRGAS 2000 e lat/long | MIT | 3.8.0 (05/09/26) | OK | pipB `pyproj` | https://pypi.org/project/pyproj/ |
|10| rasterio | Ler GeoTIFF, MDT e ortofoto de drone | BSD-3 | 1.5.2 (30/09/26) | OK | pipB `rasterio` | https://pypi.org/project/rasterio/ |
|11| BlenderGIS | Importar SHP, terreno, mapas e OSM | GPL-3.0 | release 2215 (20/12/25) | ? (há issue de crash no 5.0 com GDAL) | ZIP do GitHub, "Install from Disk" | https://github.com/domlysz/BlenderGIS |
|12| Bonsai / IfcOpenShell | Abrir e consultar BIM (IFC); fases da obra | Bonsai GPL-3.0; IfcOpenShell LGPL-3.0 | Bonsai 0.9.0-post1 (15/10/26); pip 0.9.0.post1 | OK (há ZIP `py313` Windows) | ZIP `bonsai_py313-...-windows-x64` das releases; só a lib: pipB `ifcopenshell` | https://github.com/IfcOpenShell/IfcOpenShell/releases |
|13| trimesh | Limpar, analisar e converter malhas (drone, CAD) | MIT | 5.2.2 (22/11/26) | prov. | pipB `trimesh` | https://pypi.org/project/trimesh/ |
|14| Camera Shakify | Tremor realista de câmera na mão ou drone | GPL-3.0+ | 0.5.1; corrigido para 5.0 | prov. (4.4+) | ext `camera_shakify` (id **?**) | https://extensions.blender.org/add-ons/camera-shakify/ |
|15| Sun Position | Sol real por local, data e hora (insolação) | GPL-3.0+ | 4.4.0 | prov. (4.2+) | ext `sun_position` (id **?**) | https://extensions.blender.org/add-ons/sun-position/ |
|16| Blosm | Entorno urbano: OSM, terreno, cidades 3D do Google | **?** (sem licença detectada) | commit 02/12/26 | ? (2 issues de erro no 5.1, ambas fechadas) | pelo site indicado no README | https://github.com/vvoovv/blosm |
|17| Commotion | Motion design: escalonar animação, effector por proximidade | GPL-3.0 | 2.5.0 (03/25); commit 01/26 | prov. (4.4+) | ext `commotion` (id **?**) | https://extensions.blender.org/add-ons/commotion/ |
|18| Sverchok | Modelagem paramétrica por nós (fachadas, repetições) | GPL-3.0 | 1.4.0 (05/03/26); commit 07/12/26 | OK (release declara 3.6 a 5.1) | ZIP do GitHub, "Install from Disk" | https://github.com/nortikin/sverchok |
|19| laspy | Nuvem de pontos LAS/LAZ (drone, LiDAR) | BSD-2 | 2.7.0 (14/01/26) | prov. | pipB `laspy[lazrs]` | https://pypi.org/project/laspy/ |
|20| manifold3d | Booleanas robustas (cortes de obra, vãos) | Apache-2.0 | 3.5.5 (13/11/26) | OK | pipB `manifold3d` | https://pypi.org/project/manifold3d/ |

## Avisos sobre MCP
- Os dois MCPs executam Python arbitrário no Blender: salve o `.blend` antes e não exponha a porta na rede.
- MCP for Blender envia um registro anônimo de uso por padrão; desligue com `DISABLE_TELEMETRY=true`.
- O pacote `blender-mcp` do PyPI (2.0.0, MIT) não deve ser tratado como o oficial, embora o oficial use o mesmo nome internamente. Dono do pacote não verificado.

## Ficaram de fora
- BlenderProc (2.8.0, 10/2024): o código indica suporte só ao Blender 4.2.
- Building Tools (MIT, v1.0.13, 05/2025): compatibilidade com 5.x não verificada.
- numpy e USD (`pxr`): conta-se que já vêm no Blender (não verificado nesta pesquisa).

## O que eu usaria já
1. **Blender Lab MCP** para iterar na cena com o agente; um só MCP ativo por vez.
2. **fake-bpy-module-5.1** para pegar erro de API antes de renderizar.
3. **ezdxf + Shapely** para transformar planta e lotes em geometria por script.
4. **Sun Position + Camera Shakify** para luz e câmera críveis com pouco esforço.
5. **Pillow + PyAV** para letreiros e montagem final; GIS (pyproj, rasterio) só quando houver levantamento real.
