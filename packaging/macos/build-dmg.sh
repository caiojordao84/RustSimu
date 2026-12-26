#!/usr/bin/env bash
# Monta RustSimu.app e o .dmg a partir de um binário já compilado (de preferência universal).
#
# Uso: packaging/macos/build-dmg.sh <binário> <versão> <pasta de saída>
# Precisa de macOS (sips, iconutil, codesign, hdiutil).
set -euo pipefail

BIN="$1"
VERSION="$2"
OUT_DIR="$3"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

APP="${WORK}/RustSimu.app"
mkdir -p "${APP}/Contents/MacOS" "${APP}/Contents/Resources"

install -m 0755 "$BIN" "${APP}/Contents/MacOS/RustSimu"
sed "s/@VERSION@/${VERSION}/g" "${REPO_ROOT}/packaging/macos/Info.plist" > "${APP}/Contents/Info.plist"
plutil -lint "${APP}/Contents/Info.plist"

# Os dados ficam em Contents/Resources; crates/rustsimu-core/src/base/paths.rs procura-os aí.
cp -R "${REPO_ROOT}/simbolos" "${APP}/Contents/Resources/"
cp -R "${REPO_ROOT}/Projetos" "${APP}/Contents/Resources/"
cp "${REPO_ROOT}/README.md" "${APP}/Contents/Resources/"
cp "${REPO_ROOT}/LICENSE" "${APP}/Contents/Resources/"

# Ícone .icns a partir do PNG de 1024 px.
ICONSET="${WORK}/rustsimu.iconset"
mkdir -p "$ICONSET"
SRC_PNG="${REPO_ROOT}/packaging/icons/rustsimu-1024.png"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$SRC_PNG" --out "${ICONSET}/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" "$SRC_PNG" --out "${ICONSET}/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "${APP}/Contents/Resources/rustsimu.icns"

# Assinatura ad hoc: sem ela o macOS em Apple Silicon recusa o binário depois do lipo.
# Não substitui um certificado Developer ID (o Gatekeeper continua a avisar na 1.ª abertura).
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

# Imagem de disco com o atalho para Aplicações, para arrastar e instalar.
STAGE="${WORK}/dmg"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "${STAGE}/Applications"
cp "${REPO_ROOT}/packaging/macos/LEIA-ME-MAC.txt" "${STAGE}/LEIA-ME.txt"

mkdir -p "$OUT_DIR"
DMG="${OUT_DIR}/RustSimu-macos-universal.dmg"
rm -f "$DMG"
hdiutil create -volname "RustSimu ${VERSION}" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
echo "Gerado: $DMG"
