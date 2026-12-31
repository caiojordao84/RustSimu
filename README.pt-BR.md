<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><a href="README.md">Português (Portugal)</a> · <strong>Português (Brasil)</strong> · <a href="README.es.md">Español</a> · <a href="README.en.md">English</a></p>

# RustSimu

Desenhe o esquema, aperte `F5` e veja o circuito funcionar: os contatores atracam, os motores giram, os cilindros avançam e as proteções desarmam.

O RustSimu é um editor e simulador livre de circuitos de **comando e potência**, **pneumática** e **hidráulica**. O mesmo aplicativo serve o computador (Windows, Linux e macOS), o tablet e o celular (Android), e também abre no navegador, sem instalar nada. É escrito em Rust, com a interface em [Slint](https://slint.dev), e inspirado no CADe_SIMU.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/pt-BR/app-escuro.webp">
    <img src="Docs/imagens/pt-BR/app-claro.webp" alt="Uma partida estrela-triângulo sendo simulada no RustSimu" width="820">
  </picture>
</p>

<p align="center"><a href="https://caiojordao84.github.io/RustSimu/">Abrir no navegador</a> · <a href="#baixar">Baixar</a> · <a href="#o-que-faz">O que faz</a> · <a href="#formatos-de-arquivo">Formatos</a> · <a href="#atalhos">Atalhos</a> · <a href="#compilar-a-partir-do-código">Compilar</a> · <a href="Docs/README.md">Documentação</a></p>

**Novo na 0.0.4A:** o RustSimu no navegador, tensões e correntes calculadas, ar e óleo com pressão e vazão, instrumentos de medição, eletrônica, máquinas de corrente contínua, sensores analógicos com malhas de controle, régua de sensores no cilindro e imagens na folha. Veja [tudo o que mudou](CHANGELOG.md).

## Experimentar no navegador

Abra **[caiojordao84.github.io/RustSimu](https://caiojordao84.github.io/RustSimu/)** em um navegador recente. É o mesmo aplicativo, com as mesmas peças e a mesma simulação.

- **Os projetos ficam no navegador, nesse aparelho.** Não são enviados para lugar nenhum. Se você limpar os dados do site, eles se perdem: use **Arquivo > Salvar uma cópia** (ou, no celular, **Salvar no aparelho…**) para ter um arquivo seu.
- Alguns atalhos do navegador não podem ser usados, como `Ctrl + N` e `Ctrl + W`. Os que mudam estão na lista do `F1`.
- Um projeto pesado simula mais rápido no programa instalado.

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

### Simular

<p align="center"><img src="Docs/imagens/pt-BR/ar.webp" alt="Um cilindro de ar recuando durante a simulação, com o comando elétrico ao lado" width="760"></p>

- **Comando e potência:** alimentação trifásica, monofásica e em corrente contínua; contatores, temporizadores, relés, sensores, inversores de frequência e soft starters.
- **Valores calculados:** a tensão, a corrente e a potência de cada peça, em contínua, alternada e trifásico, com capacitores, semicondutores e fusíveis que queimam pela própria curva.
- **Instrumentos de medição:** voltímetro, amperímetro, multímetro, wattímetro e osciloscópio, com a tela funcionando durante a simulação.
- **Motores:** sentido de rotação, estrela-triângulo, Dahlander, rotor bobinado, corrente contínua e motor de passo.
- **Proteções:** os disjuntores, os fusíveis e o contator disjuntor atuam em curto-circuito, e o DR em fuga à terra. O relé térmico pode ser disparado à mão, para experimentar.
- **Pneumática e hidráulica:** ar e óleo em circuitos separados, com cilindros, bombas, válvulas e pressostatos. A cor do tubo mostra a pressão, e a leitura aparece ao passar o mouse.
- **Sinais analógicos:** sensores de pressão, vazão e posição, válvulas proporcionais e controladores PID, para fechar a malha de um cilindro.
- **Régua de distâncias:** coloque os sensores onde quiser ao longo do curso do cilindro.
- **Tudo ligado:** a TAG une solenoides, fins de curso e pressostatos ao comando elétrico, mesmo em folhas diferentes.
- **Painel da simulação:** os comandos e as proteções de todas as folhas ficam à mão, com o estado dos aparelhos à vista. Dá para pausar e avançar passo a passo.

<p align="center"><img src="Docs/imagens/pt-BR/malha.webp" alt="Um cilindro de ar em malha fechada, com o controlador, a válvula proporcional e os valores à vista" width="760"></p>

### Desenhar rápido

<p align="center"><img src="Docs/imagens/pt-BR/blocos.webp" alt="A janela dos blocos prontos, com uma partida estrela-triângulo escolhida" width="760"></p>

- **Blocos prontos:** coloque na folha um circuito inteiro, já ligado e com TAGs que o projeto ainda não tem: partida direta, inversão de marcha, estrela-triângulo, comando com selo e cilindros de ar e de óleo. Salve também os seus. Ficam em **Inserir > Blocos prontos**.
- **Ligações que se fazem sozinhas:** uma peça solta sobre os fios corta-os e fica em série, com um ou vários polos. Os bornes alinhados se ligam, e ao excluir um contato ou uma proteção o fio volta a fechar.
- **Fios e tubos a 90°,** presos aos bornes: acompanham a peça quando ela é movida, girada ou espelhada. As três fases são traçadas de uma vez, com ou sem neutro.
- **Fios numerados por potencial,** com seção e comprimento, e as **cores dos condutores** (L1, L2, L3, N, PE, CC+ e CC−) à sua escolha.
- **Cabos:** um traço sobre os fios faz de cada um deles um condutor, com número ou cor.
- **Válvula configurável:** escolha as vias, as posições, o centro e os acionamentos; o desenho e a simulação acompanham.

### Usar os seus símbolos

<p align="center"><img src="Docs/imagens/pt-BR/editor.webp" alt="O editor de símbolos com um botão de pressão aberto, em repouso e acionado" width="760"></p>

- **Editor de símbolos:** desenhe um símbolo novo, ou corrija o de uma peça, com linhas, figuras, arcos, texto e bornes, e um segundo desenho para quando ele está acionado. O [guia ilustrado (PDF)](Docs/utilizador/Guia-Editor-de-Simbolos.pt-BR.pdf) explica tudo passo a passo e também abre em **Ajuda**.
- **Suas bibliotecas:** adicione os símbolos de outra norma, como a NEMA ou a ABNT, a partir de arquivos `.svg`. Diga de que peça é cada desenho e ele simula como ela. A biblioteca vai dentro do projeto e passa para outro computador em um `.zip`.

### Organizar o projeto

- **Vários projetos abertos** ao mesmo tempo, cada um na sua aba. Copie de um e cole em outro.
- **Várias folhas por projeto,** em uma árvore por local e por função, como Quadro › Comando, com referências cruzadas e numeração de bornes segundo a IEC 60947-1 e a IEC 81346.
- **Carimbo da folha do seu jeito:** escolha um modelo ou faça o seu em uma tabela, com campos que se preenchem sozinhos e logotipos. Também importa e exporta `.titleblock` do QElectroTech.
- **Verificação do projeto** (`F8`): curtos-circuitos, circuitos sem alimentação, fios soltos, contatos sem bobina e bornes repetidos; no ar e no óleo, ramais sem pressão e solenoides sem comando. Um toque leva à peça.

### Gerar listas e relatórios

<p align="center"><img src="Docs/imagens/pt-BR/relatorios.webp" alt="A janela dos relatórios, com a lista do que entra e a prévia de uma página" width="760"></p>

- **Relatórios do projeto:** capa, índice das folhas, listas de peças, réguas de bornes, ligações e cabos. Dá para vê-los antes de gerar o PDF ou imprimir junto com as folhas, ou levá-los para Excel e CSV.
- **Tabela de peças na folha,** do projeto inteiro ou só daquela folha, que se atualiza sozinha.
- **Catálogo de artigos:** a referência, a marca, o preço, a ficha técnica e a foto do que você costuma comprar, para usar em todos os projetos. Os preços são atualizados com a tabela do fornecedor, em Excel ou CSV, e a lista de peças impressa leva a foto e um QR code para a ficha técnica.

### No computador, no tablet e no celular

<p align="center">
  <img src="Docs/imagens/pt-BR/tablet.webp" alt="Uma prensa hidráulica sendo simulada em um tablet" width="590">
  <img src="Docs/imagens/pt-BR/telefone.webp" alt="A simulação em um celular, com os comandos embaixo da folha" width="190">
</p>

- **Um só aplicativo:** o layout muda com o tamanho da janela. No computador há a barra de menus, os atalhos e o mouse; nos aparelhos, os gestos e um menu lateral.
- **Quatro idiomas:** português do Brasil e de Portugal, espanhol latino-americano e inglês dos EUA, em **Configurações**. Veja o [guia de idiomas e o glossário técnico](Docs/utilizador/Idiomas.md).
- **Tema claro, escuro ou do sistema.**
- **Recuperação:** se o programa fechar de repente, o trabalho não salvo é oferecido na abertura seguinte.

No computador, os projetos de exemplo ficam em **Arquivo > Exemplos** e abrem como cópia.

## Formatos de arquivo

| Formato | Abrir | Salvar ou exportar | Observações |
| --- | --- | --- | --- |
| `.toml` | Sim | Sim | Formato padrão, com várias folhas |
| `.json` | Sim | Sim | Com várias folhas |
| `.qet` (QElectroTech) | Sim | Sim | Com várias folhas |
| `.cad` (CADe_SIMU) | Sim | Só exportação | Leva uma folha, sem pneumática nem hidráulica |
| `.ct` (FluidSIM) | Sim | Não | Só importação, de circuitos pneumáticos e eletropneumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | Não | Só exportação | O PDF pode levar o projeto inteiro |

Ao abrir um arquivo de outro programa, ou ao exportar para `.cad`, um relatório mostra o que foi convertido, o que ficou só como desenho e o que ficou de fora.

A pasta [Projetos](Projetos) traz exemplos prontos: partida direta, inversão de rotação, estrela-triângulo, um ciclo eletropneumático e uma prensa eletro-hidráulica, centrais de ar e de óleo, e cilindros com posição controlada.

## Atalhos

No programa, `F1` mostra esta lista ou, no editor de símbolos, a dele. No Mac, use `Cmd` no lugar de `Ctrl`.

<details>
<summary>Ver todos os atalhos</summary>

| Ação | Atalho |
| --- | --- |
| Iniciar ou parar a simulação | `F5` |
| Pausar ou continuar | `F6` |
| Avançar um passo | `F7` |
| Selecionar ou cancelar a ação | `Esc` |
| Fio / tubo / texto | `W` / `P` / `T` |
| Buscar uma peça | `/` |
| Repetir a última peça ou o último bloco | `Enter` |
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
| Verificar o projeto | `F8` |
| Árvore de folhas | `F9` |
| Novo / abrir | `Ctrl + N` / `Ctrl + O` |
| Salvar / salvar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Salvar uma cópia | `Ctrl + Alt + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Fechar o projeto | `Ctrl + W` |
| Projeto seguinte / anterior | `Ctrl + Tab` / `Ctrl + Shift + Tab` |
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
| Propriedades da folha | Clique duplo no carimbo |
| Deslocar a folha | Botão do meio, ou `Espaço` + arrastar |
| Zoom no cursor / deslocar na horizontal | Roda / `Shift` + roda |
| Seleção por caixa | Arrastar no vazio |
| Juntar ou tirar da seleção | `Ctrl` + clique |
| Arrastar uma cópia | `Ctrl` + arrastar uma peça |
| Selecionar a peça de baixo | `Alt` + clique |
| Mudar a largura de um painel | Arrastar a borda dele |
| Linha reta, quadrado ou círculo | `Shift` ao desenhar formas |

</details>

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

Para o Android, `packaging/android/build-apk.sh` gera um APK de testes (Android 8 ou mais recente, arm64). É preciso ter o JDK e o SDK e NDK do Android.

Para a página do navegador, `packaging/web/build-web.sh` gera a pasta `dist/web`. É preciso ter o alvo `wasm32-unknown-unknown` do Rust e o `wasm-bindgen` na versão do `Cargo.lock`. Para ver a página:

```bash
python3 -m http.server -d dist/web 8080
```

Antes de enviar uma alteração:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

O CI repete os testes em Linux, Windows e macOS. As regras de desenvolvimento estão em [AGENTS.md](AGENTS.md), e a documentação, com as decisões, as normas e o histórico, em [Docs](Docs/README.md). Cada pasta de código tem o seu README.

## Estrutura do repositório

O **núcleo** não depende de nenhuma interface: tem as peças, a simulação, os arquivos e as regras de edição. O **aplicativo** em Slint o mostra no computador e nos aparelhos.

```text
├── crates/rustsimu-app/        # O aplicativo, em Slint
├── crates/rustsimu-core/       # Núcleo: modelo, símbolos, simulação, i18n, exportação
├── crates/fluidos/             # Cálculo de ar e de óleo
├── crates/ct-parser/           # Leitor dos arquivos do FluidSIM
├── simbolos/                   # Símbolos do programa: bibliotecas IEC e QET
├── Projetos/                   # Exemplos
├── packaging/                  # Pacotes para Windows, Linux, macOS, Android e navegador
└── Docs/                       # Documentação
```

## Licença

O RustSimu é software livre, distribuído sob a **GNU General Public License, versão 3 ou posterior** (GPL-3.0-or-later). O texto completo está em [LICENSE](LICENSE).

Qualquer pessoa pode usar, estudar, copiar, modificar e redistribuir o programa, inclusive para fins comerciais. Quem o distribuir, modificado ou não, tem de manter a mesma licença e disponibilizar o código-fonte. O programa vem sem garantia de qualquer tipo.

Partes de terceiros, com licenças próprias compatíveis:

- [Slint](https://slint.dev), usado sob a GPLv3;
- símbolos da coleção do [QElectroTech](https://qelectrotech.org) (`simbolos/QET`), convertidos para `.svg`, licença [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/);
- fonte Inter (`assets/fonts`), licença SIL Open Font License 1.1.
