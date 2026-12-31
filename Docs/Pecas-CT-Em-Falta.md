# Peças dos `.ct` que faltam: desenho e simulação

Lista de 25/12/2026, feita a passar os 275 exemplos do FluidSIM pelo nosso importador e a ensaiar na simulação as peças que ele traz. Serve de guia a quem as for fazer, com a skill `rustsimu-html-svg`.

Um exemplo está **completo** quando todas as peças dele chegam à folha e entram na simulação. Não quer dizer que o circuito já foi comparado passo a passo com o original.

> **Desde 30/12/2026, o digital e o GRAFCET ficam para uma versão 0.0.x** ([decisão 52](decisoes/52-o-que-entra-na-0-0-4a.md)), e o estado de cada peça segue-se na [lista de peças](Component-Library-RustSimu/README.md). Esta página continua a valer para o que é próprio dos `.ct`: códigos, bornes, dados e exemplos. As letras dos lotes daqui não são as da lista.

## Resumo

| Lote | O que é | Tipos | Peças nos exemplos | Exemplos | Completos depois |
| :--- | :--- | ---: | ---: | ---: | ---: |
| | Em 25/12/2026 | | | | 78 |
| **A** (feito em 27/12/2026) | Já temos peça: falta ligá-la ou corrigi-la. Quase sem desenho | 12 | 158 | 98 | 126 |
| **B** (4 dos 10 feitos em 27/12/2026) | Ar: temporizador, contador, sequência, estrangulador, depósito | 10 | 82 | 48 | 154 |
| **C** | Sinais analógicos e válvula proporcional | 10 | 145 | 29 | 183 |
| **D** | Lógica digital e módulo lógico | 23 | 1570 | 65 | 246 |
| **E** | GRAFCET | 2 | 364 | 29 | 275 |
| **F** | Listas, diagramas e ligações ao exterior (não são peças do circuito) | 6 | 149 | 118 | |

A última coluna soma os lotes pela ordem da tabela e não conta o F, que não muda o funcionamento do circuito. **Em 31/12/2026 são 183**, contados pelo teste `quantos_exemplos_ficam_completos`. O que mais completa a seguir é o D, com 63.

## Antes de começar

- **Trabalhar nesta pasta, não numa cópia tirada do git.** À data desta lista nada está guardado desde `f282d3bf`, e o código mudou muito depois disso.
- **Os caminhos mudaram a 25/12/2026.** Os símbolos estão em `crates/rustsimu-core/src/symbols/`, os SVG de ar e óleo em `crates/rustsimu-core/desenhos/` (antes em `Docs/Estilo-Valvulas-SVG`), o cálculo de ar e óleo na crate `crates/fluidos` e a leitura do `.ct` em `crates/ct-parser` e `crates/rustsimu-core/src/files/ct/`. A interface antiga, em Iced, já não existe. O mapa das pastas está no `AGENTS.md`.
- **Os ficheiros grandes foram partidos a 26/12/2026** (parte 4 do [plano de higienização](Plano-Higienizacao.md)). O catálogo de símbolos está em `symbols/catalog/`, um ficheiro por família; a simulação em `sim/solver/` e `sim/fluids/`; o dicionário do `.ct` em `crates/ct-parser/src/dicionario/`.
- **Os exemplos são da Festo.** Estão em `/mnt/Dados/Projetos/Downloads_Projetos/ct`. Não se copiam para o repositório, nem os ficheiros nem os desenhos: o símbolo é nosso, pela IEC 60617 ou pela ISO 1219-1.
- **Uma peça nova não tem o lado «Atual»** no comparador. Mostra-se só a proposta A, em repouso e acionada, e só entra no programa depois de aprovada.

### Como ler as tabelas

- **Código** é o nome do objeto dentro do `.ct`.
- **Bornes** dá a posição de cada porta do ficheiro, em unidades da folha (1 u = 8 px do SVG), a contar da porta 1: `x` para a direita e `y` para baixo, com a peça em pé. São todas múltiplas de 3 u. Se os nossos bornes ficarem nestas distâncias, os fios encaixam sem desvios.
- **Dados** são as propriedades do ficheiro que contam para a simulação, com valores que aparecem nos exemplos.
- **Ensaio** é o exemplo mais pequeno que tem a peça.
- **(?)** marca o que li no desenho ou deduzi das ligações, e que convém confirmar numa fonte técnica antes de fixar.

## A. Já temos peça, falta ligar

