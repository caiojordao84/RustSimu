#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 3 ]]; then
  echo "Uso: $0 <binary_path> <raw_version> <output_dir>" >&2
  exit 1
fi

BIN_PATH="$1"
RAW_VER="$2"
OUT_DIR="$3"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Erro: binário não encontrado em '$BIN_PATH'." >&2
  exit 1
fi

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

APPDIR="${TMPDIR}/RustSimu.AppDir"
# O appimagetool procura os metadados com o nome do .desktop, e o AppStream quer os dois com o id.
APP_ID="io.github.caiojordao84.RustSimu"
mkdir -p \
  "${APPDIR}/usr/bin" \
  "${APPDIR}/usr/lib" \
  "${APPDIR}/usr/share/rustsimu" \
  "${APPDIR}/usr/share/applications" \
  "${APPDIR}/usr/share/icons/hicolor/scalable/apps" \
  "${APPDIR}/usr/share/icons/hicolor/256x256/apps" \
  "${APPDIR}/usr/share/metainfo"

install -m 0755 "$BIN_PATH" "${APPDIR}/usr/bin/rustsimu"
cp -a "${REPO_ROOT}/symbols_qet" "${APPDIR}/usr/share/rustsimu/"
cp -a "${REPO_ROOT}/Projetos" "${APPDIR}/usr/share/rustsimu/"
install -m 0644 "${REPO_ROOT}/packaging/linux/rustsimu.desktop" "${APPDIR}/usr/share/applications/${APP_ID}.desktop"
install -m 0644 "${REPO_ROOT}/packaging/linux/rustsimu.desktop" "${APPDIR}/${APP_ID}.desktop"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.svg" "${APPDIR}/usr/share/icons/hicolor/scalable/apps/rustsimu.svg"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.png" "${APPDIR}/usr/share/icons/hicolor/256x256/apps/rustsimu.png"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.png" "${APPDIR}/rustsimu.png"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.png" "${APPDIR}/.DirIcon"
sed "s/>rustsimu\.desktop</>${APP_ID}.desktop</" "${REPO_ROOT}/packaging/linux/${APP_ID}.metainfo.xml" \
  > "${APPDIR}/usr/share/metainfo/${APP_ID}.appdata.xml"

# Empacota apenas libxkbcommon.so.0 (opcional em algumas distros mínimas);
# nunca empacotar libc, libfontconfig, libGL, libEGL, libX11, libwayland ou libvulkan.
XKB_PATH="$(ldd "$BIN_PATH" 2>/dev/null | awk '/libxkbcommon\.so\.0 =>/ && !f {print $3; f=1}')"
if [[ -z "$XKB_PATH" ]]; then
  XKB_PATH="$(ldconfig -p 2>/dev/null | awk '/libxkbcommon\.so\.0 \(libc6,x86-64\)/ && !f {print $NF; f=1}')"
fi
if [[ -n "$XKB_PATH" && -e "$XKB_PATH" ]]; then
  install -m 0755 "$(readlink -f "$XKB_PATH")" "${APPDIR}/usr/lib/libxkbcommon.so.0"
fi

cat > "${APPDIR}/AppRun" <<'EOF'
#!/bin/sh
set -eu
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
export RUSTSIMU_DATA_DIR="${HERE}/usr/share/rustsimu"
export LD_LIBRARY_PATH="${HERE}/usr/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
exec "${HERE}/usr/bin/rustsimu" "$@"
EOF
chmod 0755 "${APPDIR}/AppRun"

TOOL="${APPIMAGETOOL:-}"
if [[ -z "$TOOL" ]]; then
  if command -v appimagetool >/dev/null 2>&1; then
    TOOL="$(command -v appimagetool)"
  else
    TOOL="${TMPDIR}/appimagetool-x86_64.AppImage"
    curl -fsSL \
      "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage" \
      -o "$TOOL"
    chmod 0755 "$TOOL"
  fi
fi

mkdir -p "$OUT_DIR"
OUT_APPIMAGE="${OUT_DIR}/RustSimu-linux-x86_64.AppImage"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 VERSION="${RAW_VER#v}" "$TOOL" "$APPDIR" "$OUT_APPIMAGE"
chmod 0755 "$OUT_APPIMAGE"
echo "Gerado: $OUT_APPIMAGE"
