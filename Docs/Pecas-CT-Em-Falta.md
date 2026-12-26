# Peças dos `.ct` que faltam: desenho e simulação

Lista de 25/12/2026, feita a passar os 275 exemplos do FluidSIM pelo nosso importador e a ensaiar na simulação as peças que ele traz. Serve de guia a quem as for fazer, com a skill `rustsimu-html-svg`.

Um exemplo está **completo** quando todas as peças dele chegam à folha e entram na simulação. Não quer dizer que o circuito já foi comparado passo a passo com o original.

## Resumo

| Lote | O que é | Tipos | Peças nos exemplos | Exemplos | Completos depois |
| :--- | :--- | ---: | ---: | ---: | ---: |
| | Hoje | | | | 78 |
| **A** | Já temos peça: falta ligá-la ou corrigi-la. Quase sem desenho | 12 | 158 | 98 | 126 |
| **B** | Ar: temporizador, contador, sequência, estrangulador, depósito | 10 | 82 | 48 | 154 |
| **C** | Sinais analógicos e válvula proporcional | 10 | 145 | 29 | 183 |
| **D** | Lógica digital e módulo lógico | 23 | 1570 | 65 | 246 |
| **E** | GRAFCET | 2 | 364 | 29 | 275 |
| **F** | Listas, diagramas e ligações ao exterior (não são peças do circuito) | 6 | 149 | 118 | |

A última coluna soma os lotes pela ordem da tabela e não conta o F, que não muda o funcionamento do circuito. O lote A é o que pede menos trabalho e completa logo 48 exemplos; o que mais completa é o D, com 63.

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

Os sete primeiros **chegam à folha mas não funcionam**, e o relatório de importação conta-os como convertidos. Confirmei-o com circuitos de ensaio, e com os mesmos circuitos vi que as peças propostas em troca (7500, 7506, 7512, 7550 e 7003) funcionam.

| Código | Peças / exemplos | O que se passa | O que fazer | Ensaio |
| :--- | :--- | :--- | :--- | :--- |
| `PPE2` unidade de conservação simples | 44 / 44 | Não entra no cálculo do ar. Tem sempre tubo dos dois lados, e **o ar não passa dela para o circuito** | Passar o ar da via 1 para a 2, até à pressão `P_SOLL` (5; 6; 0; 3 bar). O desenho ainda é o antigo: fazer um simplificado, a par do da `PRV` | `TP111/TP111_01.ct` |
| `PVP1` regulador de pressão | 11 / 9 | É tratado como um compressor na via 1: dá ar sem alimentação, e o ar não passa de 1 para 2. **Está na nossa biblioteca**, por isso o defeito também existe fora da importação | Igual ao anterior: 1 é a entrada, 2 a saída regulada a `P_SOLL` (5; 5,5; 3,5 bar). Rever também a `PRV`, que dá ar na via 2 sem ter compressor | `TP101_17.ct` |
| `E_B001` sensor magnético | 76 / 37 | Fica com um desenho sem simulação. Tem três fios, e o nosso conceito só lhe dá dois nomes de borne (13 e 14) | Trazer como a peça 7512 (`+`, `-`, `Q`), que já comuta pelo cilindro com a mesma etiqueta | `Grafcet/TP201_09.ct` |
| `E_B002` sensor indutivo | 2 / 2 | O mesmo | Trazer como 7500 | `TP202/TP202_06.ct` |
| `E_B003` sensor capacitivo | 2 / 2 | O mesmo | Trazer como 7506 | `TP202/TP202_06.ct` |
| `E_B008` sensor ótico | 3 / 3 | O mesmo | Trazer como 7550 | `TP202/TP202_02.ct` |
| `E_S003` contacto comutador | 8 / 5 | Não comuta com a bobina da mesma etiqueta | Trazer como 7003 (11, 12, 14) | `TP111/TP111_04.ct` |
| `WV_4` válvula de 4 vias | 5 / 5 | Fica de fora | Já se sabe ler: `files/ct/valvulas.rs` traduz `WV_4` para a válvula configurável. Falta aceitar o código em `classe_de_objeto` | `TP101_TB/B_4_20.ct` |
| `WV_2` válvula de 2 vias | 2 / 2 | Fica de fora | O mesmo | `Grafcet/Grafcet18.ct` |
| `PVWM_DXF` 3/2 de apalpador | 3 / 3 | Fica de fora | As propriedades e as portas são as de uma `WV_3`: ler como tal | `TP102/TP102_03.ct` |
| `CylDPZPA` cilindro de êmbolo duplo | 1 / 1 | Fica de fora | Trazer como `PAL2`. Um desenho próprio, com as duas hastes, pode vir depois | `demo_02.ct` |
| `CylDGPPPVAB` atuador linear | 1 / 1 | Fica de fora | Trazer como `PAL2`, com a posição inicial (`S_RESET` 225 de um curso `HUB` 450). O desenho sem haste já existe na peça 10503 | `TP111/TP111_02.ct` |

