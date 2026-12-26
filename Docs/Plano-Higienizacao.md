# Higienização e organização do projeto

Plano de 25/12/2026. Começou por ser a versão 0.0.4 e entrou na 0.0.3, que ainda não tinha saído (decidido em 26/12/2026). As medidas são de antes de começar, e cada parte só começou depois de aprovada.

**A regra:** o programa faz no fim exatamente o que fazia no início. Limpar e mudar o comportamento nunca vão no mesmo passo.

## O que se encontrou

| O quê | Medida |
|---|---|
| Código | 97 262 linhas no núcleo, 34 935 na aplicação, 9 387 no `ct-parser` (com testes) |
| Módulos soltos na raiz do núcleo | 61, sem pastas por assunto |
| Ficheiros soltos em `rustsimu-app/src` | 34 |
| Ficheiros de produção com mais de 800 linhas | 42 em 164 |
| Funções com mais de 150 linhas | 51. A maior, o catálogo de símbolos, tem 2 587; a maior com lógica, a cascata da simulação, tem 1 159 |
| Módulos que dependem um do outro nos dois sentidos | 48 pares. O `model`, que devia ser a base, depende de 8 outros |
| Testes misturados com o código | 8 083 linhas em 81 ficheiros |
| Funções a que o programa não chega | 91, com 962 linhas; 424 são do formato `.lib` |
| Pastas com README | 1, a raiz |
| Pasta `target` (compilações, fora do git) | 415 GB no disco |

**O que já está limpo:** todas as dependências são usadas, e não há ícones, textos traduzidos nem componentes da interface por usar.

### Coisas no sítio errado

- **Desenhos do programa em `Docs/`.** As peças de ar e de óleo são compiladas a partir de `Docs/Estilo-Valvulas-SVG`. Quem limpasse os documentos partia o programa. Além disso, 73 dos 78 ficheiros dessa pasta estão repetidos em `.claude/skills`.
- **O `ct-parser` faz mais do que ler `.ct`.** Tem lá dentro os cálculos de ar e óleo (`motor.rs`, `oleo.rs`, `contrato.rs`, 2 999 linhas), e vai buscar o `PIC.BIN` a uma pasta do núcleo.
- **Ficheiros de ensaio nos pacotes.** Os instaladores levam a pasta `Projetos` inteira, com `teste.cad`, `teste.qet` e `CADe_S1_disjuntores-teste`.
- **Testes com nome de fase.** `phase0_parity_tests`, `fase9_tests` ou `proposta_a_tests` não dizem o que verificam, e `integration_tests.rs` tem 4 209 linhas de assuntos variados.
- **Um teste que pode passar sem testar.** O das folhas A3 sai logo se não encontrar a `Linha de estampagem LE01.toml`, que não está no git: no GitHub não verifica nada.

## Como vai ficar

Quatro crates em vez de três. A nova, `fluidos`, separa-se sem dificuldade: os três ficheiros só dependem uns dos outros.

```
crates/
  ct-parser/        só a leitura do formato .ct
  fluidos/          cálculo de ar e óleo: contrato, motor, oleo
  rustsimu-core/src/
    model/          projeto, folha, peça, fio, estado
    symbols/        catálogo por família, SVG, peças de ar e de óleo
    sim/            solucionador, comandos, acionamentos, tempos, fluidos
    editing/        colocar, mover, alinhar, rodar, fios, propriedades
    library/        procura, bibliotecas, blocos prontos, artigos
    sheet/          desenho da folha, legenda, textos, árvore de folhas
    project/        numeração, cabos, referências, peças, relatórios, verificação
    files/          .toml, .json, .qet, .cad, .ct, recuperação, pastas
    export/         SVG, PDF, DXF, imagens
    text/           línguas, ajuda, mensagens de erro
    base/           o que não sabe de esquemas: pastas do sistema, codificações, letras
  rustsimu-app/
    src/app/        arranque, estado, projetos abertos, placa gráfica
    src/sheet/      editar e ver a folha, gestos, painéis
    src/windows/    uma pasta por janela
    ui/             a mesma divisão, mais controls/ e icons/
```

**Regras da casa**, que passam a valer para o código novo:

