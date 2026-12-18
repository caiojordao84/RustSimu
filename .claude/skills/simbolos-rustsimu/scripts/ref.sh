#!/usr/bin/env bash
# Referências de símbolos (Docs/refs-skill, só local: não vai para o repositório).
#   ref.sh procura <termo>                    -> ficheiro e página onde o termo aparece
#   ref.sh pagina <pdf> <página> [x y w h]    -> PNG da página (ou de uma região, em px a 300 dpi)
# Precisa de poppler-utils (pdftotext, pdftoppm). Os PNG vão para $SAIDA (por omissão /tmp/refs-simbolos).
set -euo pipefail
REFS="$(git rev-parse --show-toplevel)/Docs/refs-skill"
SAIDA="${SAIDA:-/tmp/refs-simbolos}"
mkdir -p "$SAIDA"
case "${1:-}" in
  procura)
    termo="$2"
    for f in "$REFS"/*.pdf; do
      n=$(pdfinfo "$f" 2>/dev/null | awk '/^Pages/{print $2}')
      for ((p = 1; p <= n; p++)); do
        if pdftotext -f "$p" -l "$p" "$f" - 2>/dev/null | grep -qi -- "$termo"; then
          echo "$(basename "$f")  página $p"
        fi
      done
    done
    ;;
  pagina)
    f="$2"; [[ -f "$f" ]] || f="$REFS/$f"
    base="$SAIDA/$(basename "${f%.pdf}")-p$3"
    if [[ $# -ge 7 ]]; then
      pdftoppm -r 300 -png -f "$3" -l "$3" -singlefile -x "$4" -y "$5" -W "$6" -H "$7" "$f" "$base"
    else
      pdftoppm -r 110 -png -f "$3" -l "$3" -singlefile "$f" "$base"
    fi
    echo "$base.png"
    ;;
  *)
    sed -n '2,5p' "$0"; exit 1 ;;
esac
