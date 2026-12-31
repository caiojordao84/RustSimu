# Os pacotes

Um script por sistema. Todos levam o programa, a pasta [`simbolos/`](../simbolos/README.md) e a licença; os do computador
levam também os [`Projetos/`](../Projetos/README.md). A versão é a do `Cargo.toml` da raiz.

| Ficheiro | O que faz |
|---|---|
| `linux/build-appimage.sh` | O AppImage |
| `linux/build-deb.sh` | O `.deb`, para Debian e Ubuntu |
| `linux/build-rpm.sh` e `linux/rustsimu.spec` | O `.rpm`, para Fedora e openSUSE |
| `linux/rustsimu.desktop` e `linux/io.github.caiojordao84.RustSimu.metainfo.xml` | O atalho e a ficha do programa nas lojas |
| `macos/build-dmg.sh` e `macos/Info.plist` | O `RustSimu.app` e o `.dmg` |
| `macos/LEIA-ME-MAC.txt` | Como abrir um programa sem certificado da Apple |
| `windows/rustsimu.iss` | O instalador, feito com o Inno Setup |
| `windows/rustsimu.rc` e `windows/rustsimu.manifest` | O ícone, a versão e as permissões do `.exe`; quem os usa é o `build.rs` da aplicação |
| `windows/sign.ps1` | A assinatura, se houver certificado |
| `windows/LEIA-ME-PORTATIL.txt` | Vai no `.zip` portátil |
| `android/build-apk.sh` e `android/AndroidManifest.xml` | O APK arm64, sem Gradle |
| `android/java/…/RustSimuActivity.java` | O seletor de ficheiros e o que só existe em Java |
| `web/build-web.sh` e `web/dados.py` | A página do navegador, em `dist/web`: o programa em WebAssembly, e os símbolos e exemplos num só ficheiro |
| `web/index.html`, `web/pagina.js` e `web/guarda.js` | O que a página mostra enquanto abre, o que faz pelo programa (escolher e descarregar ficheiros) e o que guarda entre visitas |
| `icons/` | O ícone em cada tamanho: `*.svg`, `*.png` e `*.ico`. Vem de `logos/icon.svg` |

## O que corre no GitHub

| Ficheiro | Quando | O que faz |
|---|---|---|
| `../.github/workflows/ci.yml` | A cada push e pull request para `main` | Formatação, avisos e testes em Linux, Windows e macOS, o APK e a página do navegador (sem a publicar) |
| `../.github/workflows/release.yml` | Numa tag `v*`, ou à mão | Todos os pacotes, com as notas tiradas do `CHANGELOG.md`. Ao publicar, põe também a página do navegador no GitHub Pages (uma vez, no repositório: Settings > Pages > Source: GitHub Actions) |
| `../.github/workflows/android.yml` | Chamado pelos dois | O APK |

As chaves para assinar estão nos segredos do repositório e nunca em ficheiros. Sem elas os pacotes fazem-se na mesma:
os de Windows saem por assinar, e o APK leva uma chave de testes que não atualiza uma versão já instalada.
