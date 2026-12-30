# Inventário da edição distribuída

[Início](../SKILL.md) · [Guia](../HANDOUT.md) · [Oficina](oficina.md) · [Decisões](decisoes.md) · [Fontes](fontes.md)

Esta é uma fotografia dos ativos de trabalho. Consulte a versão mais recente do projeto antes de substituir qualquer arquivo. Os nomes abaixo pertencem às propriedades ou à interface. Os identificadores de via hidráulica e pneumática seguem a convenção específica da peça.

## Comparador elétrico

Abra [Alimentações, Fusíveis e Disjuntores](../assets/revisao-alimentacoes.html). A ordem dos bornes é a do vetor de propriedades, começando pelo índice 0. Em 3020 a proposta acrescenta três saídas. As duas últimas colunas explicam a mudança de desenho em cada posição. Um traço na última coluna indica que a geometria A é fixa.

46 peças, 139 desenhos, dos quais 71 propostas. Há 25 peças com mudança de geometria ou indicação gráfica no estado alternativo.

### Rede CA

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 3000 · Fase | L | Terminal de fase → Traço fino e círculo centrado na haste | — |
| 3001 · Neutro | N | Terminal de neutro → Mesmo perfil da fase, com identificação editável | — |
| 3003 · Fase + neutro | L · N | Dois terminais de rede → Hastes iguais e centros a 48 px | — |
| 3011 · Fase + neutro + PE | L · N · PE | Terra com duas barras → PE com três barras e contorno circular | — |
| 3004 · Trifásica | L1 · L2 · L3 | Três terminais de fase → Três terminais independentes e alinhados | — |
| 3005 · Trifásica + PE | L1 · L2 · L3 · PE | Haste de proteção sobre as barras → PE em círculo no eixo do quarto borne | — |
| 3006 · Trifásica + neutro | L1 · L2 · L3 · N | Fases e neutro com traço espesso → Quatro terminais com a mesma espessura | — |
| 3007 · Trifásica + neutro + PE | L1 · L2 · L3 · N · PE | Duas barras no terra de proteção → Fases, neutro e PE na mesma malha | — |

### Terra de proteção

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 3002 · Terra de proteção | PE | A haste atravessa as três barras → Terra de proteção inscrito no círculo | — |
| 3015 · Barra de proteção | PE | Três barras sem contorno → Barra de conexão e símbolo de proteção | — |

### Corrente contínua

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 3008 · Polo positivo | + | Polaridade acima do terminal → Polaridade da propriedade no centro do círculo | — |
| 3009 · Polo negativo | - | Polaridade acima do terminal → Polaridade da propriedade no centro do círculo | — |
| 3010 · Alimentação bipolar | + · - | Sinais desenhados sobre os terminais → Uma indicação editável por polo | — |
| 3019 · Bateria | + · - | Um par de placas → Dois pares de placas longas e curtas | — |

### Transformação e conversão

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 3012 · Transformador monofásico | 1 · 2 · 3 · 4 | Elipses atravessadas pelas ligações → Dois círculos sobrepostos, como no trifásico | — |
| 3017 · Transformador trifásico | 1U · 1V · 1W · 2U · 2V · 2W | Enrolamentos deslocados dos eixos → Três pares de círculos alinhados aos bornes | — |
| 3013 · Ponte retificadora | ~ · ~ · + · - | Bloco genérico de conversão → Losango e diodo identificam a ponte completa | — |
| 3014 · Fonte CA/CC monofásica | L · N · PE · + · - | Diagonal sem indicação da conversão → Senoide na entrada e marca de CC na saída | — |
| 3018 · Fonte CA/CC trifásica | L1 · L2 · L3 · PE · + · - | Bloco genérico com três fases e PE → Entrada trifásica e saída CC identificadas | — |
| 3016 · Diodo semicondutor | A · K | Triângulo e barra com o mesmo peso → Triângulo simétrico e barra de cátodo em destaque | — |

### Conexão

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 3020 · Tomada Schuko 2P+T | L · PE · N · L · PE · N | Três bornes superiores → Entrada em cima e saída embaixo | — |