**Feito em 27/12/2026.** Cada código passou a ser a nossa peça, com os dados do ficheiro:

| Código | Peças / exemplos | O que é agora |
| :--- | :--- | :--- |
| `PPE2` unidade de conservação simples | 44 / 44 | Regula o que recebe, até `P_SOLL`, com o desenho simplificado. As vias ficaram a 96 px uma da outra, e os projetos antigos religam-se ao abrir |
| `AccPneu2` depósito de ar | 21 / 15 | `ADEP2`, com o volume do ficheiro; `ADEP1` quando a via 2 está solta |
| `PVP1` regulador de pressão, `PRV` | 11 / 9 e 5 / 5 | O mesmo. Na `PVP1` o ar entra por baixo e sai por cima, em todos os exemplos: **a via de baixo passou a ser a 1 e a de cima a 2** |
| `E_B001`, `E_B002`, `E_B003`, `E_B008` detetores | 83 / 37 | 7512, 7500, 7506 e 7550, com `+`, `-` e `Q` |
| `E_S003` contacto comutador | 8 / 5 | 7003, com 11, 12 e 14 |
| `WV_2`, `WV_4`, `PVWM_DXF` válvulas | 10 / 10 | A válvula configurável, com as casas e os comandos do ficheiro |
| `CylDPZPA`, `CylDGPPPVAB` cilindros | 2 / 2 | `PAL2`, com os diâmetros e a massa do ficheiro. O travão e a guia deles não se simulam |

| Código | Dado | Onde fica |
| :--- | :--- | :--- |
| `PVS4` | `LEVEL` | A abertura, também 0 (fechada) |
| `PVG2`, `PVG3` | `LEVEL`, `NN_FLOW`, `VOL` | Ajustes da peça. O tempo é o que o depósito demora a encher até à pressão de comutação, 3 bar de início |
| `E_K007`, `E_K008` | `DELAY_TIME` | O tempo do relé |
| `E_P010` | `N` | A contagem |
| Cilindros | `HUB`, `S_RESET` | Curso e posição inicial. Antes, qualquer posição acima de 0 contava como avançado |
| `R_SCHALT` | `label1` sem `label0` | O contacto da ponta avançada. Antes perdia-se, e 32 detetores ficavam sem cilindro |

A leitura dos dados está em `files/ct/ajustes.rs`. O caudal nominal das válvulas (`NN_FLOW`) também vem. O das reguladoras também, desde a parte 4.

## B. Ar

**Feitas em 27/12/2026**, com as peças das fichas:

| Código | O que é agora | O que se confirmou nos exemplos |
| :--- | :--- | :--- |
| `TimerClosedP` | `PTNF` | Conta desde o ar na via 1; o tempo vem em `DELAY_TIME` |
| `DV_P1` | `PEST` | Aperta nos dois sentidos; a abertura vem em `LEVEL` |
| `CheckValvePilotOperatedP` | `PRETA` | A porta 3 é o piloto 12, e `M` é a relação de áreas |
| `PAZ1` | `PCNT` | 1 é o impulso (12), 2 o rearme (10), 3 a saída (2), 4 a alimentação (1) |

O caudal de retorno da `PVS4` lê-se em `R_H_R` (?). Um projeto guardado com o `PAZ1` antigo, só desenho, fica como estava.

O cálculo está em `crates/fluidos/src/motor.rs` e na pasta `motor/`, um `Dispositivo` por peça.

| Código | Peças / exemplos | Bornes (u) | Dados | O que faz | Desenho e simulação | Ensaio |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `PressureSwitchE` pressostato eletrónico | 5 / 5 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 a saída | `label` 1B3 | A saída liga quando o pressostato de ar (`PSW1`) com a mesma etiqueta tem pressão | **Feito em 31/12/2026**: é a nossa `7577` | `TP201/TP201_10.ct` |

**Feito em 27/12/2026**, com cada porta no borne do nome dela e os dados do ficheiro:

| Código | Peças / exemplos | O que é agora |
| :--- | :--- | :--- |
| `PVG1` válvula de sequência | 11 / 11 | A nossa, com `P_SOLL` na pressão de comutação. A porta 2 do ficheiro é o piloto 12 |
| `PVG1V` comutada por vácuo | 0 / 0 | O mesmo, com vácuo no piloto |
| `PG1` e `PG2` módulos de passo | 22 / 8 e 8 / 8 | Os nossos, que encostam uns aos outros como no ficheiro. O B começa ligado, e L liga-o |
| `QuickStepper` sequenciador | 1 / 1 | `PSEQ`, com as 28 portas |

