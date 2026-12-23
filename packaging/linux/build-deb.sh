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

CLEAN_VER="${RAW_VER#v}"
if [[ "$CLEAN_VER" == *-* ]]; then
  BASE_VER="${CLEAN_VER%%-*}"
  PRE_TAG="${CLEAN_VER#*-}"
  PRE_TAG="${PRE_TAG//-/.}"
  DEB_VER="${BASE_VER}~${PRE_TAG}-1"
else
  DEB_VER="${CLEAN_VER}-1"
fi

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

STAGE="${TMPDIR}/rustsimu_${DEB_VER}_amd64"
mkdir -p \
  "${STAGE}/DEBIAN" \
  "${STAGE}/usr/bin" \
  "${STAGE}/usr/share/rustsimu" \
  "${STAGE}/usr/share/doc/rustsimu" \
  "${STAGE}/usr/share/applications" \
  "${STAGE}/usr/share/icons/hicolor/scalable/apps" \
  "${STAGE}/usr/share/icons/hicolor/256x256/apps" \
  "${STAGE}/usr/share/metainfo"

install -m 0755 "$BIN_PATH" "${STAGE}/usr/bin/rustsimu"
cp -a "${REPO_ROOT}/symbols_qet" "${STAGE}/usr/share/rustsimu/"
cp -a "${REPO_ROOT}/Projetos" "${STAGE}/usr/share/rustsimu/"
install -m 0644 "${REPO_ROOT}/README.md" "${STAGE}/usr/share/doc/rustsimu/README.md"
install -m 0644 "${REPO_ROOT}/LICENSE" "${STAGE}/usr/share/doc/rustsimu/LICENSE"
install -m 0644 "${REPO_ROOT}/packaging/linux/rustsimu.desktop" "${STAGE}/usr/share/applications/rustsimu.desktop"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.svg" "${STAGE}/usr/share/icons/hicolor/scalable/apps/rustsimu.svg"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.png" "${STAGE}/usr/share/icons/hicolor/256x256/apps/rustsimu.png"
install -m 0644 "${REPO_ROOT}/packaging/linux/io.github.caiojordao84.RustSimu.metainfo.xml" "${STAGE}/usr/share/metainfo/io.github.caiojordao84.RustSimu.metainfo.xml"

# Normaliza permissões dos diretórios e arquivos de dados
find "${STAGE}/usr/share/rustsimu" -type d -exec chmod 0755 {} +
find "${STAGE}/usr/share/rustsimu" -type f -exec chmod 0644 {} +

INSTALLED_SIZE="$(du -sk "${STAGE}/usr" | awk '{print $1}')"

cat > "${STAGE}/DEBIAN/control" <<EOF
Package: rustsimu
Version: ${DEB_VER}
Section: electronics
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_SIZE}
Maintainer: RustSimu Contributors <https://github.com/caiojordao84/RustSimu>
Homepage: https://github.com/caiojordao84/RustSimu
Depends: libc6 (>= 2.35), libgcc-s1, libfontconfig1, libxkbcommon0
Recommends: xdg-desktop-portal, libxkbcommon-x11-0, libegl1, libgl1
Description: Editor CAD Eletrotecnico e Simulador de Comandos Eletricos
 RustSimu e uma reescrita nativa em Rust inspirada no CADe_SIMU 4.0,
 oferecendo simulacao fisica em tempo real, bibliotecas eletricas e
 pneumaticas padronizadas e suporte a .cad, .qet, .json, .toml e .ct.
EOF

cat > "${STAGE}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF

cat > "${STAGE}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF

chmod 0755 "${STAGE}/DEBIAN" "${STAGE}/DEBIAN/postinst" "${STAGE}/DEBIAN/postrm"
chmod 0644 "${STAGE}/DEBIAN/control"

mkdir -p "$OUT_DIR"
OUT_DEB="${OUT_DIR}/RustSimu-linux-x86_64.deb"
dpkg-deb --root-owner-group --build -Zxz "$STAGE" "$OUT_DEB"
echo "Gerado: $OUT_DEB"
