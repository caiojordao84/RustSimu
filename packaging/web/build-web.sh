#!/usr/bin/env bash
# Compila o programa para o navegador e faz a página em dist/web. Serve-se de qualquer servidor de ficheiros:
#   python3 -m http.server -d dist/web 8080
#
# Precisa do alvo `wasm32-unknown-unknown` do Rust e do `wasm-bindgen` na versão do Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/../.."

alvo="${CARGO_TARGET_DIR:-target}"
versao=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $versao" ]; then
  echo "Falta o wasm-bindgen $versao: cargo install wasm-bindgen-cli --version $versao --locked" >&2
  exit 1
fi

cargo build --locked -p rustsimu-app --lib --profile web --target wasm32-unknown-unknown
rm -rf dist/web
mkdir -p dist/web
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir dist/web --out-name rustsimu \
  "$alvo/wasm32-unknown-unknown/web/rustsimu_app.wasm"
python3 packaging/web/dados.py dist/web/dados.gz
cp packaging/web/index.html packaging/web/pagina.js packaging/web/guarda.js dist/web/
cp packaging/icons/rustsimu.svg dist/web/icone.svg
cp LICENSE dist/web/
ls -l dist/web
