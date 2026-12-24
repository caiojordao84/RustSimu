<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><strong>Português (Portugal)</strong> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.en.md">English</a></p>

# RustSimu

Editor e simulador de circuitos de **comando e potência**, **pneumática** e **hidráulica**, escrito em Rust com interface em [Slint](https://slint.dev) e inspirado no CADe_SIMU. A mesma aplicação serve o computador (Windows, Linux e macOS), o tablet e o telemóvel (Android).

Desenhe o esquema, prima `F5` e veja o circuito a funcionar: os contactores atracam, os motores rodam, os cilindros avançam e as proteções disparam.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/app-escuro.png">
    <img src="Docs/imagens/app-claro.png" alt="Um arranque estrela-triângulo a ser simulado no RustSimu" width="760">
  </picture>
</p>

## Descarregar

Os pacotes estão na [página de versões](https://github.com/caiojordao84/RustSimu/releases). Não é preciso ter o Rust instalado.

> [!NOTE]
> A partir da versão 0.0.2, os pacotes trazem esta aplicação. Os anteriores, até à v0.4.0-demo, trazem a interface antiga, feita em Iced.

| Sistema | Ficheiro | Como usar |
| --- | --- | --- |
| Windows | `RustSimu-windows-x86_64-setup.exe` | Instalador por utilizador, sem palavra-passe de administrador |
| Windows | `RustSimu-windows-x86_64-portable.zip` | Extraia tudo, até numa pen USB, e abra `RustSimu.exe` |
| Linux | `RustSimu-linux-x86_64.AppImage` | `chmod +x` e execute |
| Linux | `.deb`, `.rpm`, `.tar.gz` | Debian 12 e Ubuntu 22.04 ou mais recentes, Fedora e openSUSE, ou versão portátil |
| macOS 11 ou mais recente | `RustSimu-macos-universal.dmg` | Arraste para Aplicações (Apple Silicon e Intel) |
| Android 8 ou mais recente | `RustSimu-android-arm64.apk` | Veja [Instalar no Android](#instalar-no-android) (aparelhos de 64 bits) |

**Se o sistema avisar na primeira vez que abrir:**

- **Windows (SmartScreen):** clique em «Mais informações» e em «Executar mesmo assim». O Controlo Inteligente de Aplicações do Windows 11 não dá essa opção e bloqueia programas sem assinatura digital.
- **Computadores de escola com AppLocker:** peça ao administrador que execute o instalador uma vez e escolha a instalação para todos os utilizadores.
- **macOS:** tente abrir uma vez e vá depois a Definições do Sistema → Privacidade e Segurança → «Abrir na mesma». Até ao macOS 14, basta clicar com o botão direito e escolher «Abrir».

### Instalar no Android

O RustSimu não está na Play Store. Instala-se com o ficheiro APK:

1. No telemóvel ou tablet, abra a [página de versões](https://github.com/caiojordao84/RustSimu/releases) e descarregue `RustSimu-android-arm64.apk`.
2. Abra o ficheiro na notificação ou na aplicação Ficheiros.
3. O Android pede autorização: toque em **Definições**, ative **Permitir desta origem** e volte atrás.
4. Toque em **Instalar**. Se o Play Protect avisar que não conhece a aplicação, escolha instalar mesmo assim.
5. Depois de instalar, pode desligar a autorização em Definições → Aplicações → Acesso especial → Instalar apps desconhecidas.

Os nomes dos menus mudam um pouco de marca para marca.

**Se o Android disser que o programador não está verificado:** a Google está a introduzir [novas regras](https://developer.android.com/developer-verification), a começar pelo Brasil, Indonésia, Singapura e Tailândia. Há duas formas de instalar:

- **No aparelho:** ative as Opções de programador (toque sete vezes no número da compilação, em Acerca do telefone), abra **Apps de programadores não verificados** e siga os passos. O Android pede para reiniciar e esperar um dia.
- **Com um computador, sem espera:** ative a depuração USB, ligue o aparelho e execute `adb install -r RustSimu-android-arm64.apk`.

**Atualizar:** instale o APK novo por cima; os projetos ficam. Se aparecer «App não instalada», a versão anterior tem outra assinatura e é preciso desinstalá-la. **Desinstalar apaga os projetos guardados na aplicação:** use antes **Guardar no aparelho…** em cada um.

## O que faz

### Simulação

- **Comando e potência:** alimentação trifásica, monofásica e em corrente contínua; contactores, temporizadores, relés, sensores, variadores de frequência e arrancadores suaves.
- **Motores:** sentido de rotação, estrela-triângulo, Dahlander, rotor bobinado, corrente contínua e motor passo a passo.
- **Proteções:** os disjuntores, os fusíveis e o contactor disjuntor atuam em curto-circuito, o diferencial atua em fuga à terra, e o relé térmico e o contactor disjuntor podem ser disparados durante a simulação.
- **Pneumática e hidráulica:** ar e óleo em circuitos separados, com cilindros, bombas, válvulas e pressostatos. A cor do tubo mostra a pressão, e a leitura aparece ao passar o rato.
- **Circuitos mistos:** a TAG liga solenoides, fins de curso e pressostatos ao comando elétrico, mesmo em folhas diferentes.
- **Painel da simulação:** os comandos e as proteções de todas as folhas ficam à mão, com o estado dos aparelhos da folha aberta sempre à vista. Pode pausar e avançar passo a passo.

### Desenho

- **Biblioteca com procura:** peças elétricas, pneumáticas e hidráulicas próprias, e mais símbolos que aparecem na procura.
- **Válvula configurável:** vias, posições, centros e acionamentos escolhidos nas propriedades; o desenho e a simulação acompanham.
- **Fios e tubos a 90°,** presos aos bornes. Acompanham a peça quando é movida, rodada ou espelhada.
- **Cores dos condutores** (L1, L2, L3, N, PE, CC+ e CC−) à sua escolha.
- **Várias folhas por projeto,** com referências cruzadas e numeração de bornes segundo a IEC 60947-1 e a IEC 81346.
- **Lista de peças automática,** com modelo, marca, preço, subtotais e total. Sai em CSV ou junto com o PDF.

### Computador, tablet e telemóvel

<img src="Docs/imagens/app-telefone.png" alt="A simulação num telemóvel" width="220" align="right">

- **Uma só aplicação:** a disposição muda com o tamanho da janela. No computador tem a barra de menus, os atalhos e o rato; nos aparelhos, os gestos e um menu lateral.
- **Quatro línguas:** português de Portugal e do Brasil, espanhol latino-americano e inglês dos EUA, em **Definições**. Veja o [guia de idiomas e o glossário técnico](Docs/Idiomas.md).
- **Tema claro, escuro ou do sistema.**
- **Recuperação:** se o programa fechar de repente, o trabalho por guardar é oferecido na abertura seguinte.

O editor de símbolos e as bibliotecas `.lib` só existem, por agora, na interface anterior. Os projetos de exemplo estão em **Ficheiro > Exemplos** e abrem como cópia.

<br clear="right">

## Formatos de ficheiro

| Formato | Abrir | Guardar ou exportar | Observações |
| --- | --- | --- | --- |
| `.toml` | Sim | Sim | Formato padrão, com várias folhas |
| `.json` | Sim | Sim | Com várias folhas |
| `.qet` (QElectroTech) | Sim | Sim | Com várias folhas |
| `.cad` (CADe_SIMU) | Sim | Só exportação | Leva uma folha, sem pneumática nem hidráulica |
| `.ct` (FluidSIM) | Sim | Não | Só importação de circuitos pneumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | Não | Só exportação | O PDF pode levar o projeto inteiro |

Ao abrir um ficheiro de outro programa, ou ao exportar para `.cad`, um relatório mostra o que foi convertido, o que ficou só como desenho e o que ficou de fora.

A pasta [Projetos](Projetos) traz exemplos prontos: arranque direto, inversão de rotação, estrela-triângulo, um ciclo eletropneumático e uma prensa eletro-hidráulica.

## Atalhos

No programa, `F1` mostra esta lista. No Mac, use `Cmd` em vez de `Ctrl`.

| Ação | Atalho |
| --- | --- |
| Iniciar ou parar a simulação | `F5` |
| Pausar ou continuar | `F6` |
| Avançar um passo | `F7` |
| Selecionar ou cancelar a ação | `Esc` |
| Fio / tubo / texto | `W` / `P` / `T` |
| Procurar uma peça | `/` |
| Repetir a última peça | `Enter` |
| Rodar / rodar ao contrário | `R` / `Shift + R` |
| Espelhar na horizontal / na vertical | `H` / `V` |
| Mover a seleção 1 / 5 passos | Setas / `Shift` + setas |
| Eliminar | `Delete` ou `Backspace` |
| Anular / refazer | `Ctrl + Z` / `Ctrl + Y` ou `Ctrl + Shift + Z` |
| Cortar / copiar / colar | `Ctrl + X` / `Ctrl + C` / `Ctrl + V` |
| Colar na mesma posição | `Ctrl + Shift + V` |
| Duplicar | `Ctrl + D` |
| Agrupar / desagrupar | `Ctrl + G` / `Ctrl + Shift + G` |
| Selecionar tudo / nada | `Ctrl + A` / `Ctrl + Shift + A` |
| Copiar / colar a TAG e os bornes | `Ctrl + Alt + C` / `Ctrl + Alt + V` |
| Procurar referências cruzadas | `Ctrl + F` |
| Novo / abrir | `Ctrl + N` / `Ctrl + O` |
| Guardar / guardar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Guardar uma cópia | `Ctrl + Alt + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Fechar o projeto | `Ctrl + W` |
| Nova folha | `Ctrl + T` |
| Folha anterior / seguinte | `Ctrl + PgUp` / `Ctrl + PgDn` |
| Ajustar à folha | `F` ou `Ctrl + 9` |
| Ajustar ao desenho | `Ctrl + 8` |
| Zoom a 100 % | `Ctrl + 0` |
| Ampliar / reduzir | `Ctrl + +` / `Ctrl + -` |
| Lista de atalhos | `F1` |

Com o rato:

| Ação | Atalho |
| --- | --- |
| Menu de contexto, ou cancelar a ação em curso | Botão direito |
| Editar a TAG e o valor | Duplo clique numa peça |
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

3. Na pasta do projeto, compile e abra a aplicação (`rustsimu-app`):

   ```bash
   cargo run --release
   ```

Para o Android, `packaging/android/build-apk.sh` faz um APK de testes (Android 8 ou mais recente, arm64). Precisa do JDK e do SDK e NDK do Android. A interface anterior abre com `cargo run --release -p cade-simu-rs --bin cade-simu-rs`.

Antes de enviar uma alteração:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

O CI repete os testes em Linux, Windows e macOS. As regras de desenvolvimento estão em [AGENTS.md](AGENTS.md), e o histórico e os limites conhecidos, em [Docs/Plano-Reconstrucao.md](Docs/Plano-Reconstrucao.md).

## Estrutura do repositório

O **núcleo** não depende de nenhuma interface: tem as peças, a simulação, os ficheiros e as regras de edição. A **aplicação** em Slint mostra-o no computador e nos aparelhos. A interface anterior, em Iced, fica até a nova ter tudo.

```text
├── crates/rustsimu-app/        # A aplicação, em Slint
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

Qualquer pessoa pode usar, estudar, copiar, modificar e redistribuir o programa, mesmo para fins comerciais. Quem o distribuir, modificado ou não, tem de manter a mesma licença e disponibilizar o código-fonte. O programa vem sem garantia de qualquer tipo.

Partes de terceiros, com licenças próprias compatíveis:

- [Slint](https://slint.dev), usado sob a GPLv3;
- símbolos da coleção do [QElectroTech](https://qelectrotech.org), que mantêm a licença da coleção original;
- `vendor/iced_tiny_skia`: cópia corrigida do renderizador do [Iced](https://github.com/iced-rs/iced), licença MIT;
- tipo de letra Inter (`assets/fonts`), licença SIL Open Font License 1.1.