1. As dependências só andam num sentido: `sim` não conhece a folha, o núcleo não conhece a aplicação. No núcleo, cada pasta só usa as que estão à esquerda dela: `text` < `base` < `model` < `symbols` < `sim` < `project` < `sheet` < `library` < `files` < `editing` < `export`.
2. Um ficheiro tem até 800 linhas e uma função até 150. As tabelas de dados podem passar, se só tiverem dados.
3. Os testes de um módulo ficam em `nome/tests.rs`; os que juntam várias partes, em `tests/<assunto>/`.
4. Cada pasta tem um `README.md` curto: o que faz, o que não faz, os ficheiros numa linha cada, e de quem depende.
5. Um teste, o **guardião**, falha se uma pasta não tiver README, se o README não falar de um ficheiro, ou se as regras 1 e 2 forem quebradas. Sem ele, em três meses estava tudo como antes.

## Partes

Cada parte acaba com tudo verde e, se o autorizar, com um commit só dela. Se algo correr mal, volta-se atrás uma parte e não tudo.

### 0. Rede de segurança (P)

- [ ] Commit local do que está feito. Há 3 252 ficheiros mudados e 87 entradas novas por guardar; sem este ponto não há para onde voltar.
- [x] Um **retrato** do programa, em `crates/rustsimu-app/examples/retrato`: 1569 ficheiros com o que sai de cada exemplo, cada peça e cada bloco pronto (SVG, PDF, DXF e PNG, os formatos em que se grava, os relatórios, a verificação e a simulação passo a passo), milhares de edições sorteadas, os textos nas quatro línguas, e 75 janelas em computador, tablet e telemóvel.
- [x] Um comando que tira o retrato outra vez e diz o que mudou (45 s para o núcleo, 45 s para as janelas). Corre no fim de cada parte e tem de dar zero diferenças. Experimentado com cinco defeitos postos de propósito numa cópia: apanhou os cinco.

O que o retrato **não** vê: a importação de `.ct` (não há ficheiros de exemplo; ficam os testes que já existem), o APK, a impressão, e o que só se nota a mexer com o rato, como arrastar. Isso continua a ser experimentado à mão.

O primeiro defeito que encontrou, já corrigido: a lista «ligado a» de um borne vinha por outra ordem de cada vez que se abria a peça.

### 1. Apagar o que está a mais (M)

- [x] As funções a que ninguém chega, confirmadas uma a uma pelo que o compilador põe nos programas (a contagem pelos nomes enganava-se nas que têm o mesmo nome). Também o `prefs.rs`, o `lang_map.rs` e o formato `.lib`. Saíram cerca de 1 900 linhas de código e 16 textos traduzidos que só essas funções mostravam.
- [x] Os três `partida_direta.*` da raiz: nenhum código os abre.
- [x] A maquete antiga em `Docs/` (`index.html`, `app.js`, `styles.css`): nada aponta para ela.
- [x] Os cinco ficheiros de ensaio de `Projetos/` passaram para `crates/rustsimu-core/tests/fixtures/projetos`, e já não vão nos pacotes.
- [x] Os 73 ficheiros repetidos ficaram só em `Docs/Estilo-Valvulas-SVG`, e a skill aponta para lá. Saíram também quatro desenhos dela, versões antigas dos que lá estão.
- [x] `cargo clean`: devolveu 484 GB (a pasta tinha crescido desde a medida).
- [x] Informação de depuração reduzida nas compilações de trabalho (`[profile.dev]` no `Cargo.toml`).

**Ficou de propósito, e só os testes usam:** `parse_cad_bytes`, `load_document`, `active_document`, `has_text`, `ConceptDictionary::concepts`, o `From<bool>` de `ExportOptions`, `MotorFluidos::{meio, curso_cilindro, passo}`, `EstadoPistao::curso`, os `CONJUNTO_*` do dicionário `.ct`, `DRIVE_MODES` e as constantes da grelha no `model.rs`. Muitos testes veem por aí o que o programa faz. Na parte 2 quase todas passaram para as ajudas dos testes.

Não se toca: os símbolos repetidos em `simbolos/QET` (os nomes estão gravados nos projetos), as notas `// RE: 0x...`, e a limpeza de versões antigas no instalador do Windows e no Android.

### 2. Arrumar os testes (M), feita em 25/12/2026