**Dados que a importação deixa cair em peças que já funcionam.** Não falta desenhar nada, mas o circuito fica com outros tempos e velocidades:

| Código | Dado | Hoje |
| :--- | :--- | :--- |
| `PVS4` reguladora de caudal | `LEVEL`, a abertura em % (50; 20; 30; 0…) | Fica com a abertura inicial em todas (300 / 133) |
| `PVG2`, `PVG3` temporizadores | `LEVEL` (5; 3; 1,7; 9,3…), a abertura do estrangulador que faz o tempo, com o volume `VOL` (0,01 l) | Demoram sempre 0,5 s, também os da nossa biblioteca (13 / 10 e 3 / 3) |
| `E_K008` relé temporizado | `DELAY_TIME` (30) | Não se lê |
| `E_P010` contador | `N` (10) | Não se lê |

## B. Ar

O cálculo está em `crates/fluidos/src/motor.rs` e na pasta `motor/`, um `Dispositivo` por peça.

| Código | Peças / exemplos | Bornes (u) | Dados | O que faz | Desenho e simulação | Ensaio |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `TimerClosedP` temporizador 3/2 | 3 / 3 | 1 em (0, 0), 2 em (0, -18), 3 em (6, -3). 1 entrada, 2 saída, 3 escape (?) | `DELAY_TIME` 10; 4,5 | Com pressão na entrada, conta o tempo e só depois abre 1→2. O sinal vem de dentro, da própria via 1 (?) | Desenho novo, a partir de `time_delay_nc`. O `Temporizador` já existe: o sinal passa a ser a via 1 e o atraso vem do ficheiro | `TP101_17.ct` |
| `DV_P1` estrangulador | 4 / 4 | 1 em (0, 0), 2 em (21, 0) | `LEVEL` 5; 100; 50 % | Trava o ar nos dois sentidos | Desenho novo: é a `PVS4` sem a retenção. O `Estrangulamento` já existe, com `retorno_livre: false` | `TP111/TP111_06.ct` |
| `CheckValvePilotOperatedP` retenção pilotada | 4 / 2 | 1 em (0, 0), 2 em (0, 18), 3 em (12, 18). 3 é a pilotagem | `M` 5, a relação de áreas (?) | Livre de 2 para 1; de 1 para 2 só com pressão em 3 (?) | Desenho novo. Na simulação é uma `Retencao` que a pilotagem abre | `TP202/TP202_11b.ct` |
| `AccPneu2` depósito de ar | 21 / 15 | 1 em (0, 0), 2 em (33, 0) | `VOL` 0,4 l | Enche e esvazia: a pressão sobe e desce devagar | Desenho novo. O cálculo do ar ainda não tem volumes: é a maior peça deste lote | `TP111/TP111_09.ct` |
| `PressureSwitchE` pressostato eletrónico | 5 / 5 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 a saída | `label` 1B3 | A saída liga quando o pressostato de ar (`PSW1`) com a mesma etiqueta tem pressão | Desenho novo, no estilo dos detetores de três fios. A simulação já está: um detetor comuta com o pressostato da mesma etiqueta (ensaiado com a 7500) | `TP201/TP201_10.ct` |
| `PVG1` válvula de sequência | 11 / 11 | 1 em (0, 0), 2 em (-42, 57), 3 em (0, 57) | `P_SOLL` 4; 4,5; 3,8; 2,9… bar | Abre quando a pilotagem chega à pressão regulada | Chega com desenho antigo e sem simulação. Refazer no estilo novo, com os bornes nas distâncias do ficheiro | `TP101_TB/B_5_19.CT` |
| `PG1` módulo de passo A | 22 / 8 | 1 em (0, 0), 2 em (-81, 54), 3 em (33, 54), 4 em (-81, 78), 5 em (33, 78), 6 em (-81, 87), 7 em (33, 87), 8 em (-81, 96), 9 em (33, 96), 10 em (-72, 108). 1 é A, 2 e 3 são Yn e Yn+1, 4 e 5 são P, 6 e 7 são Zn e Zn+1, 8 e 9 são L, 10 é X (?) | `POS_RESET` BLOCKED | Um passo da sequência: Y liga-o, dá ar em A, espera por X, passa ao seguinte e apaga o anterior por Z. L apaga todos | Chega com desenho antigo e sem simulação | `TP102/TP102_04.ct` |
| `PG2` módulo de passo B | 8 / 8 | Os mesmos do `PG1` | `POS_RESET` OPEN | O último passo: em repouso está ligado, e L liga-o em vez de o apagar (?) | O mesmo. Fazer os dois juntos | `TP102/TP102_04.ct` |
| `PAZ1` contador pneumático | 3 / 3 | 1 em (0, 0), 2 em (42, 6), 3 em (27, -6), 4 em (27, 12) | `N` 4; 3 | Conta impulsos de ar e dá saída ao chegar a `N`; tem uma via para voltar a zero | Chega com desenho antigo e sem simulação | `TP102/TP102_02.ct` |
| `QuickStepper` sequenciador de 12 passos | 1 / 1 | 28: em cima A1 a A12, em baixo X1 a X12, à esquerda P, MAN/P, AUTO e L. Entre A vizinhos há 12 u | | Doze módulos de passo numa só caixa | Deixar para o fim: só há um exemplo | `demo_02.ct` |

