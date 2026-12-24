<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <strong>Português (Brasil)</strong> · <a href="README.es.md">Español</a> · <a href="README.en.md">English</a></p>

# RustSimu

Editor e simulador de circuitos de **comando e potência**, **pneumática** e **hidráulica**, escrito em Rust com interface em [Slint](https://slint.dev) e inspirado no CADe_SIMU. O mesmo aplicativo serve o computador (Windows, Linux e macOS), o tablet e o celular (Android).

Desenhe o esquema, aperte `F5` e veja o circuito funcionar: os contatores atracam, os motores giram, os cilindros avançam e as proteções desarmam.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/app-escuro.png">
    <img src="Docs/imagens/app-claro.png" alt="Uma partida estrela-triângulo sendo simulada no RustSimu" width="760">
  </picture>
</p>

## Baixar

Os pacotes ficam na [página de versões](https://github.com/caiojordao84/RustSimu/releases). Não é preciso ter o Rust instalado.

> [!NOTE]
> A partir da versão 0.0.2, os pacotes trazem este aplicativo. Os anteriores, até a v0.4.0-demo, trazem a interface antiga, feita em Iced.

| Sistema | Arquivo | Como usar |
| --- | --- | --- |
| Windows | `RustSimu-windows-x86_64-setup.exe` | Instalador por usuário, sem senha de administrador |
| Windows | `RustSimu-windows-x86_64-portable.zip` | Extraia tudo, até em um pendrive, e abra `RustSimu.exe` |
| Linux | `RustSimu-linux-x86_64.AppImage` | `chmod +x` e execute |
| Linux | `.deb`, `.rpm`, `.tar.gz` | Debian 12 e Ubuntu 22.04 ou mais recentes, Fedora e openSUSE, ou versão portátil |
| macOS 11 ou mais recente | `RustSimu-macos-universal.dmg` | Arraste para Aplicativos (Apple Silicon e Intel) |
| Android 8 ou mais recente | `RustSimu-android-arm64.apk` | Veja [Instalar no Android](#instalar-no-android) (aparelhos de 64 bits) |

**Se o sistema avisar na primeira abertura:**

- **Windows (SmartScreen):** clique em "Mais informações" e em "Executar mesmo assim". O Controle Inteligente de Aplicativos do Windows 11 não oferece essa opção e bloqueia programas sem assinatura digital.
- **Computadores de escola com AppLocker:** peça ao administrador para executar o instalador uma vez e escolher "Instalar para todos os usuários".
- **macOS:** tente abrir uma vez e depois vá em Ajustes do Sistema → Privacidade e Segurança → "Abrir Mesmo Assim". Até o macOS 14, basta clicar com o botão direito e escolher "Abrir".

### Instalar no Android

O RustSimu não está na Play Store. A instalação é feita com o arquivo APK:

1. No celular ou tablet, abra a [página de versões](https://github.com/caiojordao84/RustSimu/releases) e baixe `RustSimu-android-arm64.apk`.
2. Abra o arquivo pela notificação ou pelo aplicativo Arquivos.
3. O Android pede autorização: toque em **Configurações**, ative **Permitir desta fonte** e volte.
4. Toque em **Instalar**. Se o Play Protect avisar que não conhece o aplicativo, escolha instalar mesmo assim.
5. Depois de instalar, você pode desligar a autorização em Configurações → Apps → Acesso especial → Instalar apps desconhecidos.

Os nomes dos menus mudam um pouco de marca para marca.

**Se o Android disser que o desenvolvedor não é verificado:** o Google está adotando [novas regras](https://developer.android.com/developer-verification), começando por Brasil, Indonésia, Singapura e Tailândia. Há duas formas de instalar:

- **No aparelho:** ative as Opções do desenvolvedor (toque sete vezes no número da versão, em Sobre o telefone), abra **Apps de desenvolvedores não verificados** e siga os passos. O Android pede para reiniciar e esperar um dia.
- **Com um computador, sem espera:** ative a depuração USB, conecte o aparelho e execute `adb install -r RustSimu-android-arm64.apk`.

**Atualizar:** instale o APK novo por cima; os projetos ficam. Se aparecer "App não instalado", a versão anterior tem outra assinatura e é preciso desinstalá-la. **Desinstalar apaga os projetos salvos no aplicativo:** use antes **Salvar no aparelho…** em cada um.

## O que faz

### Simulação

- **Comando e potência:** alimentação trifásica, monofásica e em corrente contínua; contatores, temporizadores, relés, sensores, inversores de frequência e soft starters.
- **Motores:** sentido de rotação, estrela-triângulo, Dahlander, rotor bobinado, corrente contínua e motor de passo.
- **Proteções:** disjuntores, fusíveis e o contator disjuntor atuam em curto-circuito, o DR atua em fuga à terra, e o relé térmico e o contator disjuntor podem ser disparados durante a simulação.
- **Pneumática e hidráulica:** ar e óleo em circuitos separados, com cilindros, bombas, válvulas e pressostatos. A cor do tubo mostra a pressão, e a leitura aparece ao passar o mouse.
- **Circuitos mistos:** a TAG liga solenoides, fins de curso e pressostatos ao comando elétrico, mesmo em folhas diferentes.
- **Painel da simulação:** os comandos e as proteções de todas as folhas ficam à mão, com o estado dos aparelhos da folha aberta sempre à vista. Dá para pausar e avançar passo a passo.

### Desenho

- **Biblioteca com busca:** peças elétricas, pneumáticas e hidráulicas próprias, e mais símbolos que aparecem na busca.
- **Válvula configurável:** vias, posições, centros e acionamentos escolhidos nas propriedades; o desenho e a simulação acompanham.
- **Fios e tubos a 90°,** presos aos bornes. Eles acompanham a peça quando ela é movida, girada ou espelhada.
- **Cores dos condutores** (L1, L2, L3, N, PE, CC+ e CC−) à sua escolha.
- **Várias folhas por projeto,** com referências cruzadas e numeração de bornes segundo a IEC 60947-1 e a IEC 81346.
- **Lista de peças automática,** com modelo, marca, preço, subtotais e total. Sai em CSV ou junto com o PDF.

### Computador, tablet e celular

<img src="Docs/imagens/app-telefone.png" alt="A simulação em um celular" width="220" align="right">

- **Um só aplicativo:** o layout muda com o tamanho da janela. No computador há a barra de menus, os atalhos e o mouse; nos aparelhos, os gestos e um menu lateral.
- **Quatro idiomas:** português do Brasil e de Portugal, espanhol latino-americano e inglês dos EUA, em **Configurações**. Veja o [guia de idiomas e o glossário técnico](Docs/Idiomas.md).
- **Tema claro, escuro ou do sistema.**
- **Recuperação:** se o programa fechar de repente, o trabalho não salvo é oferecido na abertura seguinte.

O editor de símbolos e as bibliotecas `.lib` só existem, por enquanto, na interface anterior. Os projetos de exemplo estão em **Arquivo > Exemplos** e abrem como cópia.

<br clear="right">

## Formatos de arquivo

| Formato | Abrir | Salvar ou exportar | Observações |
| --- | --- | --- | --- |
| `.toml` | Sim | Sim | Formato padrão, com várias folhas |
| `.json` | Sim | Sim | Com várias folhas |
| `.qet` (QElectroTech) | Sim | Sim | Com várias folhas |
| `.cad` (CADe_SIMU) | Sim | Só exportação | Leva uma folha, sem pneumática nem hidráulica |
| `.ct` (FluidSIM) | Sim | Não | Só importação de circuitos pneumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | Não | Só exportação | O PDF pode levar o projeto inteiro |

Ao abrir um arquivo de outro programa, ou ao exportar para `.cad`, um relatório mostra o que foi convertido, o que ficou só como desenho e o que ficou de fora.

A pasta [Projetos](Projetos) traz exemplos prontos: partida direta, inversão de rotação, estrela-triângulo, um ciclo eletropneumático e uma prensa eletro-hidráulica.

## Atalhos

No programa, `F1` mostra esta lista. No Mac, use `Cmd` no lugar de `Ctrl`.

| Ação | Atalho |
| --- | --- |
| Iniciar ou parar a simulação | `F5` |
| Pausar ou continuar | `F6` |
| Avançar um passo | `F7` |
| Selecionar ou cancelar a ação | `Esc` |
| Fio / tubo / texto | `W` / `P` / `T` |
| Buscar uma peça | `/` |
| Repetir a última peça | `Enter` |
| Girar / girar ao contrário | `R` / `Shift + R` |
| Espelhar na horizontal / na vertical | `H` / `V` |
| Mover a seleção 1 / 5 passos | Setas / `Shift` + setas |
| Excluir | `Delete` ou `Backspace` |
| Desfazer / refazer | `Ctrl + Z` / `Ctrl + Y` ou `Ctrl + Shift + Z` |
| Recortar / copiar / colar | `Ctrl + X` / `Ctrl + C` / `Ctrl + V` |
| Colar na mesma posição | `Ctrl + Shift + V` |
| Duplicar | `Ctrl + D` |
| Agrupar / desagrupar | `Ctrl + G` / `Ctrl + Shift + G` |
| Selecionar tudo / nada | `Ctrl + A` / `Ctrl + Shift + A` |
| Copiar / colar a TAG e os bornes | `Ctrl + Alt + C` / `Ctrl + Alt + V` |
| Buscar referências cruzadas | `Ctrl + F` |
| Novo / abrir | `Ctrl + N` / `Ctrl + O` |
| Salvar / salvar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Salvar uma cópia | `Ctrl + Alt + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Fechar o projeto | `Ctrl + W` |
| Nova folha | `Ctrl + T` |
| Folha anterior / seguinte | `Ctrl + PgUp` / `Ctrl + PgDn` |
| Ajustar à folha | `F` ou `Ctrl + 9` |
| Ajustar ao desenho | `Ctrl + 8` |
| Zoom a 100 % | `Ctrl + 0` |
| Ampliar / reduzir | `Ctrl + +` / `Ctrl + -` |
| Lista de atalhos | `F1` |

Com o mouse:

| Ação | Atalho |
| --- | --- |
| Menu de contexto, ou cancelar a ação em curso | Botão direito |
| Editar a TAG e o valor | Clique duplo em uma peça |
| Deslocar a folha | Botão do meio, ou `Espaço` + arrastar |
| Zoom no cursor / deslocar na horizontal | Roda / `Shift` + roda |
| Seleção por caixa | Arrastar no vazio |
| Juntar ou tirar da seleção | `Ctrl` + clique |
| Arrastar uma cópia | `Ctrl` + arrastar uma peça |
| Selecionar a peça de baixo | `Alt` + clique |
| Linha reta, quadrado ou círculo | `Shift` ao desenhar formas |

## Compilar a partir do código

1. Instale o [Rust](https://rustup.rs), versão 1.96 ou mais recente.
2. No Linux, instale as bibliotecas do sistema:

   ```bash
   # Debian, Ubuntu
   sudo apt install pkg-config libxkbcommon-dev libfontconfig1-dev
   # Fedora
   sudo dnf install pkgconf-pkg-config libxkbcommon-devel fontconfig-devel
   # Arch Linux
   sudo pacman -S pkgconf libxkbcommon fontconfig
   ```

3. Na pasta do projeto, compile e abra o aplicativo (`rustsimu-app`):

   ```bash
   cargo run --release
   ```

Para o Android, `packaging/android/build-apk.sh` gera um APK de testes (Android 8 ou mais recente, arm64). É preciso ter o JDK e o SDK e NDK do Android. A interface anterior abre com `cargo run --release -p cade-simu-rs --bin cade-simu-rs`.

Antes de enviar uma alteração:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

O CI repete os testes em Linux, Windows e macOS. As regras de desenvolvimento estão em [AGENTS.md](AGENTS.md), e o histórico e os limites conhecidos, em [Docs/Plano-Reconstrucao.md](Docs/Plano-Reconstrucao.md).

## Estrutura do repositório

O **núcleo** não depende de nenhuma interface: tem as peças, a simulação, os arquivos e as regras de edição. O **aplicativo** em Slint o mostra no computador e nos aparelhos. A interface anterior, em Iced, fica até a nova ter tudo.

```text
├── crates/rustsimu-app/        # O aplicativo, em Slint
├── crates/rustsimu-core/       # Núcleo: modelo, símbolos, simulação, i18n, exportação
├── crates/ct-parser/           # Leitor do FluidSIM e cálculo de ar e óleo
├── src/                        # Interface anterior para computador, em Iced
├── vendor/iced_tiny_skia/      # Renderizador por software do Iced, com correções
├── symbols_qet/                # Símbolos SVG e catálogo
├── Projetos/                   # Exemplos
├── packaging/                  # Pacotes para Windows, Linux, macOS e Android
├── tests/                      # Testes de integração
└── Docs/                       # Documentação
```

## Licença

O RustSimu é software livre, distribuído sob a **GNU General Public License, versão 3 ou posterior** (GPL-3.0-or-later). O texto completo está em [LICENSE](LICENSE).

Qualquer pessoa pode usar, estudar, copiar, modificar e redistribuir o programa, inclusive para fins comerciais. Quem o distribuir, modificado ou não, tem de manter a mesma licença e disponibilizar o código-fonte. O programa vem sem garantia de qualquer tipo.

Partes de terceiros, com licenças próprias compatíveis:

- [Slint](https://slint.dev), usado sob a GPLv3;
- símbolos da coleção do [QElectroTech](https://qelectrotech.org), que mantêm a licença da coleção original;
- `vendor/iced_tiny_skia`: cópia corrigida do renderizador do [Iced](https://github.com/iced-rs/iced), licença MIT;
- fonte Inter (`assets/fonts`), licença SIL Open Font License 1.1.