### Fusíveis simples

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 5000 · Fusível 1P | 1 · 2 | Cartucho largo → Cartucho mais estreito, centrado no condutor | A abertura no centro indica a fusão |
| 5001 · Fusível 1P+N | 1 · N · 2 · N | Um cartucho na fase e outro no neutro → Fusível só na fase e neutro contínuo | Fase interrompida e neutro contínuo |
| 5002 · Fusível 2P | 1 · 3 · 2 · 4 | Dois polos de fase → Dois cartuchos alinhados, um por fase | Só o primeiro elo está interrompido |
| 5003 · Fusível 3P | 1 · 3 · 5 · 2 · 4 · 6 | Três cartuchos largos → Três fusíveis com o mesmo perfil do unipolar | Só o primeiro elo está interrompido |
| 5004 · Fusível 3P+N | 1 · 3 · 5 · N · 2 · 4 · 6 · N | Quatro cartuchos, inclusive no neutro → Três fusíveis nas fases e neutro contínuo | Primeira fase interrompida e neutro contínuo |

### Fusíveis seccionadores

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 5005 · Seccionador 1P | 1 · 2 | Lâmina sem marca de contato fixo → Contato fixo e cartucho no eixo da lâmina | Lâmina encostada no contato fixo |
| 5006 · Seccionador 1P+N | 1 · N · 2 · N | Cartucho nas duas lâminas → Neutro seccionado sem fusível, com comando comum | Dois contatos fechados e fusível só na fase |
| 5007 · Seccionador 2P | 1 · 3 · 2 · 4 | Traço contínuo entre as duas lâminas → Dois fusíveis e vínculo mecânico tracejado | Dois contatos fechados com comando comum |
| 5008 · Seccionador 3P | 1 · 3 · 5 · 2 · 4 · 6 | Traço contínuo sobre os cartuchos → Três lâminas com vínculo mecânico tracejado | Três contatos fechados com comando comum |
| 5009 · Seccionador 3P+N | 1 · 3 · 5 · N · 2 · 4 · 6 · N | Quatro cartuchos, inclusive no neutro → Três fusíveis e um contato de neutro sem cartucho | Quatro contatos fechados e fusíveis só nas fases |

### Disjuntores-motor

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 6000 · Disjuntor-motor 1P | 1 · 2 | Quadrado sobre a lâmina → Contato em cruz e indicação de sobrecorrente | Contato fechado e marca de disparo na lâmina |
| 6001 · Disjuntor-motor 1P+N | 1 · N · 2 · N | O tracejado cruza a marca da fase → Proteção na fase e manobra conjunta do neutro | Neutro fechado junto com a fase protegida |
| 6002 · Disjuntor-motor 2P | 1 · 3 · 2 · 4 | O tracejado passa pelos dois quadrados → Uma proteção por fase e vínculo mecânico separado | Dois polos fechados com proteções individuais |
| 6003 · Disjuntor-motor 3P | 1 · 3 · 5 · 2 · 4 · 6 | Marcas de disparo sobre o tracejado → Três fases protegidas com comando comum | Vínculo abaixo das três marcas de disparo |
| 6004 · Disjuntor-motor 4P | N · 1 · 3 · 5 · N · 2 · 4 · 6 | A marca de proteção está no neutro e falta na última fase → Neutro à esquerda e proteção nas três fases | Quatro contatos fechados e proteção só nas fases |

### Disjuntores termomagnéticos

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 6010 · Termomagnético 1P | 1 · 2 | Contato fixo sem marca de disjuntor → Contato em cruz e dois disparadores alinhados | Lâmina no eixo do contato fixo |
| 6011 · Termomagnético 1P+N | 1 · N · 2 · N | Fase e neutro com comando comum → Disparadores só na fase e neutro seccionado | Neutro fechado sem disparador próprio |
| 6008 · Termomagnético 2P | 1 · 3 · 2 · 4 | Dois polos com blocos de traço espesso → Proteção térmica e magnética nas duas fases | As duas fases mantêm proteção térmica e magnética |
| 6009 · Termomagnético 3P | 1 · 3 · 5 · 2 · 4 · 6 | Comando e disparadores com o mesmo peso de traço → Três polos e vínculo mecânico mais fino | Três contatos fechados e disparadores visíveis |
| 6012 · Termomagnético 3P+N | 1 · 3 · 5 · N · 2 · 4 · 6 · N | Bloco de proteção nas três fases → Três polos protegidos e neutro seccionado à direita | Quatro contatos fechados e três pares de disparadores |