- [x] Nomes por assunto: `simulacao`, `ficheiros`, `simbolos`, `fluidos`, `folha`, `relatorios`.
- [x] Partir o `integration_tests.rs` por esses assuntos. O maior ficheiro de `tests/` tem agora 726 linhas, e cada módulo começa por dizer o que verifica.
- [x] Tirar para `tests.rs` os testes que estavam no meio do código: 81 blocos. Três desses ficheiros passam das 800 linhas (`articles`, `project_reports` e `editor` da aplicação); partem-se na parte 4, com os módulos.
- [x] Menos programas de teste: eram 46, com 6,6 GB; são 18, com 0,8 GB. Seis no núcleo (um por assunto), dois no leitor de `.ct`, dois na aplicação, e os das próprias crates.
- [x] Nenhum teste passa por faltar um ficheiro. Eram 12 que podiam sair sem verificar nada. Os do `.ct` refazem um ficheiro a partir do texto que já estava no repositório; seis precisam dos exemplos do FluidSIM, ficam como ignorados e correm com `RUSTSIMU_CT=<pasta>`.
- [x] As funções que só os testes usavam saíram do programa: umas estão em `tests/comum`, outras em `ct-parser/tests/fluidos`. Ficou `has_text`, que os testes da aplicação precisam de pedir ao núcleo.
- [x] Os textos do catálogo das línguas sem uso: 29, vistos um a um no código, na interface, no Java do Android e nas bibliotecas de símbolos.
- [x] `crates/rustsimu-core/tests/README.md`, com as regras e com os que só correm a pedido.

O número de testes não desceu: eram 841, são 842. Saíram três: `test_qet_kaefer_open_simulate_and_roundtrip` (o ficheiro já não existe; no lugar dele há `um_projeto_de_automovel_abre_e_trabalha`, com um projeto feito no próprio teste), `decifra_tp101_se_presente` (agora `decifrar_devolve_o_texto_original`) e `a_linha_de_estampagem_cabe_nas_folhas_a3_deitadas` (agora `a_folha_a3_deitada_e_o_dobro_da_a4` e `as_pecas_dos_exemplos_cabem_na_folha`).

**Defeito encontrado e corrigido à parte (25/12/2026):** ao importar `.ct`, havia tubos na diagonal em 128 dos 275 exemplos. Ao procurar a causa viu-se que muitos tubos também se perdiam ou ficavam ligados a outros. Eram cinco defeitos:

- as reguladoras de caudal e as válvulas de simultaneidade vinham deitadas, porque o FluidSIM as desenha de pé com o ângulo a zero;
- ao religar um borne que mudou de sítio nos dois sentidos, a ponta do tubo ia atrás dele e o tubo entortava;
- um tubo com um módulo por desenhar no ficheiro chegava cortado ao meio;
- um tubo muito curto, entre peças quase encostadas, não chegava à folha;
- quatro tubos unidos em cruz passavam a dois que só se cruzavam.

| Nos 275 exemplos | Antes | Depois |
| :--- | ---: | ---: |
| Tubos na diagonal | 277 | 0 |
| Pares de bornes que o ficheiro liga e a folha não (em 6957) | 1054 | 0 |
| Ficheiros com ligações a mais | 140 | 0 |

Depois dos cinco ficavam 20 pares em falta e 47 ficheiros com ligações a mais. O que os causava, corrigido no mesmo dia:

- as linhas `gate` e `CON` contam os objetos pela ordem no ficheiro. O número escrito em `O<n>` está desatualizado em 16 exemplos;
- as posições eram arredondadas a meio módulo. Tudo o que se liga está em múltiplos de 6144 unidades, que são 3 u da nossa folha: já não se arredonda nada;
- um tubo que, no original, passa por cima da ponta de outro ficava ligado a ele. Agora contorna-a (`ct/desvios.rs`);
- as válvulas vinham todas com o mesmo comando. Agora leem-se os do ficheiro (`ct/valvulas.rs`), e a pilotagem tem onde ligar;
- o gerador, o voltímetro e os controladores tinham os bornes onde calhava. Têm desenho novo (`pneu/instrumentos.rs`), e um projeto guardado com eles migra ao abrir (versão 7 dos bornes);
- a procura de uma classe do FluidSIM falhava quando o nome tem minúsculas, e essas peças ficavam sem nome nos bornes;
- a folha vinha com a legenda do projeto de exemplo, e em A4 mesmo quando o desenho não cabia (138 dos 275).

O teste `os_exemplos_entram_direitos_e_na_grelha` percorre todas as pastas e já não tem lista de exceções. O retrato do programa, fora da importação, deu zero diferenças.

**Ainda não vem de um `.ct`** (o programa avisa ao abrir): peças digitais e lógicas (em 65 dos 275 exemplos), válvulas e sensores proporcionais (25), temporizadores de ar (3), gráficos, diagramas e listas de peças. Os instrumentos vêm, mas não simulam. Criar lista para desenhar e criar a simulação utilizando a skill. A lista está em [Pecas-CT-Em-Falta.md](Pecas-CT-Em-Falta.md); ao fazê-la viu-se que faltam mais peças do que as desta frase. /rustsimu-html-svg