Os projetos guardados com o desenho antigo do `PVG1`, `PG1` ou `PG2` religam-se ao abrir.

## C. Sinais analógicos e proporcionais

**Falta uma base comum.** A simulação elétrica só sabe que potencial há num fio (`Potential` em `model/mod.rs`: fase, neutro, +, −). Estas peças trocam tensões com valor, de −10 a 10 V. O primeiro passo é dar a um fio um valor em volts, sem mudar o que já existe; depois as peças são pequenas.

| Código | Peças / exemplos | Bornes (u) | Dados | O que faz | Desenho | Ensaio |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `Generator` gerador de sinal | 21 / 21 | 1, só a saída | `FUNCTION` 0; 3; 2; 4. `FREQ` 0,1; 0,5; 1; 2… `AMP` 1; 5; 2; 10… `YOFFSET` 3; 5; 0; -10… `PROFILE` | Dá uma tensão constante ou uma onda. `FUNCTION` de 0 a 4 é quadrada, seno, triangular, constante e perfil, pela ordem dos desenhos que o próprio ficheiro traz. Os pontos do `PROFILE` não se importam: o programa avisa | Feito: entra como o nosso gerador, de um ou de dois bornes | `TP111/TP111_18.ct` |
| `VMeter` voltímetro | 20 / 16 | 1 em (0, 0), 2 em (0, 15) | | Mostra a tensão entre os dois bornes | Feito: entra como o nosso voltímetro, que mostra o valor | `TP111/TP111_18.ct` |
| `PressSenseProp` sensor de pressão, lado do ar | 19 / 19 | 1 | `PMIN` 0, `PMAX` 10 bar. `label` | Mede a pressão e passa-a ao `ESenseProp` com a mesma etiqueta | Feito | `TP111/TP111_01.ct` |
| `ESenseProp` sensor de pressão, lado elétrico | 19 / 19 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 o sinal | `label` | Dá na saída uma tensão proporcional à pressão | Feito | `TP111/TP111_01.ct` |
| `Comparator` comparador | 9 / 6 | 1 em (0, 0), 2 em (0, 24), 3 em (-24, 12). 1 é +24 V, 2 é 0 V, 3 a entrada do sinal | `VS` 3; 4; 3,5; 2,2 V. `HYST` 0; 1; 0,4 V. `label` | Acima de `VS` atua os contactos com a mesma etiqueta, como uma bobina. `HYST` evita que fique a tremer | Feito: entra como o nosso comparador; a saída `y`, que o ficheiro não tem, fica por ligar | `TP111/TP111_02.ct` |
| `VSolProp` solenoide proporcional | 16 / 16 | 1 em (0, 0), 2 em (0, 18), 3 em (-12, 9). 1 é +24 V, 2 é 0 V, 3 a entrada do sinal | `label` | Comanda a `PropValve` com a mesma etiqueta | Feito: entra como o nosso solenoide com posição controlada | `TP111/TP111_17.ct` |
| `PropValve` válvula proporcional 5/3 | 16 / 16 | 1 em (0, 0), 2 em (12, 0), 3 em (0, 24), 4 em (6, 24), 5 em (12, 24). As três de baixo são 5, 1 e 3 | `NN_FLOW` 773 l/min. `PPOS_RESET` 0. A etiqueta do solenoide está na porta 6, que não é uma via | O carretel fica onde a tensão o põe: ao centro com 5 V, todo para um lado com 0 V e para o outro com 10 V (?) | Feito: entra como a nossa 5/3 proporcional, ligada ao solenoide pela etiqueta da porta 6 (`UPEConnection`) e com o caudal do ficheiro | `TP111/TP111_17.ct` |
| `DispEncProp` potenciómetro linear | 6 / 6 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 o sinal | `POT_MIN` 0, `POT_MAX` 10 V. `label` | Tensão proporcional à posição do cilindro com a mesma etiqueta | Feito | `TP111/TP111_17.ct` |
| `LoopController` controlador de estado | 6 / 6 | 1 em (0, 0), 2 em (0, 18), 3 em (-15, 6), 4 em (-15, 12), 5 em (15, 9). 1 é +24 V, 2 é 0 V, 3 é `w`, 4 é `x`, 5 é `y` | `K1`, `K2`, `K3`, `KG`, `KO`, `OUTPUT_MODE` | Compara o valor pedido `w` com o medido `x` e dá `y` | Feito: entra como a nossa placa, com os ajustes do ficheiro | `TP111/TP111_18.ct` |
| `LoopControllerPID` controlador PID | 13 / 13 | Os mesmos | `KP`, `KI`, `KD`, `KO`, `OUTPUT_MODE` | O mesmo, com os termos P, I e D | Feito: entra como a nossa placa, com os ajustes do ficheiro | `TP111/TP111_08.ct` |

