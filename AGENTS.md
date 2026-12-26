# RustSimu — AGENTS.md

Instruções compactas para agentes de IA que desenvolvem neste repositório. Cada item responde: "O agente provavelmente perderia isso sem ajuda?" Se não, não está aqui.

---

## Comandos (executar nesta ordem)

```bash
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test --workspace --all-targets   # suíte completa: deve ficar 100% verde
cargo run                       # abre a aplicação (Slint, crates/rustsimu-app)
cargo run --release             # modo release
```

Não informe um número fixo de testes: a suíte cresceu além dos 78/86 citados em versões antigas deste arquivo. O que importa é que `cargo test --workspace --all-targets` termine com zero falhas e zero warnings do clippy.

## Pré-requisitos e quirks do toolchain

* **Linux**: `pkg-config libxkbcommon-dev libfontconfig1-dev` (o README lista por distro). CI instala também `desktop-file-utils` para validar scripts de empacotamento.
* **`crates/rustsimu-app/build.rs`**: compila a interface `.slint` e embute manifesto/ícone/versão do Windows apenas no target `x86_64-pc-windows-msvc`. Em outros alvos emite apenas avisos.
* **Workspace**: `crates/rustsimu-app` (a aplicação, em Slint), `crates/rustsimu-core` (o núcleo), `crates/fluidos` (o cálculo de ar e óleo) e `crates/ct-parser` (só a leitura do `.ct`); a raiz não tem pacote. Os membros por omissão são a aplicação e o núcleo: `cargo run` abre a aplicação, e só com `--workspace` se verificam as quatro. A interface antiga, em Iced, saiu em 25/12/2026; está no histórico até `f282d3bf`.
* **Testes**: os de um módulo em `src/<nome>/tests.rs` (nunca `mod tests { … }` no meio do código); os que juntam partes do núcleo em `crates/rustsimu-core/tests/<assunto>/`, um programa por assunto (ver o `README.md` dessa pasta); os do leitor de `.ct` em `crates/ct-parser/tests/leitura`; os do cálculo de ar e óleo em `crates/fluidos/tests/calculo`; os da edição na folha em `crates/rustsimu-app/tests/edicao.rs`. Correm com a pasta do crate como pasta atual: um ficheiro da raiz (`Projetos/`, `simbolos/`) abre-se a partir de `CARGO_MANIFEST_DIR`, senão não se encontra. Um teste nunca passa por faltar um ficheiro. Um projeto só de ensaio vai para `crates/rustsimu-core/tests/fixtures/projetos`: a pasta `Projetos/` é a dos exemplos e vai nos pacotes.
* **Conversor de elementos** (`.elmt` para as nossas bibliotecas): `cargo run -p rustsimu-core --bin elmt2svg -- <pasta>`.
* **Retrato do programa** (`crates/rustsimu-app/examples/retrato`): guarda em `.retrato/` (fora do git) tudo o que o programa produz e diz o que mudou. Uma limpeza ou uma mudança de sítio tem de dar zero diferenças: `cargo run --release -p rustsimu-app --example retrato -- comparar .retrato` (cerca de 45 s; os ficheiros mudados ficam em `.retrato/agora/`). As janelas têm um guião à parte, `janelas.py`, na mesma pasta, com os comandos no início. Quando a mudança é de propósito, ver as diferenças, apagar `.retrato/` e pôr `tirar` em vez de `comparar`. A importação de `.ct`, o APK e a impressão ficam de fora.
* **Versão**: uma só, em `[workspace.package]` no `Cargo.toml` da raiz. As notas de cada versão estão no `CHANGELOG.md`, para quem usa o programa; a página de versões tira-as daí pelo título (`## 0.0.3`). Os scripts de empacotamento leem a primeira linha `version = "` desse ficheiro.
* **Aplicação em Slint** (`crates/rustsimu-app`, Fases 11 e 12): a mesma para computador, tablet e telemóvel. Abrir um projeto: `cargo run -- projeto.json` (ou uma pasta, para o menu); `RUSTSIMU_JANELA=390x844` abre com o tamanho de um telemóvel e `RUSTSIMU_APARELHO=1` mostra a interface dos aparelhos (sem barra de menus; com `dedo` em vez de `1`, o rato faz de dedo); `RUSTSIMU_TEMPOS=1` mostra na barra de baixo quanto demora cada desenho da folha. Slint sob GPLv3. APK de testes: `packaging/android/build-apk.sh` (JDK, SDK 35, NDK r30 em `~/Android/Sdk`); o código `cfg(target_os = "android")` só é compilado aí, no CI pelo `.github/workflows/android.yml`; `cargo clippy` e os testes não o veem.
* **Guia do editor de símbolos** (`crates/rustsimu-app/src/windows/guide.rs`): um PDF que o programa faz nas quatro línguas, com as figuras desenhadas pelo próprio editor. Depois de mudar o editor ou o guia, refazer os de `Docs/utilizador/` com `cargo test -p rustsimu-app --lib escreve_o_guia_em_docs -- --ignored`.
* **Atalhos dos menus no Slint**: chegam antes das teclas dos campos de texto. Um item cujo atalho também serve num campo (`Ctrl+V`, `Ctrl+A`, `Ctrl+Z`…) tem de levar `!Typing.on` no `enabled`.
* **Núcleo sem interface** (`crates/rustsimu-core`): modelo, símbolos, simulação, i18n, ficheiros e exportação. Nunca lhe juntar `slint`, `rfd` nem nada de janelas. Um item que a interface usa tem de ser `pub`, não `pub(crate)`.
* **Pastas do núcleo** (`crates/rustsimu-core/src`): cada uma só usa as que estão à esquerda dela: `text` < `base` < `model` < `symbols` < `sim` < `project` < `sheet` < `library` < `files` < `editing` < `export`. Um tipo ou uma função de que duas pastas precisam vai para a da esquerda; nunca se cria um uso ao contrário. `base` é o que não sabe de esquemas (pastas do sistema, codificações, medir letras, folhas de cálculo). Os desenhos das peças de ar e óleo estão em `crates/rustsimu-core/desenhos`.
* **README de cada pasta**: cada pasta de código tem o seu, com uma linha por ficheiro e de quem ela depende; um ficheiro novo, apagado ou de outro nome entra lá. Vigia-o o teste `guardiao` (`cargo test -p rustsimu-core --test guardiao`, menos de um segundo depois de compilar), que dá a linha pronta a colar. Também falha se uma pasta do núcleo usar outra à direita dela, se um ficheiro ou uma função passar do tamanho, ou se houver testes no meio do código. Um ficheiro de código começa por uma linha `//!` (`//` no Slint) a dizer o que faz.
* **Documentos** (`Docs/README.md`): `decisoes` (uma página curta por decisão, com o porquê e o que ficou de fora: lê-las antes de propor uma mudança grande, e escrever uma quando o utilizador decidir algo que dure), `normas`, `utilizador` e `historico`. O que está em `historico` já não vale, nem os caminhos.
* **Pastas da aplicação** (`crates/rustsimu-app`): `src/app` (arranque, estado, projetos abertos, placa gráfica), `src/sheet` (editar e ver a folha, gestos, painéis), `src/windows` (uma por janela); `ui/` tem a mesma divisão, mais `controls/` e `icons/`. Cada ficheiro da folha ou de uma janela liga os seus próprios botões, numa função `connect`, com a macro `on!` (`src/app/link.rs`); `src/app/start.rs` chama-as todas.
* **Janela principal no Slint**: o que ela mostra e os botões dela estão no global `App` (`ui/app/state.slint`), que no Rust é `ui.app()`; as barras, a folha e os menus leem-no diretamente. O tamanho da janela chega lá por `WindowSpace`. A barra de menus só pode estar numa janela: `AppWindow` herda de `MenuWindow` (`ui/app/menus.slint`), e o conteúdo entra pelo `Rectangle { @children }` dela, senão tapa a barra. O Rust não vê as propriedades que uma janela herda.
* **Tamanho dos ficheiros**: até 800 linhas, e uma função até 150. Só as tabelas de dados (catálogo de símbolos, línguas) podem passar; a lista delas está em `tests/guardiao/tamanhos.rs`. Um ficheiro que cresce parte-se numa pasta com o nome dele (`sheet/draw.rs` e `sheet/draw/`), por assunto.
* **Regras de edição e biblioteca** (o que está sob o cursor, encaixe, colocar peças, traçar fios, grupos e procura): ficam em `rustsimu_core::{editing, library}`, e o que cada propriedade altera numa peça em `rustsimu_core::editing::properties`. O catálogo de artigos (fora do projeto, na pasta da aplicação) está em `rustsimu_core::library::articles`, as bibliotecas de símbolos do utilizador (pasta com `biblioteca.toml` e `.svg`; a peça da folha guarda em `item.library` o desenho e simula pelo tipo da peça nossa, e o projeto leva os desenhos em `ProjectDocument.symbols`) em `rustsimu_core::library::libraries`, o editor de símbolos em `rustsimu_core::library::libraries::editor` (a interface diz onde se tocou e mostra a `Picture`; a janela está em `ui/windows/symbol-editor.slint` e `src/windows/symbol_editor.rs`, e nas pastas com os mesmos nomes), os símbolos do programa em `simbolos/IEC` (os nossos) e `simbolos/QET`, com um `biblioteca.toml` no mesmo formato, lido por `rustsimu_core::symbols::canonical` (os `id` e `slug` estão nos projetos: não mudam; ver `Docs/normas/Esquema-Nomes-Simbolos.md`), e as regras da verificação do projeto em `rustsimu_core::project::checks` (uma peça nova com bornes opcionais tem de lá entrar, senão dá avisos falsos; uma de ar ou de óleo entra em `checks::fluids`, com as vias por onde passa e as que têm de receber pressão). As folhas por local e função, e a ordem em que ficam, estão em `rustsimu_core::sheet::sheet_tree`. Não as repetir na interface. O desenho da folha também está no núcleo: `rustsimu_core::sheet::sheet_view` escreve formas em `rustsimu_core::base::scene`, e a aplicação só as reproduz (`src/app/gpu.rs`). O que segue o rato (a peça ou o fio a colocar, a mira, as guias) é da aplicação.
* **Blocos prontos**: `rustsimu_core::editing::circuits` faz um bloco da seleção, coloca-o e dá-lhe TAGs livres (`editing/tags.rs`, as mesmas regras de colar e duplicar); os do programa estão em `circuits/gallery.rs`, e o teste `os_blocos_do_programa_estao_certos` exige que a verificação do projeto não lhes encontre nada. Os nomes e as descrições deles são chaves do catálogo das línguas, mostradas com `Circuit::localized` (um texto que parece por usar pode ser destes). A janela está em `src/windows/circuits.rs` e `ui/windows/circuits.slint` (o global é `Circuits`; `Blocks` é o da legenda). As pastas do utilizador, um ficheiro por bloco ou por modelo de legenda, são uma `rustsimu_core::base::shelf::Shelf`.
* **Legenda da folha** (carimbo, *title block*): `rustsimu_core::sheet::title_block` tem os modelos do programa, o cálculo de onde fica cada texto (`layout`, um só para o ecrã, SVG, PDF, PNG e DXF), as regras do editor em tabela (`editor`) e a troca com `.titleblock` (`exchange`); o tipo do modelo, que vai no projeto, está em `rustsimu_core::model::title_block`. A janela está em `src/windows/title_blocks.rs` e `ui/windows/title-blocks.slint`. O número da folha conta-se com `model::title_block::stamp`; não o escrever à mão em `title_block.sheet`.
* **Textos da folha**: o tamanho é em unidades da folha (`TAG_TEXT`, `PIN_TEXT`… em `sheet/labels.rs`) e passa por `letter()` em `sheet/sheet_view.rs`. Nunca pôr um mínimo ou um máximo em pixéis: ao afastar, o texto saía da caixa.
* **Medida da folha**: a do papel, em `project::xref::sheet_dimensions` (A4 deitado: 330 × 233,3 u), igual no ecrã e na exportação.
* **Projetos abertos** (`src/app/open.rs`, `ui/app/projects.slint`): o projeto à vista está em `State` (`editor`, `view`…) e os outros guardados ao lado; mudar de separador troca-os. Um campo novo de `State` que seja do projeto tem de ir também nessa troca.
* **Windows CI**: ativa `git config --system core.longpaths true` antes do checkout (caminhos longos do QET).