### 3. Arrumar em pastas (G)

- [x] Criar a crate `fluidos` e levar o `PIC.BIN` para quem o usa. O `ct-parser` ficou só com a leitura do `.ct`.
- [x] Levar os desenhos de `Docs/Estilo-Valvulas-SVG` para junto dos símbolos: 76 ficheiros, em `crates/rustsimu-core/desenhos`. Os dois comparadores em HTML ficaram em `Docs`.
- [x] Mover os 61 módulos do núcleo e os 34 ficheiros da aplicação para as pastas, sem mudar uma linha de lógica. A `ui/` tem a mesma divisão.
- [x] Desfazer os pares que dependem um do outro, a começar pelo `model`. Entre pastas havia 99 usos ao contrário da ordem; não ficou nenhum.
- [x] Atualizar pacotes, CI, `AGENTS.md`, skills e agentes, que têm caminhos escritos. O CI passou a verificar as quatro crates: antes só via a aplicação e o núcleo.

Há uma pasta que não estava no plano, a `base`. Tem o que várias pastas usam e que não sabe nada de esquemas; sem ela, o `model` continuava a depender das outras. A ordem ainda não é vigiada por um teste: isso é do guardião, na parte 5.

### 4. Partir os ficheiros e as funções grandes (G)

- [x] As tabelas (catálogo de símbolos, FluidSIM, dicionário `.ct`) por família de peças.
- [x] A simulação: a cascata e o passo, uma função por tipo de peça. O cálculo de ar e o de óleo, na crate `fluidos`, também.
- [x] O desenho da folha e a exportação SVG, que percorrem os tipos de peça cada um por seu lado.
- [x] Ler e gravar `.qet` e `.cad`, em dois ficheiros.
- [x] A aplicação: `lib.rs`, `editor.rs`, `screens.rs` e `app.slint`, e as janelas que também passavam do tamanho.

É a parte com mais risco, por isso vem depois do retrato e dos testes arrumados. Vai uma função de cada vez.

Acabada em 26/12/2026:

| O que se mediu | Antes | Agora |
|---|---|---|
| Ficheiros com mais de 800 linhas | 42 | 2, só com dados: os textos das quatro línguas e a eletrónica de potência (803) |
| Funções com mais de 150 linhas | 51 | 17, só com dados: as listas de peças e de conceitos |
| Janela principal (`app.slint`) | 2 937 linhas | 356 |
| Arranque da aplicação (`lib.rs`) | 2 090 linhas | 187; cada janela liga os seus botões |

O que se comparou, além dos testes: o retrato do programa e o das janelas, as tabelas de dados uma a uma, e o código antigo contra o novo em 48 mil circuitos de óleo ao acaso, nos tubos dos 275 exemplos `.ct` e na colocação das 1 044 peças da biblioteca.

O retrato das janelas não carrega em teclas nem na folha. Por isso o programa antigo e o novo receberam também os mesmos gestos, no computador, no tablet e no telemóvel: selecionar, rodar, colar, traçar um fio, trocar de projeto e simular. Ficaram iguais.

O retrato das janelas serviu logo: partida a janela principal, a barra de menus do computador ficou tapada, sem que nenhum teste desse por isso. O porquê está no `AGENTS.md`.

### 5. READMEs e decisões (M)

- [x] Um README em cada pasta de código, de símbolos, de exemplos e de empacotamento.
- [x] `Docs/decisoes/`: uma página curta por decisão (o que se decidiu, porquê, o que ficou de fora). Já há 15 numeradas na avaliação técnica antiga e muitas espalhadas pelo plano de reconstrução.
- [x] `Docs/` em quatro pastas: `decisoes`, `normas`, `utilizador` (guias e idiomas) e `historico`.
- [x] O teste guardião.

Feita em 26/12/2026:

| O quê | Como ficou |
|---|---|
| READMEs | 108 novos: um em cada pasta de código, e um em `simbolos`, `Projetos`, `packaging`, `assets`, `logos` e nas dos desenhos e ficheiros de ensaio. Cada um diz o que a pasta faz, o que não faz, de quem depende e uma linha por ficheiro. |
| Primeira linha | Todos os ficheiros de código começam agora por dizer o que fazem: 17 não o diziam, e em 29 estava desatualizado ou pouco claro. |
| Decisões | [23 páginas](decisoes/README.md), com uma tabela que diz onde está hoje cada uma das 15 de novembro. |
| Documentos | Nas quatro pastas, com um [índice](README.md). A norma da grelha foi reescrita e a das réguas de bornes resumida: apontavam para ficheiros que já não existem. |
| Guia em PDF | Refeito nas quatro línguas. Os de `Docs` eram de antes de os textos da folha ficarem à medida dela (25/12); o do menu Ajuda já estava certo. |
| Guardião | [Um teste](../crates/rustsimu-core/tests/guardiao/README.md) de menos de um segundo. Confere também a linha que diz de quem depende cada pasta do núcleo. Experimentado a quebrar cada regra de propósito, 15 vezes: deu sempre por isso. |

As maquetes não se apagaram: estão em `Docs/historico/mockups`, à espera de uma decisão.

O que prova que nada mudou: o retrato com zero diferenças (1569 ficheiros), 879 testes sem falhas (869 de antes e 10 do guardião), os exemplos `.ct`, e Android e Windows sem avisos.

### 6. Fechar a versão (M)

- [x] Tudo a correr: testes, clippy, formatação, Windows, Android, os pacotes, e o programa à mão em computador, tablet e telemóvel.
  - Telefone (Android 8.1): atualizar por cima da versão antiga, simular, editar, guardar e exportar. Corrigiram-se aí o botão Voltar, que saía do programa com uma janela aberta, e as janelas que ficavam por baixo dos botões do sistema.
  - Linux: a pasta portátil e o conteúdo do AppImage abrem, simulam, guardam e reabrem numa casa vazia.
  - Tablet (Android 16), deitado e ao alto: todas as janelas, um bloco de ar a correr, fios com o dedo, guardar, recuperar um projeto e simular um de 16 folhas. Corrigiu-se a janela dos relatórios, que ao alto tinha a lista por cima dos botões.
  - O instalador do Windows, o `.dmg`, o `.deb`, o `.rpm` e o AppImage fechado só se fazem no GitHub, ao publicar.
- [x] O README principal refeito nas quatro línguas, com imagens novas e as funções desta versão. As imagens tiram-se com `examples/retrato/imagens.py`.
- [x] Número da versão, notas da versão e `ROADMAP.md`.

## Decisões suas

| Decisão | O que proponho, ou o que ficou decidido |
|---|---|
| Versão | **Decidido em 26/12/2026:** sai tudo na 0.0.3, porque ela ainda não foi publicada e saltar da 0.0.2 para a 0.0.4 era estranho para quem usa o programa. Na véspera tinha-se pensado em pôr a limpeza na 0.0.4. |
| Formato `.lib` | Apagar as 424 linhas. Tinha ficado para depois, mas as bibliotecas em `.toml` e o editor de símbolos fazem o mesmo e melhor, e o código continua no histórico do git. |
| Documentos antigos | Tirar deles as decisões e passá-los para `Docs/historico`. As maquetes (`Docs/mockups`, 1,8 MB) apagam-se. |

## Ideias

**Feita em 26/12/2026, entra na 0.0.3:** copiar e colar uma bobina com os contactos dela dá-lhes TAGs novas. Antes, os contactos colados continuavam a obedecer à bobina original. As regras são as dos blocos prontos, agora em `editing/tags.rs`:

- Muda o aparelho que o projeto já tenha, em qualquer folha, e muda com ele tudo o que veio na mesma cópia: contactos, polos, térmicos, e as válvulas ligadas a um solenoide.
- Um contacto copiado sem a bobina continua na dele. O que se corta e se cola fica com as TAGs que tinha.
- Um circuito de ar copiado com o cilindro passa inteiro para o número seguinte (`1A1`, `1V1`, `1Y1` para `2A1`, `2V1`, `2Y1`).
- Uma válvula copiada sem o solenoide é outra válvula (`1V2`), e a verificação do projeto diz que lhe falta a bobina.

**Para a seguinte, a minha favorita: modo de avarias.** O professor esconde avarias num projeto (um fio partido, um contacto colado, uma bobina queimada, uma fuga de ar) e o aluno tem de as encontrar com um multímetro e um manómetro na simulação, sem as ver no desenho. No fim, o programa mostra o que ele mediu e se acertou. Os blocos prontos servem logo de exercícios. Convém vir depois da limpeza, porque mexe na simulação.

**Outra, mais pequena: diagrama de tempos.** O que cada bobina, contacto e cilindro fez ao longo da simulação, em linhas umas por baixo das outras, para ver no ecrã e pôr no PDF.
