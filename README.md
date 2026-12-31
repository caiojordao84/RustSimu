<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

<p align="center"><strong>Português (Portugal)</strong> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.en.md">English</a></p>

# RustSimu

Desenhe o esquema, prima `F5` e veja o circuito a funcionar: os contactores atracam, os motores rodam, os cilindros avançam e as proteções disparam.

O RustSimu é um editor e simulador livre de circuitos de **comando e potência**, **pneumática** e **hidráulica**. A mesma aplicação serve o computador (Windows, Linux e macOS), o tablet e o telemóvel (Android), e abre-se também no navegador, sem instalar nada. É escrito em Rust, com a interface em [Slint](https://slint.dev), e inspirado no CADe_SIMU.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="Docs/imagens/pt-PT/app-escuro.webp">
    <img src="Docs/imagens/pt-PT/app-claro.webp" alt="Um arranque estrela-triângulo a ser simulado no RustSimu" width="820">
  </picture>
</p>

<p align="center"><a href="https://caiojordao84.github.io/RustSimu/">Abrir no navegador</a> · <a href="#descarregar">Descarregar</a> · <a href="#o-que-faz">O que faz</a> · <a href="#formatos-de-ficheiro">Formatos</a> · <a href="#atalhos">Atalhos</a> · <a href="#compilar-a-partir-do-código">Compilar</a> · <a href="Docs/README.md">Documentação</a></p>

**Novo na 0.0.4A:** o RustSimu no navegador, tensões e correntes calculadas, ar e óleo com pressão e caudal, aparelhos de medida, eletrónica, máquinas de corrente contínua, sensores analógicos com malhas de controlo, régua de sensores no cilindro e imagens na folha. Veja [tudo o que mudou](CHANGELOG.md).

## Experimentar no navegador

Abra **[caiojordao84.github.io/RustSimu](https://caiojordao84.github.io/RustSimu/)** num navegador recente. É a mesma aplicação, com as mesmas peças e a mesma simulação.

- **Os projetos ficam no navegador, nesse aparelho.** Não são enviados para lado nenhum. Se limpar os dados do site, perdem-se: use **Ficheiro > Guardar uma cópia** (ou, no telemóvel, **Guardar no aparelho…**) para ter um ficheiro seu.
- Alguns atalhos do navegador não se podem usar, como `Ctrl + N` e `Ctrl + W`. Os que mudam estão na lista do `F1`.
- Um projeto pesado simula-se mais depressa no programa instalado.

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

### Simular

<p align="center"><img src="Docs/imagens/pt-PT/ar.webp" alt="Um cilindro de ar a recuar durante a simulação, com o comando elétrico ao lado" width="760"></p>

- **Comando e potência:** alimentação trifásica, monofásica e em corrente contínua; contactores, temporizadores, relés, sensores, variadores de frequência e arrancadores suaves.
- **Valores calculados:** a tensão, a corrente e a potência de cada peça, em contínua, alternada e trifásico, com condensadores, semicondutores e fusíveis que fundem pela curva deles.
- **Aparelhos de medida:** voltímetro, amperímetro, multímetro, wattímetro e osciloscópio, com o ecrã a trabalhar durante a simulação.
- **Motores:** sentido de rotação, estrela-triângulo, Dahlander, rotor bobinado, corrente contínua e motor passo a passo.
- **Proteções:** os disjuntores, os fusíveis e o contactor disjuntor atuam em curto-circuito, e o diferencial em fuga à terra. O relé térmico dispara-se à mão, para experimentar.
- **Pneumática e hidráulica:** ar e óleo em circuitos separados, com cilindros, bombas, válvulas e pressostatos. A cor do tubo mostra a pressão, e a leitura aparece ao passar o rato.
- **Sinais analógicos:** sensores de pressão, caudal e posição, válvulas proporcionais e controladores PID, para fechar a malha de um cilindro.
- **Régua de distâncias:** ponha os sensores onde quiser ao longo do curso do cilindro.
- **Tudo ligado:** a TAG junta solenoides, fins de curso e pressostatos ao comando elétrico, mesmo em folhas diferentes.
- **Painel da simulação:** os comandos e as proteções de todas as folhas ficam à mão, com o estado dos aparelhos à vista. Pode pausar e avançar passo a passo.

<p align="center"><img src="Docs/imagens/pt-PT/malha.webp" alt="Um cilindro de ar em malha fechada, com o controlador, a válvula proporcional e os valores à vista" width="760"></p>

### Desenhar depressa

<p align="center"><img src="Docs/imagens/pt-PT/blocos.webp" alt="A janela dos blocos prontos, com um arranque estrela-triângulo escolhido" width="760"></p>

- **Blocos prontos:** ponha na folha um circuito inteiro, já ligado e com TAGs que o projeto ainda não tem: arranque direto, inversão de marcha, estrela-triângulo, autorretenção e cilindros de ar e de óleo. Guarde também os seus. Estão em **Inserir > Blocos prontos**.
- **Ligações que se fazem sozinhas:** uma peça largada sobre os fios corta-os e fica em série, com um ou vários polos. Os bornes alinhados ligam-se, e ao apagar um contacto ou uma proteção o fio volta a fechar.
- **Fios e tubos a 90°,** presos aos bornes: acompanham a peça quando é movida, rodada ou espelhada. As três fases traçam-se de uma vez, com ou sem neutro.
- **Fios numerados por potencial,** com secção e comprimento, e as **cores dos condutores** (L1, L2, L3, N, PE, CC+ e CC−) à sua escolha.
- **Cabos:** um traço sobre os fios faz de cada um deles um condutor, com número ou cor.
- **Válvula configurável:** escolha as vias, as posições, o centro e os acionamentos; o desenho e a simulação acompanham.

### Usar os seus símbolos

<p align="center"><img src="Docs/imagens/pt-PT/editor.webp" alt="O editor de símbolos com um botão de pressão aberto, em repouso e acionado" width="760"></p>

- **Editor de símbolos:** desenhe um símbolo novo, ou corrija o de uma peça, com linhas, figuras, arcos, texto e bornes, e um segundo desenho para quando está acionado. O [guia ilustrado (PDF)](Docs/utilizador/Guia-Editor-de-Simbolos.pdf) explica tudo passo a passo e também se abre em **Ajuda**.
- **Bibliotecas suas:** junte os símbolos de outra norma, como a NEMA ou a ABNT, a partir de ficheiros `.svg`. Diga de que peça é cada desenho e ele simula como ela. A biblioteca vai dentro do projeto e passa a outro computador num `.zip`.

### Organizar o projeto

- **Vários projetos abertos** ao mesmo tempo, cada um no seu separador. Copie de um e cole noutro.
- **Várias folhas por projeto,** numa árvore por local e por função, como Quadro › Comando, com referências cruzadas e numeração de bornes segundo a IEC 60947-1 e a IEC 81346.
- **Legenda da folha à sua medida:** escolha um modelo ou faça o seu numa tabela, com campos que se preenchem sozinhos e logótipos. Também importa e exporta `.titleblock` do QElectroTech.
- **Verificação do projeto** (`F8`): curto-circuitos, circuitos sem alimentação, fios soltos, contactos sem bobina e bornes repetidos; no ar e no óleo, ramais sem pressão e solenoides sem comando. Um toque leva à peça.

### Tirar listas e relatórios

<p align="center"><img src="Docs/imagens/pt-PT/relatorios.webp" alt="A janela dos relatórios, com a lista do que entra e a prévia de uma página" width="760"></p>

- **Relatórios do projeto:** capa, índice das folhas, listas de peças, réguas de bornes, ligações e cabos. Veem-se antes de sair, em PDF ou na impressora junto com as folhas, ou em Excel e CSV.
- **Tabela de peças na folha,** do projeto inteiro ou só dessa folha, que se atualiza sozinha.
- **Catálogo de artigos:** a referência, a marca, o preço, a ficha técnica e a fotografia do que costuma comprar, para usar em todos os projetos. Os preços atualizam-se com a tabela do fornecedor, em Excel ou CSV, e a lista de peças impressa leva a fotografia e um QR code para a ficha técnica.

### No computador, no tablet e no telemóvel

<p align="center">
  <img src="Docs/imagens/pt-PT/tablet.webp" alt="Uma prensa hidráulica a ser simulada num tablet" width="590">
  <img src="Docs/imagens/pt-PT/telefone.webp" alt="A simulação num telemóvel, com os comandos por baixo da folha" width="190">
</p>

- **Uma só aplicação:** a disposição muda com o tamanho da janela. No computador tem a barra de menus, os atalhos e o rato; nos aparelhos, os gestos e um menu lateral.
- **Quatro línguas:** português de Portugal e do Brasil, espanhol latino-americano e inglês dos EUA, em **Definições**. Veja o [guia de idiomas e o glossário técnico](Docs/utilizador/Idiomas.md).
- **Tema claro, escuro ou do sistema.**
- **Recuperação:** se o programa fechar de repente, o trabalho por guardar é oferecido na abertura seguinte.

No computador, os projetos de exemplo estão em **Ficheiro > Exemplos** e abrem como cópia.

## Formatos de ficheiro

| Formato | Abrir | Guardar ou exportar | Observações |
| --- | --- | --- | --- |
| `.toml` | Sim | Sim | Formato padrão, com várias folhas |
| `.json` | Sim | Sim | Com várias folhas |
| `.qet` (QElectroTech) | Sim | Sim | Com várias folhas |
| `.cad` (CADe_SIMU) | Sim | Só exportação | Leva uma folha, sem pneumática nem hidráulica |
| `.ct` (FluidSIM) | Sim | Não | Só importação, de circuitos pneumáticos e eletropneumáticos |
| PDF, SVG, DXF, PNG, JPEG, BMP | Não | Só exportação | O PDF pode levar o projeto inteiro |

Ao abrir um ficheiro de outro programa, ou ao exportar para `.cad`, um relatório mostra o que foi convertido, o que ficou só como desenho e o que ficou de fora.

A pasta [Projetos](Projetos) traz exemplos prontos: arranque direto, inversão de rotação, estrela-triângulo, um ciclo eletropneumático e uma prensa eletro-hidráulica, centrais de ar e de óleo, e cilindros com posição controlada.

## Atalhos

No programa, `F1` mostra esta lista ou, no editor de símbolos, a dele. No Mac, use `Cmd` em vez de `Ctrl`.

<details>
<summary>Ver todos os atalhos</summary>

| Ação | Atalho |
| --- | --- |
| Iniciar ou parar a simulação | `F5` |
| Pausar ou continuar | `F6` |
| Avançar um passo | `F7` |
| Selecionar ou cancelar a ação | `Esc` |
| Fio / tubo / texto | `W` / `P` / `T` |
| Procurar uma peça | `/` |
| Repetir a última peça ou o último bloco | `Enter` |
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
| Verificar o projeto | `F8` |
| Árvore de folhas | `F9` |
| Novo / abrir | `Ctrl + N` / `Ctrl + O` |
| Guardar / guardar como | `Ctrl + S` / `Ctrl + Shift + S` |
| Guardar uma cópia | `Ctrl + Alt + S` |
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

Com o rato:

| Ação | Atalho |
| --- | --- |
| Menu de contexto, ou cancelar a ação em curso | Botão direito |
| Editar a TAG e o valor | Duplo clique numa peça |
| Propriedades da folha | Duplo clique na legenda |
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

3. Na pasta do projeto, compile e abra a aplicação (`rustsimu-app`):

   ```bash
   cargo run --release
   ```

Para o Android, `packaging/android/build-apk.sh` faz um APK de testes (Android 8 ou mais recente, arm64). Precisa do JDK e do SDK e NDK do Android.

Para a página do navegador, `packaging/web/build-web.sh` faz a pasta `dist/web`. Precisa do alvo `wasm32-unknown-unknown` do Rust e do `wasm-bindgen` na versão do `Cargo.lock`. Para a ver:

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

O **núcleo** não depende de nenhuma interface: tem as peças, a simulação, os ficheiros e as regras de edição. A **aplicação** em Slint mostra-o no computador e nos aparelhos.

```text
├── crates/rustsimu-app/        # A aplicação, em Slint
├── crates/rustsimu-core/       # Núcleo: modelo, símbolos, simulação, i18n, exportação
├── crates/fluidos/             # Cálculo de ar e de óleo
├── crates/ct-parser/           # Leitor dos ficheiros do FluidSIM
├── simbolos/                   # Símbolos do programa: bibliotecas IEC e QET
├── Projetos/                   # Exemplos
├── packaging/                  # Pacotes para Windows, Linux, macOS, Android e navegador
└── Docs/                       # Documentação
```

## Licença

O RustSimu é software livre, distribuído sob a **GNU General Public License, versão 3 ou posterior** (GPL-3.0-or-later). O texto completo está em [LICENSE](LICENSE).

Qualquer pessoa pode usar, estudar, copiar, modificar e redistribuir o programa, mesmo para fins comerciais. Quem o distribuir, modificado ou não, tem de manter a mesma licença e disponibilizar o código-fonte. O programa vem sem garantia de qualquer tipo.

Partes de terceiros, com licenças próprias compatíveis:

- [Slint](https://slint.dev), usado sob a GPLv3;
- símbolos da coleção do [QElectroTech](https://qelectrotech.org) (`simbolos/QET`), convertidos para `.svg`, licença [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/);
- tipo de letra Inter (`assets/fonts`), licença SIL Open Font License 1.1.
