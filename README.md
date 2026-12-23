<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logos/LogoH-escuro.svg">
    <img src="logos/LogoH.svg" alt="RustSimu" width="480">
  </picture>
</p>

# RustSimu

Editor e simulador de circuitos de **comando e potência**, **pneumática** e **hidráulica**, escrito em Rust e inspirado no CADe_SIMU. Funciona em Windows, Linux e macOS.

Desenhe o esquema, aperte `F5` e veja o circuito funcionar: contatores atracam, motores giram, cilindros avançam e as proteções desarmam.

## Baixar

Os pacotes ficam na [página de versões](https://github.com/caiojordao84/RustSimu/releases). Não é preciso ter o Rust instalado.

| Sistema | Arquivo | Como usar |
| --- | --- | --- |
| Windows | `RustSimu-windows-x86_64-setup.exe` | Instalador por usuário, sem senha de administrador |
| Windows | `RustSimu-windows-x86_64-portable.zip` | Extraia tudo, até em um pendrive, e abra `RustSimu.exe` |
| Linux | `RustSimu-linux-x86_64.AppImage` | `chmod +x` e execute |
| Linux | `.deb`, `.rpm` ou `.tar.gz` | Debian 12 e Ubuntu 22.04 ou mais recentes, Fedora e openSUSE, ou arquivo portátil |
| macOS 11 ou mais recente | `RustSimu-macos-universal.dmg` | Arraste para Aplicativos (Apple Silicon e Intel) |

**Se o sistema avisar na primeira abertura:**

- **Windows (SmartScreen):** clique em "Mais informações" e em "Executar mesmo assim". O Controle Inteligente de Aplicativos do Windows 11 não oferece essa opção e bloqueia programas sem assinatura digital.
- **Computadores de escola com AppLocker:** peça ao administrador para executar o instalador uma vez e escolher "Instalar para todos os usuários".
- **macOS:** tente abrir uma vez e depois vá em Ajustes do Sistema → Privacidade e Segurança → "Abrir Mesmo Assim". Até o macOS 14, basta clicar com o botão direito e escolher "Abrir".

## O que o programa faz

### Simulação

- **Comando e potência:** alimentação trifásica, monofásica e em corrente contínua; contatores, temporizadores, relés, sensores, inversores de frequência e soft starters.
- **Motores:** sentido de rotação, estrela-triângulo, Dahlander, rotor bobinado, corrente contínua e motor de passo.
- **Proteções:** disjuntores e fusíveis atuam em curto-circuito, o DR atua em fuga à terra e o relé térmico pode ser disparado durante a simulação.
- **Pneumática e hidráulica:** ar e óleo em circuitos separados, com cilindros, bombas, válvulas e pressostatos. A cor do tubo mostra a pressão, e a leitura aparece ao passar o mouse.
- **Circuitos mistos:** a TAG liga solenoides, fins de curso e pressostatos ao comando elétrico, mesmo em folhas diferentes.
- **Controle:** iniciar, pausar e avançar um passo de cada vez.
- **Painel de comandos:** os botões, interruptores e proteções de todas as folhas ficam sempre à mão, qualquer que seja a folha aberta.

### Desenho

- **Biblioteca com busca:** peças elétricas, pneumáticas e hidráulicas próprias, mais os símbolos do QElectroTech, que aparecem na busca.
- **Válvula configurável:** vias, posições, centros e acionamentos escolhidos no painel de propriedades; o desenho e a simulação acompanham.
- **Fios e tubos a 90°,** presos aos bornes. Eles acompanham a peça quando ela é movida, girada ou espelhada.
- **Cores dos condutores** (L1, L2, L3, N, PE, CC+ e CC−) à sua escolha.
- **Várias folhas por projeto,** com referências cruzadas e numeração de bornes segundo a IEC 60947-1 e a IEC 81346.
- **Lista de peças automática,** com modelo, marca, preço, subtotais e total. Sai em CSV ou junto com o PDF.
- **Editor de símbolos** e bibliotecas `.lib`.

### Programa

- **Quatro idiomas:** português do Brasil e de Portugal, espanhol latino-americano e inglês dos EUA, em **Exibir → Idioma**. Veja o [guia de idiomas e o glossário técnico](Docs/Idiomas.md).
- **Tema claro, escuro ou do sistema.**
- **Recuperação:** uma cópia do trabalho não salvo é feita a cada 15 segundos e oferecida na abertura seguinte, se o programa fechar de repente.
- **Funciona sem placa de vídeo dedicada:** sem aceleração por GPU, o desenho é feito por software.

## Formatos de arquivo

| Formato | Abrir | Salvar ou exportar | Observações |
| --- | --- | --- | --- |
| `.toml` | Sim | Sim | Formato padrão, com várias folhas |
| `.json` | Sim | Sim | Com várias folhas |
| `.qet` (QElectroTech) | Sim | Sim | Com várias folhas |
| `.cad` (CADe_SIMU) | Sim | Só exportação | Leva uma folha, sem pneumática nem hidráulica |
| `.ct` (FluidSIM Pneumática) | Sim | Não | Só importação |
| PDF, SVG, DXF, PNG, JPEG, BMP | Não | Só exportação | O PDF pode levar o projeto inteiro |

Ao abrir um arquivo de outro programa, ou ao exportar para `.cad`, um relatório mostra o que foi convertido, o que ficou só como desenho e o que ficou de fora.

A pasta [Projetos](Projetos) traz exemplos prontos: partida direta, inversão de rotação, estrela-triângulo, um ciclo eletropneumático e uma prensa eletro-hidráulica.

## Atalhos principais

No programa, `F1` mostra a lista completa. No Mac, use `Cmd` no lugar de `Ctrl`.

| Ação | Atalho |
| --- | --- |
| Iniciar ou parar a simulação / pausar / um passo | `F5` / `F6` / `F7` |
| Buscar uma peça | `/` |
| Repetir a última peça | `Enter` |
| Fio / tubo / texto | `W` / `P` / `T` |
| Girar / girar ao contrário | `R` / `Shift + R` |
| Espelhar na horizontal / na vertical | `H` / `V` |
| Mover a seleção / em passos maiores | Setas / `Shift` + setas |
| Excluir | `Delete` ou `Backspace` |
| Cancelar a ação | `Esc` |
| Desfazer / refazer | `Ctrl + Z` / `Ctrl + Y` ou `Ctrl + Shift + Z` |
| Recortar / copiar / colar / duplicar | `Ctrl + X` / `C` / `V` / `D` |
| Agrupar / desagrupar | `Ctrl + G` / `Ctrl + Shift + G` |
| Novo / abrir / salvar / salvar como | `Ctrl + N` / `O` / `S` / `Ctrl + Shift + S` |
| Exportar / imprimir | `Ctrl + E` / `Ctrl + P` |
| Nova folha / folha anterior / próxima folha | `Ctrl + T` / `Ctrl + PgUp` / `Ctrl + PgDn` |
| Ajustar à folha | `F` |

O botão direito abre o menu de contexto ou cancela a ação em curso. Para deslocar a folha, arraste com o botão do meio ou com `Espaço` pressionado.

## Compilar a partir do código

1. Instale o [Rust](https://rustup.rs), versão 1.89 ou mais recente.
2. No Linux, instale as bibliotecas do sistema:

   ```bash
   # Debian e Ubuntu
   sudo apt install pkg-config libxkbcommon-dev libfontconfig1-dev
   # Fedora
   sudo dnf install pkgconf-pkg-config libxkbcommon-devel fontconfig-devel
   # Arch Linux
   sudo pacman -S pkgconf libxkbcommon fontconfig
   ```

3. Na pasta do projeto, compile e abra o programa:

   ```bash
   cargo run --release
   ```

### Verificações antes de enviar uma alteração

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

O CI repete os testes em Linux, Windows e macOS. As regras de desenvolvimento estão em [AGENTS.md](AGENTS.md), e o histórico e os limites conhecidos de cada fase, em [Docs/Plano-Reconstrucao.md](Docs/Plano-Reconstrucao.md).

## Estrutura do repositório

O código está dividido em duas partes: o **núcleo** (`crates/rustsimu-core`), que não depende de nenhuma interface gráfica, e o **programa de computador** (`src/`), feito com o Iced. A separação serve a aplicação Android em Slint (Fase 11 do plano), que vai substituir também a interface do computador (Fase 12).

```text
├── src/                        # Programa de computador (Iced)
│   ├── main.rs, app.rs         # Entrada do programa e estado da aplicação
│   ├── app/                    # Ações: arquivo, edição, folhas, fios, simulação, atalhos
│   ├── ui/                     # Menus, biblioteca, propriedades, janelas
│   ├── canvas_view.rs          # Desenho da folha
│   ├── theme.rs, icons.rs      # Cores, fontes e ícones da interface
│   └── wire_ink.rs             # Cores dos fios na tela
├── crates/rustsimu-core/src/   # Núcleo, sem interface
│   ├── model.rs                # Dados dos esquemas e dos projetos
│   ├── sim/                    # Simulação elétrica e ligação com os fluidos
│   ├── pneu/                   # Peças pneumáticas e hidráulicas, válvula configurável
│   ├── symbols*.rs             # Catálogo de peças elétricas
│   ├── io.rs, qet.rs, ct/      # Leitura e gravação de arquivos
│   ├── export.rs               # PDF, SVG, DXF, imagens e .cad
│   ├── parts.rs                # Lista de peças
│   ├── i18n.rs, i18n/          # Textos nos quatro idiomas
│   └── failure.rs              # Mensagens de erro traduzíveis
├── crates/rustsimu-mobile/     # Versão para tablet e telemóvel (Slint)
├── crates/ct-parser/           # Leitor do FluidSIM e cálculo de ar e óleo
├── vendor/iced_tiny_skia/      # Renderizador por software do Iced, com correções
├── symbols_qet/                # Símbolos SVG e catálogo
├── Projetos/                   # Exemplos
├── packaging/                  # Pacotes para Windows, Linux e macOS
├── tests/                      # Testes de integração
└── Docs/                       # Documentação
```

## Licença

O RustSimu é software livre, distribuído sob a **GNU General Public License, versão 3 ou posterior** (GPL-3.0-or-later). O texto completo está em [LICENSE](LICENSE).

Em resumo, qualquer pessoa pode usar, estudar, copiar, modificar e redistribuir o programa, inclusive para fins comerciais. Quem distribuir o programa, modificado ou não, tem de manter a mesma licença e disponibilizar o código-fonte. O programa vem sem garantia de qualquer tipo.

O projeto é desenvolvido para estudo, projeto e ensino de comandos elétricos e automação industrial.

Partes de terceiros, com licenças próprias compatíveis:

- símbolos da coleção do [QElectroTech](https://qelectrotech.org), que mantêm a licença da coleção original;
- `vendor/iced_tiny_skia`: cópia corrigida do renderizador do [Iced](https://github.com/iced-rs/iced), licença MIT;
- fonte Inter (`assets/fonts`), licença SIL Open Font License 1.1.
