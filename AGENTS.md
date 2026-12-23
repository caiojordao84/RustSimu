# RustSimu — AGENTS.md

Instruções compactas para agentes de IA que desenvolvem neste repositório. Cada item responde: "O agente provavelmente perderia isso sem ajuda?" Se não, não está aqui.

---

## Comandos (executar nesta ordem)

```bash
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test --all-targets        # suíte completa: deve ficar 100% verde
cargo run                       # abre a aplicação (Slint, crates/rustsimu-app)
cargo run --release             # modo release
```

Não informe um número fixo de testes: a suíte cresceu além dos 78/86 citados em versões antigas deste arquivo. O que importa é que `cargo test --all-targets` termine com zero falhas e zero warnings do clippy.

## Pré-requisitos e quirks do toolchain

* **Linux**: `pkg-config libxkbcommon-dev libfontconfig1-dev` (o README lista por distro). CI instala também `desktop-file-utils` para validar scripts de empacotamento.
* **Iced 0.13 exatamente**: não "modernizar" para APIs de outras versões (`iced::application`, `Element<'_, Message>`, `Stack`, `canvas::Program`).
* **`crates/rustsimu-app/build.rs`**: compila a interface `.slint` e embute manifesto/ícone/versão do Windows apenas no target `x86_64-pc-windows-msvc`. Em outros alvos emite apenas avisos.
* **Workspace**: membros `.` (interface anterior, em Iced), `crates/rustsimu-app` (a aplicação, em Slint), `crates/rustsimu-core` e `crates/ct-parser`. Os membros por omissão são todos menos o `ct-parser`, por isso `cargo clippy` e `cargo test --all-targets` verificam as duas interfaces e o núcleo. `cargo run` abre a aplicação Slint; a do Iced abre com `cargo run -p cade-simu-rs --bin cade-simu-rs`.
* **Versão**: uma só, em `[workspace.package]` no `Cargo.toml` da raiz. Os scripts de empacotamento leem a primeira linha `version = "` desse ficheiro.
* **Aplicação em Slint** (`crates/rustsimu-app`, Fases 11 e 12): a mesma para computador, tablet e telemóvel. Abrir um projeto: `cargo run -- projeto.json` (ou uma pasta, para o menu); `RUSTSIMU_JANELA=390x844` abre com o tamanho de um telemóvel e `RUSTSIMU_APARELHO=1` mostra a interface dos aparelhos (sem barra de menus). Slint sob GPLv3. APK de testes: `packaging/android/build-apk.sh` (JDK, SDK 35, NDK r30 em `~/Android/Sdk`); o código `cfg(target_os = "android")` só é compilado aí, no CI pelo `.github/workflows/android.yml`; `cargo clippy` e os testes não o veem.
* **Núcleo sem Iced** (`crates/rustsimu-core`): modelo, símbolos, simulação, i18n, ficheiros e exportação. Nunca lhe juntar `iced`, `rfd` nem nada de janelas. O crate principal reexporta os módulos com os mesmos nomes (`crate::model`, `cade_simu_rs::sim`). Um item que a interface usa tem de ser `pub`, não `pub(crate)`. Cores do Iced ficam em `src/wire_ink.rs`.
* **Regras de edição e biblioteca** (o que está sob o cursor, encaixe, colocar peças, traçar fios, grupos e procura): ficam em `rustsimu_core::{editing, library}`, e o que cada propriedade altera numa peça em `rustsimu_core::properties`, usadas pelo Iced e pelo Slint. Não as repetir numa das interfaces. O desenho da folha também está no núcleo: `rustsimu_core::sheet_view` escreve formas em `rustsimu_core::scene`, e cada interface só as reproduz (`canvas_view::replay` no Iced).
* **Windows CI**: ativa `git config --system core.longpaths true` antes do checkout (caminhos longos do QET).

## Regras inegociáveis

* Suíte verde + `cargo fmt --check` + `clippy -D warnings` sem avisos antes de encerrar o turno / commitar.
* **Nunca** `git push`, `git tag` ou `git push --force` sem autorização explícita do usuário.
* Commits: Conventional Commits em Português do Brasil (`feat(ui):`, `fix(sim):`, `refactor(core):`, `test(integration):`).
* Preservar comentários de engenharia reversa `// RE: 0x...` (mapeiam o binário original do CADe_SIMU).
* README: `README.md` em português de Portugal, com traduções em `README.pt-BR.md`, `README.es.md` e `README.en.md`; uma mudança num vai para os quatro.
* Zero emojis na UI: somente ícones SVG (`crate::icons`).
* Peças elétricas (comando e potência, e atuadores com bornes elétricos): o nome de cada borne vem das propriedades da peça (`item.pins`, escrito pela folha em `label_pos`). Nunca o escrever no desenho (`TEXT` nos comandos, `<text>`/`<tspan>` no SVG); o teste `nenhum_desenho_escreve_o_nome_de_um_borne` vigia isto.
* Peças de ar e óleo (pneumática, hidráulica e atuadores com eletroválvula embutida): todas as vias de ar/óleo são desenhadas, no estilo das válvulas (borne com o número, escape com o triângulo). Um atuador com solenoide tem os bornes elétricos por cima do corpo e, por baixo, a alimentação `1` e os escapes `3`/`5`, e só se move com ar na via 1 (a mola não precisa de ar). Nunca há peça de fluidos sem vias; o teste `todas_as_pecas_de_ar_e_oleo_mostram_as_vias` vigia isto.
* Não alterar structs/enums de `model.rs` sem sincronizar atômico em `sim/`, `canonical.rs`, `symbols.rs` e `io.rs` (todos em `crates/rustsimu-core/src/`).

## Formato de projeto

* Salvar nativo (multipágina): `.toml` (padrão), `.json` ou `.qet`.
* `.cad` (legado, monofolha) é **somente importação/exportação** — nunca rota de salvamento nativo (perderia páginas adicionais).

## CI

Rodada em push/PR para `main` (Linux, Windows, macOS e o APK de Android). Linux valida fmt, clippy, testes **e** scripts/metadados de empacotamento (`packaging/linux/*.sh`, `packaging/macos/build-dmg.sh`, `.desktop`, manifest, XML, `Info.plist`). Windows e macOS rodam `cargo check --all-targets` + `cargo test --all-targets`.

A release (`release.yml`, em tags `v*` ou manual) compila o `rustsimu-app` e gera os pacotes Windows (zip portátil + instalador Inno Setup), Linux (tar.gz, AppImage, deb, rpm) e macOS (`.dmg` universal), e o APK arm64 (`android.yml`, também chamado pelo `ci.yml`), assinado com os segredos `ANDROID_KEYSTORE_BASE64` e `ANDROID_KEYSTORE_PASSWORD`; sem eles leva uma chave de testes diferente em cada execução e não atualiza versões instaladas. A assinatura Windows só acontece se existirem os segredos `WINDOWS_CERT_PFX_BASE64` e `WINDOWS_CERT_PASSWORD` (`packaging/windows/sign.ps1`); sem eles os pacotes saem por assinar. O ícone vem de `logos/icon.svg` → `packaging/icons/` (svg, png, png 1024, ico).

## Subagentes OpenCode

`.opencode/agents/` contém `compat-cad`, `iced-ui`, `normas-iec-iso`, `refactor-surgeon` e `sim-engineer`. Este `AGENTS.md` (raiz) é a fonte única de verdade para eles (§ regras eletrotécnicas, engenharia e entrega).