## Regras inegociáveis

* Suíte verde + `cargo fmt --check` + `clippy -D warnings` sem avisos antes de encerrar o turno / commitar.
* **Nunca** `git push`, `git tag` ou `git push --force` sem autorização explícita do usuário.
* Commits: Conventional Commits em Português do Brasil (`feat(ui):`, `fix(sim):`, `refactor(core):`, `test(integration):`).
* Preservar comentários de engenharia reversa `// RE: 0x...` (mapeiam o binário original do CADe_SIMU).
* README da raiz: `README.md` em português de Portugal, com traduções em `README.pt-BR.md`, `README.es.md` e `README.en.md`; uma mudança num vai para os quatro. As imagens são do programa em cada língua (`Docs/imagens/<língua>`) e tiram-se com `examples/retrato/imagens.py`.
* Zero emojis na UI: somente ícones SVG (`crate::icons`).
* Peças elétricas (comando e potência, e atuadores com bornes elétricos): o nome de cada borne vem das propriedades da peça (`item.pins`, escrito pela folha em `label_pos`). Nunca o escrever no desenho (`TEXT` nos comandos, `<text>`/`<tspan>` no SVG); o teste `nenhum_desenho_escreve_o_nome_de_um_borne` vigia isto.
* Peças de ar e óleo (pneumática, hidráulica e atuadores com eletroválvula embutida): todas as vias de ar/óleo são desenhadas, no estilo das válvulas (borne com o número, escape com o triângulo). Um atuador com solenoide tem os bornes elétricos por cima do corpo e, por baixo, a alimentação `1` e os escapes `3`/`5`, e só se move com ar na via 1 (a mola não precisa de ar). Nunca há peça de fluidos sem vias; o teste `todas_as_pecas_de_ar_e_oleo_mostram_as_vias` vigia isto.
* Não alterar structs/enums de `model/` sem sincronizar atômico em `sim/`, `symbols/` (com `canonical.rs`) e `files/io.rs` (todos em `crates/rustsimu-core/src/`).