Os `PG1` e `PG2` encostam uns aos outros: as vias da direita de um ligam às da esquerda do seguinte.

## C. Sinais analógicos e proporcionais

**Falta uma base comum.** A simulação elétrica só sabe que potencial há num fio (`Potential` em `model/mod.rs`: fase, neutro, +, −). Estas peças trocam tensões com valor, de −10 a 10 V. O primeiro passo é dar a um fio um valor em volts, sem mudar o que já existe; depois as peças são pequenas.

| Código | Peças / exemplos | Bornes (u) | Dados | O que faz | Desenho | Ensaio |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `Generator` gerador de sinal | 21 / 21 | 1, só a saída. O nosso desenho tem mais um, a referência | `FUNCTION` 0; 3; 2; 4. `FREQ` 0,1; 0,5; 1; 2… `AMP` 1; 5; 2; 10… `YOFFSET` 3; 5; 0; -10… `PROFILE` | Dá uma tensão constante ou uma onda. Falta saber que onda é cada número de `FUNCTION` | Já feito | `TP111/TP111_18.ct` |
| `VMeter` voltímetro | 20 / 16 | 1 em (0, 0), 2 em (0, 15) | | Mostra a tensão entre os dois bornes | Já feito, falta mostrar o valor | `TP111/TP111_18.ct` |
| `PressSenseProp` sensor de pressão, lado do ar | 19 / 19 | 1 | `PMIN` 0, `PMAX` 10 bar. `label` | Mede a pressão e passa-a ao `ESenseProp` com a mesma etiqueta | Novo | `TP111/TP111_01.ct` |
| `ESenseProp` sensor de pressão, lado elétrico | 19 / 19 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 o sinal | `label` | Dá na saída uma tensão proporcional à pressão | Novo | `TP111/TP111_01.ct` |
| `Comparator` comparador | 9 / 6 | 1 em (0, 0), 2 em (0, 24), 3 em (-24, 12). 1 é +24 V, 2 é 0 V, 3 a entrada do sinal | `VS` 3; 4; 3,5; 2,2 V. `HYST` 0; 1; 0,4 V. `label` | Acima de `VS` atua os contactos com a mesma etiqueta, como uma bobina. `HYST` evita que fique a tremer | Novo | `TP111/TP111_02.ct` |
| `VSolProp` solenoide proporcional | 16 / 16 | 1 em (0, 0), 2 em (0, 18), 3 em (-12, 9). 1 é +24 V, 2 é 0 V, 3 a entrada do sinal | `label` | Comanda a `PropValve` com a mesma etiqueta | Novo | `TP111/TP111_17.ct` |
| `PropValve` válvula proporcional 5/3 | 16 / 16 | 1 em (0, 0), 2 em (12, 0), 3 em (0, 24), 4 em (6, 24), 5 em (12, 24). As três de baixo são 5, 1 e 3 | `NN_FLOW` 773 l/min. `PPOS_RESET` 0. A etiqueta do solenoide está na porta 6, que não é uma via | O carretel fica onde a tensão o põe: ao centro com 5 V, todo para um lado com 0 V e para o outro com 10 V (?) | Novo, com as partes de `pecas_valvula.rs`. O carretel já desliza no desenho; falta o cálculo com passagem parcial | `TP111/TP111_17.ct` |
| `DispEncProp` potenciómetro linear | 6 / 6 | 1 em (0, 0), 2 em (0, 24), 3 em (15, 12). 1 é +24 V, 2 é 0 V, 3 o sinal | `POT_MIN` 0, `POT_MAX` 10 V. `label` | Tensão proporcional à posição do cilindro com a mesma etiqueta | Novo | `TP111/TP111_17.ct` |
| `LoopController` controlador de estado | 6 / 6 | 1 em (0, 0), 2 em (0, 18), 3 em (-15, 6), 4 em (-15, 12), 5 em (15, 9). 1 é +24 V, 2 é 0 V, 3 é `w`, 4 é `x`, 5 é `y` | `K1`, `K2`, `K3`, `KG`, `KO`, `OUTPUT_MODE` | Compara o valor pedido `w` com o medido `x` e dá `y` | Já feito | `TP111/TP111_18.ct` |
| `LoopControllerPID` controlador PID | 13 / 13 | Os mesmos | `KP`, `KI`, `KD`, `KO`, `OUTPUT_MODE` | O mesmo, com os termos P, I e D | Já feito | `TP111/TP111_08.ct` |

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
| `PART_LIST` | 75 / 75 | Lista de peças na folha | Trazer como a nossa tabela de peças (`sheet/parts_table.rs`) |
| `DIAGRAM` | 51 / 51 | Gráfico de curso e estado ao longo do tempo | Esperar pelo diagrama de tempos, que está nas ideias do plano |
| `DXF` | 16 / 16 | Desenho livre, linhas e textos | Trazer como linhas e textos da folha |
| `TERM_DIAG` | 1 / 1 | Tabela de bornes | Já temos relatórios de bornes: só avisar |
| `DDEInput`, `DDEOutput` | 3 / 3 e 3 / 3 | Ligação a um equipamento real ou a outro programa | Deixar de fora a ligação. Se fizer falta, trazer como régua de 8 bornes |
| `group` | 484 / 114 | Só diz que várias peças estão agrupadas | Nada a fazer, mas devia deixar de aparecer no relatório como «de fora» |