### Diferenciais residuais

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 6005 · DR 1P+N | 1 · N · 2 · N | Toroide próximo às lâminas → Fase e neutro atravessam o mesmo toroide | Fase e neutro fechados pelo mesmo comando |
| 6006 · DR 3P+N | 1 · 3 · 5 · N · 2 · 4 · 6 · N | Quatro lâminas junto ao toroide → Um toroide envolve as três fases e o neutro | Quatro contatos fechados e um toroide comum |

### Sobrecarga

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 6007 · Relé térmico 3P | 1 · 3 · 5 · 2 · 4 · 6 | Três bimetais e um bloco lateral isolado → Três bimetais ligados ao indicador de disparo | O indicador sobe e os três caminhos de potência permanecem contínuos |

### Proteção contra surtos

| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |
|---|---|---|---|
| 6013 · DPS 1P+N | L · N · PE | Dois centelhadores ligados ao terra → Dois limitadores com derivação central para o terra | Descarga da fase para o terra de proteção |
| 6014 · DPS 3P+N | L1 · L2 · L3 · N · PE | Quatro centelhadores sobre uma barra comum → Quatro limitadores e junções na barra de terra | Descarga da primeira fase para o terra de proteção |

## Hidráulica, sensores e medição

Abra o [comparador de fluidos](../../../../Docs/Estilo-Valvulas-SVG/revisao-hidraulica-sensores.html). Os nomes dos arquivos são os do acervo editável. Veja os pares de cada família no índice abaixo.

| Código | Peça | Base do nome de arquivo |
|---|---|---|
| HTANQ | Reservatório | `hydraulic_reservoir` |
| HBOMB | Bomba de vazão constante | `hydraulic_pump` |
| HACUM | Acumulador de gás | `hydraulic_accumulator` |
| HLIMP | Limitadora de pressão | `hydraulic_pressure_relief` |
| HRETN | Válvula de retenção | `hydraulic_check_valve` |
| HREGB | Reguladora de vazão | `hydraulic_flow_control` |
| HREGU | Reguladora de vazão com retenção | `hydraulic_flow_control_check` |
| 152841 | Manômetro de ar | `air_pressure_gauge` |
| HMANO | Manômetro de óleo | `hydraulic_pressure_gauge` |
| PSW1 | Pressostato de ar | `air_pressure_switch` |
| HPRES | Pressostato de óleo | `hydraulic_pressure_switch` |
| 7576 | Vacuostato de ar NA | `air_vacuum_switch_no` |
| 7588 | Vacuostato de ar NF | `air_vacuum_switch_nc` |
| PEW | Conversor de pressão em sinal elétrico | `pressure_electric_converter` |

## Estudos anteriores

As três páginas preservam investigações e alternativas anteriores em invólucros locais. Consulte o histórico para entender tangência, folgas, articulações e estados. A versão atual dos SVGs da pasta seguinte e o catálogo têm prioridade para continuar o desenho. O contato auxiliar da [aula 7000](../assets/exercicio-7000/secao.json) está fora das páginas de produção.

### [Fontes de ar](../assets/estudos/revisao-fontes-ar.html)

- PRV · Unidade de conservação
- PPE1 · Fonte de ar
- PAV1 · Gerador de vácuo

### [Válvulas de ar](../assets/estudos/revisao-pneumatica.html)

- PVS1 · Válvula de alternância (OU)
- PVS2 · Escape rápido
- PVS3 · Válvula de duas pressões (E)
- PVS4 · Reguladora de vazão com retenção
- PVP1 · Reguladora de pressão
- PVG2 · Temporizador NF
- PVG3 · Temporizador NA

### [Motores e conjuntos](../assets/estudos/revisao-motores.html)

