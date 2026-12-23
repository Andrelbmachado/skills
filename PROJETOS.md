# Projetos do André

Onde está cada projeto que o harness usa. Quem recebe a skill `harness` lê esta lista para saber onde clonar.

| Projeto | Repositório | O que é | Onde roda | Como usar |
|---|---|---|---|---|
| harness | [Andrelbmachado/Harness](https://github.com/Andrelbmachado/Harness) | Orquestrador multi-IA 24/48h (harnessd em Rust, skill harness) | AndrePC: %USERPROFILE%\harness | skill harness; harnessd gerente|add|run|status |
| base-de-conhecimento | [Harness/conhecimento](https://github.com/Andrelbmachado/Harness/tree/main/conhecimento) | Busca local em repositórios, documentação, estilos, skills (`ubrag`) e imagens de referência (`acervo`) | AndrePC: %USERPROFILE%\harness\bin | `ubrag <pergunta + termos em inglês>`; `acervo buscar <descrição>`; `acervo parecida <imagem>` |
| jarvis | [Andrelbmachado/Jarvis](https://github.com/Andrelbmachado/Jarvis) | Assistente que controla o Mac por voz ou texto; orquestrador de voz que manda trabalho ao harness | MacBook (app Jarvis.app + jarvisd) | Fala com o Jarvis; ele repassa ao harness no AndrePC pela skill remote-control (harnessd add) |
| ultra-blender | [Andrelbmachado/Ultra-Blender](https://github.com/Andrelbmachado/Ultra-Blender) | Suíte de extensões do Blender: render realista, CAD, simulação, humanos; geração de imagem, vídeo e 3D | AndrePC (GPU; trava C:\GPU\EM_USO.txt) | skills ub-comece-aqui, ub-gerente, modelador-ultra-blender; blender -b --python |
| ultraweb | [Andrelbmachado/UltraWeb](https://github.com/Andrelbmachado/UltraWeb) | Motor web para animações e visualização 3D no navegador (refaz os demo files do Blender em código web) | Dell G3: C:\ultraweb-bd (branch bd-dell) | bd/build.py; abrir bd/index.html no navegador |
| ultraview | [Andrelbmachado/UltraView](https://github.com/Andrelbmachado/UltraView) | Prévias Quick Look no macOS para 3D, CAD, eletrônica, GIS, vídeo e código; CLI ultraview | MacBook (macOS 15+, só leitura de arquivos) | ultraview arquivo.step|.glb|.blend |
| plantid | [Andrelbmachado/PlantID](https://github.com/Andrelbmachado/PlantID) | App iOS que identifica plantas por foto (Pl@ntNet + GBIF + IA) | iPhone (Xcode no Mac) | App PlantID; ou API Pl@ntNet v2 com a chave do app |
| openchat | [Andrelbmachado/OpenChat](https://github.com/Andrelbmachado/OpenChat) | Mensageiro P2P cifrado para iOS e macOS, com Discovery Server em Go | MacBook/iPhone; servidor de descoberta em qualquer máquina | CLI `openchat` (saída JSON) e servidor MCP `openchat mcp` (openchat_send, openchat_wait...); skill openchat em skills/openchat/SKILL.md do repo OpenChat (PR 15) |
| ndeskcraft | [Andrelbmachado/NDeskCraft](https://github.com/Andrelbmachado/NDeskCraft) | Remote Control: liga AndrePC, Dell, Mac e iPhone (LAN, TLS, MCP) | todas as máquinas | skills remote-control e ndeskcraft-remote-control; MCP ndeskcraft |
| skills | [Andrelbmachado/skills](https://github.com/Andrelbmachado/skills) | Todas as skills (Claude, Codex, Gemini, Grok); sync.sh importa em cada CLI | qualquer máquina: ~/skills-repo | gh repo clone Andrelbmachado/skills ~/skills-repo; ~/skills-repo/sync.sh |

Versão para máquina: `projetos.json` (mesmos dados). Repositórios privados pedem acesso do André.
