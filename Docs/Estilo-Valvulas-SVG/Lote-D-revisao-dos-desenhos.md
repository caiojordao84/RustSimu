# Lote D: a revisão dos desenhos e do modelo

30/12/2026. Completa os [critérios do lote](Lote-D-criterios.md), que mandam.

## Os desenhos

O [comparador](revisao-lote-d.html) cobre as 179 peças, todas na grelha e com os bornes fixos entre estados. Em 116, o desenho é o que já está no programa. As outras 63 são novas ou mudadas.

**A corrigir nas outras famílias, antes de pedir aprovação:**

- **FS324:** o nome tem uma marca, e o desenho tem texto (`RESET`, `K1 K2`).
- **FS592:** o contacto não tem o traço dos outros.
- **FS319 e FS326 a FS331:** os contactos fechados em cada posição são só ilustrativos. Precisam da tabela verdadeira.
- **FS490 e FS493:** o desenho é o mesmo e a função também. Podem ser uma só peça.

### Máquinas (24 peças): aprovadas em 30/12/2026

Os bornes foram conferidos nas páginas públicas das fichas. O que mudou em relação à primeira proposta:

- **Encaixe do veio:** um círculo vazio na ponta, sempre na grelha e à esquerda; na bancada (FS350) sai pela direita, de frente para o motor. Não é um borne elétrico e nunca recebe um condutor.
- **FS336 e FS337:** a FS336 tem os dois condensadores dentro (a ficha ajusta ambos) e só dois bornes. A FS337 é a mesma máquina aberta: enrolamentos, condensadores e chave centrífuga com bornes próprios.
- **FS337, FS339, FS343 e FS345:** o que lhes faltava para a bancada é o termóstato dos enrolamentos, com dois bornes (`1TB1` e `1TB2`), que ligam aos da FS351.
- **FS341 e FS338:** os mesmos bornes e a mesma função. Uma só peça. O mesmo para a FS417 e a FS346.
- **FS344, FS345, FS347, FS348 e FS349:** o campo é a bobina aprovada no lote C. A FS347 é a peça 1007, que hoje tem uma caixa.
- **FS351:** L1, L2 e L3 passam para U, V e W; o PE atravessa.
- **FS352:** o díodo aponta para B+. Os bornes são B+, B−, 15 e L; o `D+` da primeira proposta não existe na ficha.
- **FS354 e FS355:** ganham o `53e`, com o contacto comutador que trava o motor na posição de parque.
- **FS346, FS347 e FS417:** o corpo desce 8 px para o veio cair na grelha. Os bornes não se mexem.

**Ao integrar:**

- O leitor tem de guardar o encaixe do veio (`class="eixo"`), que hoje lê como um círculo qualquer.
- `with_turned_arrow` roda todos os arcos e triângulos em torno do círculo mais pequeno. Com bobinas, díodos e encaixes no desenho, tem de rodar só a seta que está dentro do corpo do motor.
- Os motores próprios sem ficha (1002 a 1005, 1008 e 1010 a 1012) ainda não têm encaixe do veio; vê-se com a família deles.

## O modelo dos motores

- **Um veio** com velocidade, inércia e carga, ligado à rede nos dois sentidos (D01 a D20).
- **Trifásicos, duas contas com as mesmas constantes.** Na folha, o esquema equivalente com o escorregamento de cada instante. No tempo, o modelo dinâmico, para o pico do primeiro ciclo e a comparação com o Modelica que os critérios pedem.
- **As constantes saem da chapa.** Para os valores de origem da FS338 há solução: R1 = 77,8 Ω, X1 = X2 = 22,9 Ω, Xm = 334,9 Ω e R2 = 32,9 Ω por fase, em estrela. Com R2 fixa, o arranque dá 1,22 vezes o binário nominal e a ficha pede 1,35: a resistência do rotor tem de aumentar com o escorregamento.
- **A inércia do motor não vem nas fichas** (só a da bancada, FS350). É um ajuste nosso.

## Valores das fichas, para juntar às provas