Ordem que se ensaia melhor: tensão nos fios, gerador e voltímetro; depois sensor de pressão e comparador; por fim válvula proporcional, potenciómetro e controladores, que só fazem sentido juntos.

## D. Lógica digital

**Decisão que isto muda:** a lógica digital saiu do programa a 17/12/2026 (Fase 2 do [plano de reconstrução](historico/Plano-Reconstrucao.md)). As peças antigas abrem como um bloco simples, em `symbols/symbols_retired.rs`. A simulação de então pode servir de apoio: `git show d76446ae^:src/sim/logic.rs`.

**Falta uma base comum**, por esta ordem:

1. **Um tipo de fio para sinais digitais.** Hoje os fios digitais de um `.ct` chegam à folha **como tubos de ar soltos**, sem nada nas pontas. Acontece nos 65 exemplos.
2. **O cálculo:** cada rede digital vale 0 ou 1, por passos, com memória do passo anterior.
3. **As entradas por ligar.** Em mais de metade dos `AndD1` só estão ligadas duas das três: uma entrada solta conta como 1 no E e como 0 no OU (?).

Quase todas usam a mesma caixa e só três disposições de bornes. A coluna «Bornes» diz qual:

| Disposição | Entradas | Saída |
| :--- | :--- | :--- |
| **1E** | 1 em (0, 0) | 2 em (24, 0) |
| **2E** | 1 em (0, 0), 2 em (0, 6) | 3 em (24, 3) |
| **3E** | 1 em (0, 0), 2 em (0, 6), 3 em (0, 12) | 4 em (24, 6) |