- 10509 · Motor pneumático reversível
- PAR2 · Motor pneumático
- HMOTO · Motor hidráulico
- 10508 · Atuador rotativo de 180°
- 10550 · Atuador linear elétrico (refeito em 2026-12-24 na secção Atuadores de `revisao-alimentacoes.html`, com quatro posições; desenho em `pneu/atuadores.rs`)
- 1000 · Trifásico
- 1001 · Trifásico de seis pontas
- 1002 · Monofásico
- 1003 · Dahlander
- 1004 · Rotor bobinado
- 1005 · Enrolamentos separados
- 1006 · CC de ímã permanente
- 1007 · CC com excitação independente
- 1008 · Monofásico de quatro fios
- 1009 · Freio eletromagnético
- 1010 · Ligação Steinmetz
- 1011 · Passo unipolar
- 1012 · Passo bipolar
- 10500 · Retorno por mola
- 10501 · Avanço por mola
- 10502 · Dupla ação
- 10503 · Sem haste
- 10504 · Magnético
- 10505 · Haste dupla
- 10506 · Garra
- HCILD · Dupla ação
- HCILS · Simples ação

## SVGs editáveis

Os links abrem os arquivos originais. A coluna de repouso identifica o sufixo do arquivo. Um desenho único pode representar o centro, uma folha de referência ou uma geometria sem par. Em válvulas lógicas, a direção de passagem é mais informativa que a palavra repouso.

76 arquivos, 32 pares com sufixos rest e act.

### Diretório principal

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `actuators` | — | — | [abrir](../../../../crates/rustsimu-core/desenhos/actuators.svg) |

### atuadores-eletrovalvula

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `double_acting_cylinder_valve` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/double_acting_cylinder_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/double_acting_cylinder_valve_act.svg) | — |
| `double_rod_cylinder` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/double_rod_cylinder_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/double_rod_cylinder_act.svg) | — |
| `gripper` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/gripper_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/gripper_act.svg) | — |
| `magnetic_cylinder` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/magnetic_cylinder_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/magnetic_cylinder_act.svg) | — |
| `reversible_air_motor` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/reversible_air_motor_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/reversible_air_motor_act.svg) | — |
| `rodless_cylinder` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/rodless_cylinder_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/rodless_cylinder_act.svg) | — |
| `rotary_actuator` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/rotary_actuator_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/rotary_actuator_act.svg) | — |
| `single_acting_cylinder_spring_extend` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/single_acting_cylinder_spring_extend_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/single_acting_cylinder_spring_extend_act.svg) | — |
| `single_acting_cylinder_spring_return` | [rest](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/single_acting_cylinder_spring_return_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/atuadores-eletrovalvula/single_acting_cylinder_spring_return_act.svg) | — |

### cilindros-motores

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `air_motor` | [rest](../../../../crates/rustsimu-core/desenhos/cilindros-motores/air_motor_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/cilindros-motores/air_motor_act.svg) | — |
| `hydraulic_cylinder_double` | [rest](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_cylinder_double_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_cylinder_double_act.svg) | — |
| `hydraulic_cylinder_single` | [rest](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_cylinder_single_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_cylinder_single_act.svg) | — |
| `hydraulic_motor` | [rest](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_motor_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/cilindros-motores/hydraulic_motor_act.svg) | — |

### fontes-ar

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `air_service_unit` | [rest](../../../../crates/rustsimu-core/desenhos/fontes-ar/air_service_unit_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/fontes-ar/air_service_unit_act.svg) | — |
| `compressed_air_source` | — | — | [abrir](../../../../crates/rustsimu-core/desenhos/fontes-ar/compressed_air_source.svg) |
| `vacuum_generator` | [rest](../../../../crates/rustsimu-core/desenhos/vacuo-blocos-ar/vacuum_generator_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/vacuo-blocos-ar/vacuum_generator_act.svg) | — |
| `vacuum_suction_cup` | [rest](../../../../crates/rustsimu-core/desenhos/fontes-ar/vacuum_suction_cup_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/fontes-ar/vacuum_suction_cup_act.svg) | — |
| `vacuum_suction_cup_simple` | [rest](../../../../crates/rustsimu-core/desenhos/vacuo-blocos-ar/vacuum_suction_cup_simple_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/vacuo-blocos-ar/vacuum_suction_cup_simple_act.svg) | — |

