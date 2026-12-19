#!/bin/sh
# Confere os guias de IA na raiz de um repo: cabeçalho, idade, caminhos citados que sumiram, tamanho.
# Uso: checar_guias.sh <repo> [dias=14]   Sai 1 se achou problema.
repo=${1:-.}; dias=${2:-14}
cd "$repo" || exit 2
guias="AGENTS.md CONSTRAINTS.md ARCHITECTURE.md DECISIONS.md HANDOVER.md DEPENDENCIES.md MODELS.md MENTAL-MODEL.md CHECKLIST.md"
hoje=$(date +%s); prob=0
for g in $guias; do
  if [ ! -f "$g" ]; then echo "FALTA     $g"; prob=1; continue; fi
  tam=$(wc -c < "$g")
  [ "$tam" -gt 5200 ] && { echo "GRANDE    $g ($tam bytes, limite ~5 KB)"; prob=1; }
  if [ "$g" = HANDOVER.md ]; then
    d=$(grep -m1 -oE '^## [0-9]{4}-[0-9]{2}-[0-9]{2}' "$g" | cut -c4-)
  else
    d=$(grep -m1 -oE 'Atualizado: [0-9]{4}-[0-9]{2}-[0-9]{2}' "$g" | cut -d' ' -f2)
    grep -q 'Dono:' "$g" || { echo "SEM DONO  $g"; prob=1; }
  fi
  if [ -z "$d" ]; then echo "SEM DATA  $g"; prob=1
  else
    t=$(date -d "$d" +%s 2>/dev/null || date -j -f %Y-%m-%d "$d" +%s 2>/dev/null)
    [ -n "$t" ] && [ $(( (hoje - t) / 86400 )) -gt "$dias" ] && { echo "VELHO     $g ($d)"; prob=1; }
  fi
  # caminhos entre crases com barra, sem curinga nem <...>; só checa os que existem em algum branch local
  grep -oE '`[A-Za-z0-9_./-]+/[A-Za-z0-9_./-]+`' "$g" | tr -d '`' | sort -u | while read -r p; do
    case "$p" in *\<*|*\**|http*|*:*|C/*|E/*) continue;; esac
    [ -e "$p" ] && continue
    git rev-parse -q --verify "refs/remotes/origin/$p" >/dev/null 2>&1 && continue   # nome de branch
    git rev-parse -q --verify "refs/heads/$p" >/dev/null 2>&1 && continue
    case "$p" in [A-Z]*/*) case "${p#*/}" in */*|*.*) ;; *) continue;; esac;; esac  # Dono/repo do GitHub
    git rev-parse --git-dir >/dev/null 2>&1 || continue
    # existe em algum branch remoto? então é caminho de outra linha de PR, não erro
    git log --all -1 --format=%h -- "$p" 2>/dev/null | grep -q . || echo "SUMIU?    $g cita $p"
  done
done
[ $prob -eq 0 ] && echo "ok: guias com dono, data e tamanho em dia"
exit $prob