| Código | Peças / exemplos | Bornes | Dados | O que faz | Antiga | Ensaio |
| :--- | :--- | :--- | :--- | :--- | ---: | :--- |
| `AndD1` E | 200 / 49 | 3E | | 1 se todas forem 1 | 10000 | `digital/d_19.ct` |
| `OrD1` OU | 112 / 36 | 3E | | 1 se alguma for 1 | 10010 | `digital/d_05.ct` |
| `NotD1` negação | 101 / 39 | 1E | | O contrário da entrada | 10056 | `digital/d_19.ct` |
| `NandD1` E negado | 1 / 1 | 3E | | O contrário do E | 10020 | `digital/d_03.ct` |
| `NorD1` OU negado | 8 / 3 | 3E | | O contrário do OU | 10030 | `digital/d_14.ct` |
| `XorD1` OU exclusivo | 51 / 11 | 2E | | 1 se forem diferentes | 10057 | `digital/d_05.ct` |
| `AndRampD1` E com flanco | 14 / 2 | 3E | | Um impulso de um passo quando o E passa a 1 | | `digital/easyport.ct` |
| `SourceTrueD` nível alto | 2 / 2 | só uma saída | | Sempre 1 | | `digital/d_18.ct` |
| `SourceFalseD` nível baixo | 4 / 4 | só uma saída | | Sempre 0 | | `digital/d_18.ct` |
| `BufferD` marca (M) | 12 / 3 | 1E | `INIT` false | Guarda o valor da entrada para o passo seguinte (?) | | `digital/d_30.ct` |
| `SelfMaintainingRelayD1` memória RS | 84 / 33 | 2E: S e R | | S liga e R desliga; R ganha (?) | 10080 | `digital/d_06.ct` |
| `ImpulseRelayD1` telerruptor | 34 / 12 | 2E: impulso e R | | Cada impulso troca a saída; R põe-na a 0 | 10081 | `digital/d_06.ct` |
| `SwitchOnDelayD1` atraso à ligação | 82 / 25 | 1E | `DELAY_TIME` 10; 20; 30; 1000… | Liga depois do tempo, se a entrada se mantiver | 10082 | `digital/d_05.ct` |
| `SwitchOffDelayD1` atraso ao desligar | 30 / 15 | 2E: impulso e R | `DELAY_TIME` 900; 100; 500; 600… | Liga logo e desliga depois do tempo | 10083 | `digital/d_33.ct` |
| `SwitchSaveOnDelayD1` atraso com memória | 9 / 6 | 2E: impulso e R | `DELAY_TIME` 30; 200; 600; 50… | Um impulso basta: conta o tempo, liga e fica até R | | `d_23.ct` |
| `WipingRelayD1` impulso | 1 / 1 | 1E | `DELAY_TIME` 10 | Liga logo e desliga passado o tempo, ou quando a entrada cair | 10097 | `digital/d_20.ct` |
| `ImpulseGeneratorD1` intermitente | 9 / 8 | 1E | `DELAY_TIME` 10; 1; 5; 30… | Com a entrada a 1, liga e desliga a tempos iguais | 10085 | `digital/d_10.ct` |
| `AsynchronousImpulseGeneratorD1` intermitente assimétrico | 2 / 1 | 2E: ligar e inverter (?) | `TH` 100, `TL` 10 | O mesmo, com tempos diferentes a 1 e a 0 | 10084 | `digital/d_32.ct` |
| `TimeSwitchD` interruptor horário | 24 / 13 | só uma saída | `DELAY_TIME` 600; 300; 1800; 1200… `TH` 100; 50; 150; 250… `TL` 300; 200; 1800; 1000… | Espera e depois repete: `TH` a 1, `TL` a 0 (?) | | `digital/d_05.ct` |
| `ForAndBackCounterD1` contador | 25 / 8 | 3E: R, impulsos, sentido (?) | `N` 5; 2; 3; 4… | Conta para cima ou para baixo e liga ao chegar a `N` | 10091 | `digital/d_06.ct` |
| `SwitchD` entrada I | 372 / 64 | 1 em (0, 0), 2 em (24, 0), 3 em (6, -9), 4 em (18, 9). 1 é o sinal elétrico e 2 a saída digital; 3 e 4 são a alimentação | `enum`, o nome | Passa de tensão elétrica a 0 ou 1. Sem nada na porta 1 clica-se nela, como num interruptor | 10086 | `digital/d_06.ct` |
| `OutputQD1` saída Q | 365 / 65 | 1 em (0, 0), 2 em (24, -3), 3 em (24, 3), 4 em (6, -9), 5 em (18, 9). 1 é a entrada digital, 2 repete-a, 3 é a saída elétrica; 4 e 5 são a alimentação | `enum`, o nome | Passa de 0 ou 1 a tensão elétrica, e mostra o estado | 10087 | `digital/d_05.ct` |
| `LogoBox` módulo lógico | 28 / 28 | 18, a 9 u uns dos outros. Em cima 24 V e I0 a I7; em baixo 0 V e Q0 a Q7, 75 u abaixo | | Leva um circuito digital dentro, com 8 entradas e 8 saídas | 10202 | `TP201L/TP201_03lb.ct` |

Os tempos parecem estar em segundos (há valores como 1.5 e 900), mas convém confirmar antes de os fixar.

**O módulo lógico.** O circuito de dentro está gravado na mesma página do ficheiro, com coordenadas próprias que caem **por cima** do circuito de fora. Os 28 exemplos com `LogoBox` têm sempre oito `SwitchD` e oito `OutputQD1`. É preciso separar os dois e escolher onde mostrar o de dentro. A minha proposta é uma folha própria do projeto, com I0 a I7 e Q0 a Q7 ligados aos bornes do módulo.

## E. GRAFCET

Também saiu na Fase 2, e pede mais do que desenhos: um cálculo de etapas e um leitor de condições. O antigo está em `git show d76446ae^:src/sim/grafcet.rs`, e as peças retiradas são as 10100 a 10112.

| Código | Peças / exemplos | O que é |
| :--- | :--- | :--- |
| `GRAPHRECT`, `graph_type` 1 | 156 / 29 | Etapa. `NAME` é o número; com `mod_flag` 1 é a inicial (?) |
| `GRAPHRECT`, `graph_type` 2 | 47 / 18 | Ação: `VAR` e `ACTION` (por exemplo `C` e `C + 1`), com a condição em `COND` |
| `GRAPHRECT`, `graph_type` 3 | 139 / 26 | Transição. `COND` tem a condição: `1B1`, `C > 3`, `1s/X1`, `FE NOT S2` |
| `GRAPHRECT`, `graph_type` 4 | 6 / 3 | Barra dupla, para ramos em simultâneo (?) |
| `GRAPHRECT`, `graph_type` 5 | 7 / 4 | Moldura de um GRAFCET parcial (?) |
| `GRAPHIO` | 9 / 9 | Caixa de ligação ao circuito: 8 entradas à esquerda e 8 saídas à direita, a 9 u, com os nomes em `IN1`… e `OUT1`… |