### hidraulica

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `hydraulic_accumulator` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_accumulator_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_accumulator_act.svg) | — |
| `hydraulic_check_valve` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_check_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_check_valve_act.svg) | — |
| `hydraulic_flow_control_check` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_flow_control_check_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_flow_control_check_act.svg) | — |
| `hydraulic_flow_control` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_flow_control_rest.svg) | — | — |
| `hydraulic_pressure_relief` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_pressure_relief_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_pressure_relief_act.svg) | — |
| `hydraulic_pump` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_pump_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_pump_act.svg) | — |
| `hydraulic_reservoir` | [rest](../../../../crates/rustsimu-core/desenhos/hidraulica/hydraulic_reservoir_rest.svg) | — | — |

### Diretório principal

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `hydraulic_valve_4-3_solenoid_center` | — | — | [abrir](../../../../crates/rustsimu-core/desenhos/hydraulic_valve_4-3_solenoid_center.svg) |

### outras-valvulas-ar

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `throttle_check_valve` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/throttle_check_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/throttle_check_valve_act.svg) | — |
| `pressure_regulator_2way` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/pressure_regulator_2way_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/pressure_regulator_2way_act.svg) | — |
| `quick_exhaust_valve` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/quick_exhaust_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/quick_exhaust_valve_act.svg) | — |
| `shuttle_valve` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/shuttle_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/shuttle_valve_act.svg) | — |
| `time_delay_nc` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/time_delay_nc_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/time_delay_nc_act.svg) | — |
| `time_delay_no` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/time_delay_no_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/time_delay_no_act.svg) | — |
| `two_pressure_valve` | [rest](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/two_pressure_valve_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/outras-valvulas-ar/two_pressure_valve_left.svg) | — |

### sensores-medicao

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `air_pressure_gauge` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_pressure_gauge_rest.svg) | — | — |
| `air_pressure_switch` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_pressure_switch_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_pressure_switch_act.svg) | — |
| `air_vacuum_switch_nc` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_vacuum_switch_nc_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_vacuum_switch_nc_act.svg) | — |
| `air_vacuum_switch_no` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_vacuum_switch_no_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_vacuum_switch_no_act.svg) | — |
| `hydraulic_pressure_gauge` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/hydraulic_pressure_gauge_rest.svg) | — | — |
| `hydraulic_pressure_switch` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/hydraulic_pressure_switch_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/sensores-medicao/hydraulic_pressure_switch_act.svg) | — |
| `pressure_electric_converter` | [rest](../../../../crates/rustsimu-core/desenhos/sensores-medicao/pressure_electric_converter_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/sensores-medicao/pressure_electric_converter_act.svg) | — |

### Diretório principal

| Nome-base | Repouso | Atuado | Único ou centro |
|---|---|---|---|
| `valve_3-2_push-button` | [rest](../../../../crates/rustsimu-core/desenhos/valve_3-2_push-button_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/valve_3-2_push-button_act.svg) | — |
| `valve_5-2_solenoid` | [rest](../../../../crates/rustsimu-core/desenhos/valve_5-2_solenoid_rest.svg) | [act](../../../../crates/rustsimu-core/desenhos/valve_5-2_solenoid_act.svg) | — |
| `valve_5-3_solenoid_center` | — | — | [abrir](../../../../crates/rustsimu-core/desenhos/valve_5-3_solenoid_center.svg) |

## Circuitos históricos e continuidade

Use cópias de [gerador de vácuo](../assets/circuitos/gerador-vacuo.toml), [ventosa integrada](../assets/circuitos/ventosa-10507.toml), [motor reversível](../assets/circuitos/motor-pneumatico-10509.toml) e [motores simples](../assets/circuitos/motores-par2-hmoto.toml) para recuperar a intenção de ensaio. As versões antigas de 10507 e 10509 podem anteceder a pinagem atual. Reconstrua as conexões conforme o catálogo e confira os testes de referência antes de avaliar o resultado. Esses arquivos não constituem prova de regressão na versão atual.

Para atualizar este índice depois de rever os arquivos do pacote, gere uma cópia com `python3 scripts/inventario.py > inventario-novo.md`, compare os totais e substitua somente o conteúdo de `references/inventario.md` após revisar as diferenças. Os caminhos relativos são calculados para a pasta references.