## Formato de projeto

* Salvar nativo (multipágina): `.toml` (padrão), `.json` ou `.qet`.
* `.cad` (legado, monofolha) é **somente importação/exportação** — nunca rota de salvamento nativo (perderia páginas adicionais).

## CI

Rodada em push/PR para `main` (Linux, Windows, macOS e o APK de Android). Linux valida fmt, clippy, testes **e** scripts/metadados de empacotamento (`packaging/linux/*.sh`, `packaging/macos/build-dmg.sh`, `.desktop`, manifest, XML, `Info.plist`). Windows e macOS rodam `cargo check --all-targets` + `cargo test --all-targets`.

A release (`release.yml`, em tags `v*` ou manual) compila o `rustsimu-app` e gera os pacotes Windows (zip portátil + instalador Inno Setup), Linux (tar.gz, AppImage, deb, rpm) e macOS (`.dmg` universal), e o APK arm64 (`android.yml`, também chamado pelo `ci.yml`), assinado com os segredos `ANDROID_KEYSTORE_BASE64` e `ANDROID_KEYSTORE_PASSWORD`; sem eles leva uma chave de testes diferente em cada execução e não atualiza versões instaladas. A assinatura Windows só acontece se existirem os segredos `WINDOWS_CERT_PFX_BASE64` e `WINDOWS_CERT_PASSWORD` (`packaging/windows/sign.ps1`); sem eles os pacotes saem por assinar. O ícone vem de `logos/icon.svg` → `packaging/icons/` (svg, png, png 1024, ico).

## Subagentes OpenCode

`.opencode/agents/` contém `compat-cad`, `normas-iec-iso`, `refactor-surgeon`, `sim-engineer` e `slint-ui`. Este `AGENTS.md` (raiz) é a fonte única de verdade para eles (§ regras eletrotécnicas, engenharia e entrega).