## O que fazer em cada peça

- [ ] **Desenho** em repouso e acionado, no estilo da família, aprovado no comparador. Uma peça de ar mostra todas as vias; o nome de um borne elétrico nunca vai no desenho.
- [ ] **Catálogo.** Elétrica: definição em `symbols/` e entrada em `simbolos/IEC/biblioteca.toml`. De ar: SVG em `desenhos/`, conceito, `symbols/pneu/palette.rs` e o grupo em `library::fluid_group`.
- [ ] **Nome nas quatro línguas**, em `text/i18n/catalog.rs`. Nunca o nome de outro programa.
- [ ] **Simulação**, com um teste do que a peça faz e do que não deve fazer.
- [ ] **Importação:** o código em `crates/ct-parser/src/dicionario/`, a peça e os dados em `files/ct/pecas.rs`.
- [ ] **Verificação do projeto** (`project/checks`), senão a peça nova dá avisos falsos.
- [ ] **Projetos antigos:** se mudarem os bornes de uma peça que já existe (`PPE2`, `PVG1`, `PG1`, `PG2`, `PAZ1`), sobe a versão da grelha em `files/grid_migration.rs`.
- [ ] **`CHANGELOG.md`** e a lista de ficheiros `Docs/normas/Pecas-Fluidos-Novo-Estilo.md`, se for de ar.

Para ver se os exemplos continuam a entrar certos (cerca de 20 a 45 segundos):

```bash
RUSTSIMU_CT=/mnt/Dados/Projetos/Downloads_Projetos/ct cargo test -p rustsimu-core --test ficheiros -- --ignored
```

Os lotes A e B podem mudar o retrato do programa de propósito, se os projetos de exemplo usarem a peça: ver as diferenças antes de tirar um novo.

## Decisões suas

| Decisão | O que proponho |
| :--- | :--- |
| Lógica digital de volta | Sim, já que a pediu, mas só o lote D. Escada, CLP e Arduino continuam de fora |
| GRAFCET | Deixar para depois do D: é o maior trabalho e só 29 exemplos o usam |
| Números das peças antigas (10000…) | Voltar a usá-los nas portas lógicas, para os `.cad` antigos ganharem vida; os bornes não são os mesmos dos `.ct`, por isso é preciso escolher uns |
| Circuito dentro do módulo lógico | Uma folha própria do projeto |
| Relatório de importação | Deixar de contar como convertida uma peça que não simula. Pequeno, e vai bem com o lote A |