Bornes da etapa: em cima, em baixo a 18 u, e ao lado direito para a ação. Tal como na lógica digital, as linhas do GRAFCET chegam hoje à folha como tubos de ar.

## F. Listas, diagramas e ligações ao exterior

Não são peças do circuito, por isso não passam pela skill de símbolos.

| Código | Peças / exemplos | O que é | Proposta |
| :--- | :--- | :--- | :--- |
| `PART_LIST` | 75 / 75 | Lista de peças na folha | Feito em 31/12/2026: vem como a nossa tabela de peças (`files/ct/listas.rs`) |
| `DIAGRAM` | 51 / 51 | Gráfico de curso e estado ao longo do tempo | Esperar pelo diagrama de tempos, que está nas ideias do plano |
| `DXF` | 16 / 16 | Desenho livre, linhas e textos | Trazer como linhas e textos da folha |
| `TERM_DIAG` | 1 / 1 | Tabela de bornes | Já temos relatórios de bornes: só avisar |
| `DDEInput`, `DDEOutput` | 3 / 3 e 3 / 3 | Ligação a um equipamento real ou a outro programa | Deixar de fora a ligação. Se fizer falta, trazer como régua de 8 bornes |
| `group` | 484 / 114 | Só diz que várias peças estão agrupadas | Nada a fazer. Já não aparece no relatório |

## O que fazer em cada peça

- [ ] **Desenho** em repouso e acionado, no estilo da família, aprovado no comparador. Uma peça de ar mostra todas as vias; o nome de um borne elétrico nunca vai no desenho.
- [ ] **Catálogo.** Elétrica: definição em `symbols/` e entrada em `simbolos/IEC/biblioteca.toml`. De ar: SVG em `desenhos/`, conceito, `symbols/pneu/palette.rs` e o grupo em `library::fluid_group`.
- [ ] **Nome nas quatro línguas**, em `text/i18n/catalog.rs`. Nunca o nome de outro programa.
- [ ] **Simulação**, com um teste do que a peça faz e do que não deve fazer.
- [ ] **Importação:** o código em `crates/ct-parser/src/dicionario/`, a peça e os dados em `files/ct/pecas.rs`.
- [ ] **Verificação do projeto** (`project/checks`), senão a peça nova dá avisos falsos.
- [ ] **Projetos antigos:** se mudarem os bornes de uma peça que já existe (como a `PVG1` e os `PG1` e `PG2`), sobe a versão da grelha em `files/grid_migration.rs`.
- [ ] **`CHANGELOG.md`** e a lista de ficheiros `Docs/normas/Pecas-Fluidos-Novo-Estilo.md`, se for de ar.

Para ver se os exemplos continuam a entrar certos (cerca de 20 a 45 segundos):

```bash
RUSTSIMU_CT=/mnt/Dados/Projetos/Downloads_Projetos/ct cargo test -p rustsimu-core --test ficheiros -- --ignored
```

Os lotes A e B podem mudar o retrato do programa de propósito, se os projetos de exemplo usarem a peça: ver as diferenças antes de tirar um novo.

## Decisões suas

A lógica digital e o GRAFCET ficaram decididos: voltam os dois, numa versão 0.0.x a seguir à 0.0.4A ([decisão 52](decisoes/52-o-que-entra-na-0-0-4a.md)). O resto da tabela são propostas.

| Decisão | O que proponho |
| :--- | :--- |
| Lógica digital de volta | Sim, já que a pediu, mas só o lote D. Escada, CLP e Arduino continuam de fora |
| GRAFCET | Deixar para depois do D: é o maior trabalho e só 29 exemplos o usam |
| Números das peças antigas (10000…) | Voltar a usá-los nas portas lógicas, para os `.cad` antigos ganharem vida; os bornes não são os mesmos dos `.ct`, por isso é preciso escolher uns |
| Circuito dentro do módulo lógico | Uma folha própria do projeto |
| Relatório de importação | Feito em 27/12/2026: uma peça que não simula aparece em «Apenas desenho» |