| Ficha | Montagem | Esperado |
|---|---|---|
| FS346 | Carga nominal de 1,432 N·m | 2000 rpm e 1,80 A |
| FS346 | Sem carga; veio preso | 2200 rpm e 0,275 A; 17,0 A |
| FS338 | Carga nominal de 1,768 N·m | 1350 rpm, 0,77 A, cos φ 0,78 e 416 W |
| FS338 | Arranque; binário máximo | 2,39 N·m; 2,79 N·m |
| FS320 | 4 A de origem, com 8 A | Dispara aos 30 s, como diz o ajuste |
| FS479 | 550 Ω a 24 V | 43,6 mA |
| FS480 | Tensões de atração e de queda | 16,8 V e 7,2 V |
| FS488 | 230 V, 15 VA, cos φ 0,35 | 65,2 mA e 5,25 W |
| FS419 | 12 V, 125 mA e 2,5 ms | 79 mA aos 2,5 ms |

## Os 179 lugares e as peças

A página dos critérios deixou M01 a P77 por identificar. São estes, pela ordem do comparador.

| Lugar | Peça | Nome |
|---|---|---|
| M01 | FS336 | Motor com capacitores de partida e trabalho |
| M02 | FS337 | Motor com capacitores, bornes separados |
| M03 | FS338 | Motor assíncrono trifásico |
| M04 | FS339 | Motor assíncrono com bancada |
| M05 | FS340 | Motor de seis terminais |
| M06 | FS341 | Motor assíncrono com bancada · variante |
| M07 | FS342 | Motor síncrono com excitação CC |
| M08 | FS343 | Motor síncrono com bancada |
| M09 | FS344 | Motor universal |
| M10 | FS345 | Motor universal de campo separado |
| M11 | FS346 | Motor CC de ímã permanente |
| M12 | FS347 | Motor CC de excitação independente |
| M13 | FS348 | Motor CC série |
| M14 | FS349 | Motor CC em derivação |
| M15 | FS350 | Bancada de ensaio mecânico |
| M16 | FS351 | Bancada de ensaio elétrico |
| M17 | FS352 | Alternador automotivo |
| M18 | FS353 | Motor de partida com relé de engate |
| M19 | FS354 | Limpador de uma velocidade |
| M20 | FS355 | Limpador de duas velocidades |
| M21 | FS417 | Motor de corrente contínua |
| M22 | FS418 | Solenoide linear |
| M23 | FS419 | Injetor eletromagnético |
| M24 | FS584 | Ligação mecânica |
| R01 | FS318 | Chave seccionadora de quatro polos |
| R02 | FS319 | Chave rotativa de cinco polos |
| R03 | FS320 | Disjuntor unipolar |
| R04 | FS321 | Disjuntor trifásico |
| R05 | FS322 | Disjuntor-motor trifásico |
| R06 | FS323 | Relé térmico de proteção do motor |
| R07 | FS324 | Relé de segurança |
| R08 | FS325 | Dispositivo diferencial residual |
| R09 | FS326 | Chave configurável |
| R10 | FS440 | Contato NF |
| R11 | FS441 | Contato NA |
| R12 | FS442 | Contato comutador |
| R13 | FS443 | Três contatos NA solidários |
| R14 | FS444 | Contato NF · retardo na ligação |
| R15 | FS445 | Contato NA · retardo na ligação |
| R16 | FS446 | Contato comutador · retardo na ligação |
| R17 | FS447 | Contato NF · retardo na desligamento |
| R18 | FS448 | Contato NA · retardo na desligamento |
| R19 | FS449 | Contato comutador · retardo na desligamento |
| R20 | FS450 | Fim de curso NF |
| R21 | FS451 | Fim de curso com rolete NF |
| R22 | FS452 | Reed passivo NF |
| R23 | FS453 | Fim de curso NA |
| R24 | FS454 | Fim de curso com rolete NA |
| R25 | FS455 | Reed passivo NA |
| R26 | FS456 | Fim de curso comutador |
| R27 | FS457 | Fim de curso com rolete comutador |
| R28 | FS458 | Reed passivo comutador |
| R29 | FS459 | Pulsador NF |
| R30 | FS460 | Pulsador NA |
| R31 | FS461 | Pulsador comutador |
| R32 | FS462 | Interruptor com retenção NF |
| R33 | FS463 | Interruptor com retenção NA |
| R34 | FS464 | Comutador com retenção |
| R35 | FS465 | Cogumelo com trava NA |
| R36 | FS466 | Cogumelo com trava NF |
| R37 | FS467 | Interruptor de cruzamento |
| R38 | FS468 | Interruptor duplo com entrada comum |
| R39 | FS469 | Conversor pneumático-elétrico |
| R40 | FS470 | Pressostato NF |
| R41 | FS471 | Pressostato NA |
| R42 | FS472 | Pressostato comutador |
| R43 | FS473 | Sensor de pressão pneumático |
| R44 | FS474 | Sensor de pressão hidráulico |
| R45 | FS475 | Sensor de proximidade magnético |
| R46 | FS476 | Sensor de proximidade indutivo |
| R47 | FS477 | Sensor de proximidade capacitivo |
| R48 | FS478 | Sensor fotoelétrico |
| R49 | FS479 | Relé eletromagnético |
| R50 | FS480 | Relé com limiares de atração e queda |
| R51 | FS481 | Relé com retardo na energização |
| R52 | FS482 | Relé com retardo na desenergização |
| R53 | FS483 | Relé contador |
| R54 | FS484 | Limitador de corrente de partida |
| R55 | FS485 | Relé com contato NA |
| R56 | FS486 | Relé com contato NF |
| R57 | FS487 | Relé com contato comutador |
| R58 | FS488 | Bobina de relé CA |
| R59 | FS489 | Relé CA com retardo na energização |
| R60 | FS490 | Relé CA com retardo na desenergização |
| R61 | FS491 | Relé intermitente |
| R62 | FS493 | Relé de desligamento temporizado CA |
| R63 | FS494 | Relé de impulso CA |
| R64 | FS585 | Bobina de eletroválvula |
| R65 | FS592 | Interruptor acionado por came |
| A01 | FS314 | Medidor de massa de ar por filme quente |
| A02 | FS315 | Sensor de detonação |
| A03 | FS316 | Sensor indutivo de rotação |
| A04 | FS327 | Chave de ignição e partida |
| A05 | FS328 | Comando de iluminação |
| A06 | FS329 | Chave de neblina |
| A07 | FS330 | Pisca-alerta |
| A08 | FS331 | Comando do limpador |
| A09 | FS332 | Interruptor térmico |
| A10 | FS333 | Interruptor térmico de dois estágios |
| A11 | FS334 | Pressostato automotivo |
| A12 | FS335 | Módulo de comando PWM |
| A13 | FS492 | Relé de intervalo do limpador |
| P01 | RS1002 | Motor Monofásico |
| P02 | RS1003 | Motor Trifásico Dahlander (2 Velocidades) |
| P03 | RS1004 | Motor Trifásico de Rotor Bobinado (Anéis) |
| P04 | RS1005 | Motor 2 Velocidades (Enrolamentos Separados) |
| P05 | RS1008 | Motor Monofásico 4 Fios (U1-U2 / Z1-Z2) |
| P06 | RS1009 | Freio Eletromagnético de Motor |
| P07 | RS1010 | Motor Trifásico Ligação Monofásica (Steinmetz) |
| P08 | RS1011 | Motor de Passo Unipolar (5 Fios) |
| P09 | RS1012 | Motor de Passo Bipolar (4 Fios) |
| P10 | RS1051 | Banco de Resistências Trifásico (3P) |
| P11 | RS1052 | Autotransformador Trifásico de Partida |
| P12 | RS1053 | Soft-Starter CA (Estágio de Potência) |
| P13 | RS1054 | Inversor de Frequência VFD (Monofásico -> 3~) |
| P14 | RS1055 | Inversor de Frequência VFD (Trifásico 3~) |
| P15 | RS1056 | Unidade de Controle VFD CA |
| P16 | RS1057 | Variador CC Monofásico 2Q |
| P17 | RS1058 | Variador CC Monofásico 4Q Reversível |
| P18 | RS1059 | Variador CC Trifásico 2Q |
| P19 | RS1060 | Variador CC Trifásico 4Q Reversível |
| P20 | RS1061 | Unidade de Controle Variador CC |
| P21 | RS1062 | Unidade de Controle Soft-Starter |
| P22 | RS1063 | Unidade de Controle VFD CA Estendida |
| P23 | RS1065 | Driver Motor de Passo Unipolar (CLK/DIR) |
| P24 | RS1066 | Driver Motor de Passo Bipolar (2 CLK) |
| P25 | RS1067 | Driver Motor de Passo Bipolar (CLK/DIR) |
| P26 | RS1070 | Relé de Estado Sólido SSR (Controle CC) |
| P27 | RS1071 | Relé de Estado Sólido SSR (Controle CA) |
| P28 | RS1072 | Contator de Estado Sólido SSR Trifásico |
| P29 | RS1073 | Contator Inversor de Estado Sólido SSR 3~ |
| P30 | RS1074 | Relé Eletrônico SPST (NA) |
| P31 | RS1075 | Relé Eletrônico SPDT (Comutador) |
| P32 | RS1076 | Módulo Relé Eletrônico 1 Canal |
| P33 | RS2000 | Contator de Potência 2P |
| P34 | RS2002 | Contator Tetrapolar IIII (4P) |
| P35 | RS2003 | Interruptor de Potência Bipolar (2P) |
| P36 | RS2004 | Chave Seccionadora Tripolar 3P |
| P37 | RS2007 | Interruptor de Potência Unipolar (1P) |
| P38 | RS2008 | Contator Disjuntor Trifásico 3P |
| P39 | RS2009 | Intertravamento Mecânico |
| P40 | RS6000 | Disjuntor-Motor Guardamotor I (1P) |
| P41 | RS6001 | Disjuntor-Motor Guardamotor IN (1P+N) |
| P42 | RS6002 | Disjuntor-Motor Guardamotor 2P |
| P43 | RS6004 | Disjuntor-Motor Guardamotor 4P |
| P44 | RS6008 | Disjuntor Termomagnético 2P |
| P45 | RS6011 | Disjuntor Termomagnético I+N |
| P46 | RS6012 | Disjuntor Termomagnético IIIN (3P+N) |
| P47 | RS6013 | Limitador de Sobretensão (DPS I+N) |
| P48 | RS6014 | Limitador de Sobretensão (DPS III+N) |
| P49 | RS7002 | Contato Duplo NA + NF |
| P50 | RS7006 | Contato Temporizado Comutador NA+NF (On-Delay) |
| P51 | RS7010 | Contato Temporizado Duplo NA+NF (Off-Delay) |
| P52 | RS7012 | Contato Temporizado NA (TON+TOF) |
| P53 | RS7013 | Contato Temporizado NF (TON+TOF) |
| P54 | RS7014 | Contato Temporizado Duplo NA+NF (TON+TOF) |
| P55 | RS7015 | Contato Temporizado Comutador CON (TON+TOF) |
| P56 | RS7570 | Detector Ultrassônico NA |
| P57 | RS7582 | Detector Ultrassônico NF |
| P58 | RS8002 | Botão Pulsador Duplo NA+NF (NO-NC) |
| P59 | RS8004 | Botão Cogumelo NA (Pulsador Seta NA) |
| P60 | RS8005 | Botão Cogumelo NF (Pulsador Seta NF) |
| P61 | RS8006 | Botão Cogumelo Duplo NA+NF (Pulsador Seta NA-NC) |
| P62 | RS8007 | Botão Cogumelo Comutador (Pulsador Seta CON) |
| P63 | RS8010 | Chave Seletora / Interruptor Duplo NA+NF (NO-NC Switch) |
| P64 | RS8014 | Sensor Fim de Curso Duplo NA+NF (Limit Switch NO-NC) |
| P65 | RS8018 | Contato Auxiliar Relé Térmico Duplo NA+NF (95-96 / 97-98) |
| P66 | RS8019 | Contato Auxiliar Relé Térmico Comutador (95-96-98) |
| P67 | RS8023 | Botão Pulsador 2D (Painel) |
| P68 | RS8032 | Botão de Emergência com Trava Duplo NA+NF (Emergency Stop NO-NC) |
| P69 | RS9009 | Piloto de Sinalização Intermitente |
| P70 | RS9010 | Timbre / Campainha |
| P71 | RS9012 | Sirene Industrial |
| P72 | RS9040 | Relé Supervisor Falta de Fase + Neutro |
| P73 | RS9041 | Relé Supervisor Falta de Fase |
| P74 | RS9042 | Relé Supervisor Sequência de Fase + Neutro |
| P75 | RS9043 | Relé Supervisor Sequência de Fase |
| P76 | RS9044 | Proteção Sobretensões IGA + POP (2P) |
| P77 | RS9045 | Proteção Sobretensões IGA + POP (4P) |
