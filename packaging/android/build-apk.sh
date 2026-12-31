#!/usr/bin/env bash
# Monta o APK da aplicação (arm64) com as ferramentas do SDK, sem Gradle.
# Assinatura: com ANDROID_KEYSTORE (ficheiro) e ANDROID_KEYSTORE_PASSWORD usa essa chave; sem
# elas usa uma chave de testes local. O Android só atualiza a aplicação se a chave for a mesma.
#
# Uso: packaging/android/build-apk.sh [pasta de saída]
# Com MEDIDA=1 faz outra aplicação, «rustsimu.medida», para medir a fluidez num aparelho ao lado da
# instalada: `run-as` escreve-lhe os projetos e o ficheiro `tempos` (com `2`), e o registo sai no `logcat`.
# Precisa de: JDK, SDK (platforms;android-35, build-tools;35.0.1), NDK r30 e
#             `rustup target add aarch64-linux-android`.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist}"
mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
cd "$REPO_ROOT"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-${ANDROID_HOME}/ndk/30.0.16248370}"
export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
export ANDROID_PLATFORM="${ANDROID_PLATFORM:-android-35}"
export ANDROID_BUILD_TOOLS_VERSION="${ANDROID_BUILD_TOOLS_VERSION:-35.0.1}"
MIN_SDK=26
TARGET=aarch64-linux-android
TOOLS="${ANDROID_HOME}/build-tools/${ANDROID_BUILD_TOOLS_VERSION}"
PLATFORM_JAR="${ANDROID_HOME}/platforms/${ANDROID_PLATFORM}/android.jar"
LLVM="${ANDROID_NDK_ROOT}/toolchains/llvm/prebuilt/linux-x86_64/bin"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
IFS=. read -r MAJOR MINOR PATCH <<< "$VERSION"
# O Android recusa atualizar para um código menor: os testes anteriores (0.4.0) tinham 400.
VERSION_CODE=$((1000 + MAJOR * 10000 + MINOR * 100 + PATCH))

for f in "$PLATFORM_JAR" "$TOOLS/aapt2" "$TOOLS/d8" "$LLVM/${TARGET}${MIN_SDK}-clang"; do
  [ -e "$f" ] || { echo "Falta: $f" >&2; exit 1; }
done

export CC_aarch64_linux_android="$LLVM/${TARGET}${MIN_SDK}-clang"
export CXX_aarch64_linux_android="$LLVM/${TARGET}${MIN_SDK}-clang++"
export AR_aarch64_linux_android="$LLVM/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
cargo build --release --locked --lib -p rustsimu-app --target "$TARGET"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/apk/lib/arm64-v8a" "$WORK/apk/assets" "$WORK/res/mipmap-xxxhdpi"
"$LLVM/llvm-strip" -o "$WORK/apk/lib/arm64-v8a/librustsimu_app.so" \
  "target/${TARGET}/release/librustsimu_app.so"
# O Skia usa a biblioteca padrão de C++ do NDK, que tem de ir no APK.
if "$LLVM/llvm-readelf" -d "$WORK/apk/lib/arm64-v8a/librustsimu_app.so" | grep -q 'libc++_shared.so'; then
  cp "$LLVM/../sysroot/usr/lib/${TARGET}/libc++_shared.so" "$WORK/apk/lib/arm64-v8a/"
fi
# A atividade em Java que mostra o seletor de ficheiros.
mkdir -p "$WORK/classes"
javac --release 11 -Xlint:-options -classpath "$PLATFORM_JAR" -d "$WORK/classes" \
  $(find packaging/android/java -name '*.java')
"$TOOLS/d8" --release --min-api "$MIN_SDK" --lib "$PLATFORM_JAR" --output "$WORK/apk" \
  $(find "$WORK/classes" -name '*.class')
cp LICENSE "$WORK/apk/assets/"
cp -r simbolos "$WORK/apk/assets/"
FILES="$(cd "$WORK/apk/assets" && find simbolos -type f | LC_ALL=C sort)"
DIGEST="$(cd "$WORK/apk/assets" && printf '%s\n' "$FILES" | tr '\n' '\0' | xargs -0 sha256sum | sha256sum | cut -d' ' -f1)"
printf '%s\n%s\n' "$DIGEST" "$FILES" > "$WORK/apk/assets/symbols.index"
cp packaging/icons/rustsimu.png "$WORK/res/mipmap-xxxhdpi/ic_launcher.png"

"$TOOLS/aapt2" compile --dir "$WORK/res" -o "$WORK/res.zip"
MEASURE=()
if [ -n "${MEDIDA:-}" ]; then
  MEASURE=(--debug-mode --rename-manifest-package io.github.caiojordao84.rustsimu.medida)
fi
"$TOOLS/aapt2" link "${MEASURE[@]}" -o "$WORK/base.apk" -I "$PLATFORM_JAR" \
  --manifest packaging/android/AndroidManifest.xml \
  --min-sdk-version "$MIN_SDK" --target-sdk-version "${ANDROID_PLATFORM#android-}" \
  --version-code "$VERSION_CODE" --version-name "$VERSION" "$WORK/res.zip"
(cd "$WORK/apk" && python3 - "$WORK/base.apk" <<'PY'
import os, sys, zipfile
with zipfile.ZipFile(sys.argv[1], "a") as z:
    for root, _, files in sorted(os.walk(".")):
        for name in sorted(files):
            path = os.path.relpath(os.path.join(root, name), ".")
            # As bibliotecas ficam sem compressão: o Android carrega-as do próprio APK.
            kind = zipfile.ZIP_STORED if path.endswith(".so") else zipfile.ZIP_DEFLATED
            z.write(path, path, compress_type=kind)
PY
)
"$TOOLS/zipalign" -f -P 16 4 "$WORK/base.apk" "$WORK/aligned.apk"

if [ -n "${ANDROID_KEYSTORE:-}" ]; then
  KEYSTORE="$ANDROID_KEYSTORE"
  : "${ANDROID_KEYSTORE_PASSWORD:?Falta a palavra-passe da chave}"
else
  # Chave só para testes, criada uma vez e fora do repositório.
  KEYSTORE="${ANDROID_DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
  ANDROID_KEYSTORE_PASSWORD=android
fi
export ANDROID_KEYSTORE_PASSWORD
if [ ! -f "$KEYSTORE" ]; then
  [ -z "${ANDROID_KEYSTORE:-}" ] || { echo "Falta: $KEYSTORE" >&2; exit 1; }
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -dname "CN=Android Debug,O=Android,C=US" \
    -keyalg RSA -keysize 2048 -validity 10000
fi
APK="${OUT_DIR}/RustSimu-android-arm64.apk"
"$TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-pass env:ANDROID_KEYSTORE_PASSWORD --out "$APK" "$WORK/aligned.apk"
"$TOOLS/apksigner" verify --verbose "$APK" | head -4
echo "$APK"
