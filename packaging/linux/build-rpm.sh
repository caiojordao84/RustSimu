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
  RPM_VER="${CLEAN_VER%%-*}"
  PRE_TAG="${CLEAN_VER#*-}"
  PRE_TAG="${PRE_TAG//-/.}"
  RPM_REL="0.${PRE_TAG}"
else
  RPM_VER="${CLEAN_VER}"
  RPM_REL="1"
fi

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

STAGE="${TMPDIR}/stage"
RPMTOP="${TMPDIR}/rpmbuild"
mkdir -p \
  "${STAGE}/usr/bin" \
  "${STAGE}/usr/share/rustsimu" \
  "${STAGE}/usr/share/doc/rustsimu" \
  "${STAGE}/usr/share/applications" \
  "${STAGE}/usr/share/icons/hicolor/scalable/apps" \
  "${STAGE}/usr/share/icons/hicolor/256x256/apps" \
  "${STAGE}/usr/share/metainfo" \
  "${RPMTOP}/BUILD" \
  "${RPMTOP}/RPMS" \
  "${RPMTOP}/SOURCES" \
  "${RPMTOP}/SPECS" \
  "${RPMTOP}/SRPMS"

install -m 0755 "$BIN_PATH" "${STAGE}/usr/bin/rustsimu"
cp -a "${REPO_ROOT}/symbols_qet" "${STAGE}/usr/share/rustsimu/"
cp -a "${REPO_ROOT}/Projetos" "${STAGE}/usr/share/rustsimu/"
install -m 0644 "${REPO_ROOT}/README.md" "${STAGE}/usr/share/doc/rustsimu/README.md"
install -D -m 0644 "${REPO_ROOT}/LICENSE" "${STAGE}/usr/share/licenses/rustsimu/LICENSE"
install -m 0644 "${REPO_ROOT}/packaging/linux/rustsimu.desktop" "${STAGE}/usr/share/applications/rustsimu.desktop"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.svg" "${STAGE}/usr/share/icons/hicolor/scalable/apps/rustsimu.svg"
install -m 0644 "${REPO_ROOT}/packaging/icons/rustsimu.png" "${STAGE}/usr/share/icons/hicolor/256x256/apps/rustsimu.png"
install -m 0644 "${REPO_ROOT}/packaging/linux/io.github.caiojordao84.RustSimu.metainfo.xml" "${STAGE}/usr/share/metainfo/io.github.caiojordao84.RustSimu.metainfo.xml"

find "${STAGE}/usr/share/rustsimu" -type d -exec chmod 0755 {} +
find "${STAGE}/usr/share/rustsimu" -type f -exec chmod 0644 {} +

rpmbuild -bb \
  --target x86_64 \
  --define "_topdir ${RPMTOP}" \
  --define "pkg_version ${RPM_VER}" \
  --define "pkg_release ${RPM_REL}" \
  --define "stage_dir ${STAGE}" \
  "${REPO_ROOT}/packaging/linux/rustsimu.spec"

BUILT_RPM="$(find "${RPMTOP}/RPMS" -name '*.rpm' -type f | awk 'NR==1 {print}')"
if [[ -z "$BUILT_RPM" ]]; then
  echo "Erro: nenhum .rpm foi gerado pelo rpmbuild." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
OUT_RPM="${OUT_DIR}/RustSimu-linux-x86_64.rpm"
cp -f "$BUILT_RPM" "$OUT_RPM"
echo "Gerado: $OUT_RPM"
