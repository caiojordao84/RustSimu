# Biblioteca própria do RustSimu

[Voltar ao plano](README.md)

As 273 entradas abaixo correspondem aos grupos da paleta do RustSimu. Foram conferidas no catálogo da aplicação, com os códigos e as vias que o programa apresenta em repouso. As relações com o FluidSIM podem ser diretas, parciais ou por configuração. Uma linha sem FS é uma peça nossa sem equivalente na referência: também se prova na 0.0.4 (ver a [lista](Lista.md#sem-ficha)).

As 193 entradas de tipo nativo incluem os atuadores pneumáticos integrados. As outras 80 pertencem às paletas de fluidos, com 62 de ar e 18 de óleo. Dessas, nove são modelos do editor de válvulas. Os rótulos VA e VH identificam os modelos de ar e óleo. As fichas do editor consideram as configurações possíveis, além das iniciais.

Os nomes de bornes elétricos vêm de `item.pins`. Os terminais de fluido são os pontos de ligação externos. Um escape desenhado por triângulo pode ser interno. O tipo `10507` reúne geração de vácuo e ventosa. Para ligar uma ventosa avulsa à saída 2 de `PAV1`, usar `PAV1S`.

## Tipos nativos · 193

| Código | Componente | Bornes ou vias | Fichas relacionadas |
|---|---|---|---|
| `3000` | Alimentação Fase (L) | L | [FS266](Fichas.md#FS266) |
| `3001` | Alimentação Neutro (N) | N | [FS269](Fichas.md#FS269) |
| `3002` | Proteção Terra (PE) | PE | [FS270](Fichas.md#FS270) |
| `3003` | Alimentação L + N | L, N | — |
| `3004` | Alimentação Trifásica (L1+L2+L3) | L1, L2, L3 | [FS263](Fichas.md#FS263), [FS266](Fichas.md#FS266), [FS267](Fichas.md#FS267), [FS268](Fichas.md#FS268) |
| `3005` | Alimentação Trifásica + PE (L1+L2+L3+PE) | L1, L2, L3, PE | — |
| `3008` | Alimentação CC Positivo (+) | + | [FS260](Fichas.md#FS260), [FS261](Fichas.md#FS261), [FS409](Fichas.md#FS409) |
| `3009` | Alimentação CC Negativo (-) | - | [FS260](Fichas.md#FS260), [FS408](Fichas.md#FS408) |
| `5000` | Fusível 1P | 1, 2 | [FS281](Fichas.md#FS281) |
| `5003` | Fusível Tripolar 3P | 1, 3, 5, 2, 4, 6 | — |
| `5008` | Fusível Seccionador 3P | 1, 3, 5, 2, 4, 6 | — |
| `6000` | Disjuntor-Motor Guardamotor I (1P) | 1, 2 | — |
| `6002` | Disjuntor-Motor Guardamotor 2P | 1, 3, 2, 4 | — |
| `6008` | Disjuntor Termomagnético 2P | 1, 3, 2, 4 | — |
| `6003` | Disjuntor-Motor Guardamotor 3P | 1, 3, 5, 2, 4, 6 | [FS322](Fichas.md#FS322) |
| `6004` | Disjuntor-Motor Guardamotor 4P | N, 1, 3, 5, N, 2, 4, 6 | — |
| `6007` | Relé Térmico de Sobrecarga 3P | 1, 3, 5, 2, 4, 6 | [FS323](Fichas.md#FS323) |
| `6009` | Disjuntor Termomagnético 3P | 1, 3, 5, 2, 4, 6 | [FS321](Fichas.md#FS321) |
| `2006` | Contator de Potência 1P | 1, 2 | [FS484](Fichas.md#FS484) |
| `2000` | Contator de Potência 2P | 1, 3, 2, 4 | — |
| `2001` | Contator Trifásico 3P | 1, 3, 5, 2, 4, 6 | [FS443](Fichas.md#FS443) |
| `2004` | Chave Seccionadora Tripolar 3P | 1, 3, 5, 2, 4, 6 | — |
| `1000` | Motor Assíncrono Trifásico | U1, V1, W1, PE | [FS338](Fichas.md#FS338), [FS339](Fichas.md#FS339), [FS341](Fichas.md#FS341) |
| `1001` | Motor Trifásico 6 Terminais (Estrela-Triângulo) | U1, V1, W1, PE, W2, U2, V2 | [FS340](Fichas.md#FS340) |
| `1002` | Motor Monofásico | U1, V1, PE | — |
| `7000` | Contato Auxiliar NA (NO) | 13, 14 | [FS441](Fichas.md#FS441), [FS471](Fichas.md#FS471), [FS474](Fichas.md#FS474), [FS485](Fichas.md#FS485) |
| `7001` | Contato Auxiliar NF (NC) | 11, 12 | [FS440](Fichas.md#FS440), [FS470](Fichas.md#FS470), [FS486](Fichas.md#FS486) |
| `7002` | Contato Duplo NA + NF | 11, 13, 12, 14 | — |
| `7003` | Contato Auxiliar Comutador (CON) | 11, 12, 14 | [FS442](Fichas.md#FS442), [FS472](Fichas.md#FS472), [FS487](Fichas.md#FS487) |
| `7004` | Contato Temporizado NA (On-Delay) | 67, 68 | [FS445](Fichas.md#FS445) |
| `7005` | Contato Temporizado NF (On-Delay) | 55, 56 | [FS444](Fichas.md#FS444) |
| `7006` | Contato Temporizado Comutador NA+NF (On-Delay) | 15, 17, 16, 18 | — |
| `7007` | Contato Temporizado Comutador (On-Delay CON) | 15, 16, 18 | [FS446](Fichas.md#FS446) |
| `7008` | Contato Temporizado NA (Off-Delay) | 27, 28 | [FS448](Fichas.md#FS448) |
| `7009` | Contato Temporizado NF (Off-Delay) | 15, 16 | [FS447](Fichas.md#FS447) |
| `8000` | Botão Pulsador NA (NO) | 13, 14 | [FS460](Fichas.md#FS460) |
| `8001` | Botão Pulsador NF (NC) | 11, 12 | [FS459](Fichas.md#FS459) |
| `8002` | Botão Pulsador Duplo NA+NF (NO-NC) | 11, 13, 12, 14 | — |
| `8003` | Botão Pulsador Comutador (CON) | 11, 12, 14 | [FS399](Fichas.md#FS399), [FS461](Fichas.md#FS461) |
| `8004` | Botão Cogumelo NA (Pulsador Seta NA) | 13, 14 | — |
| `8005` | Botão Cogumelo NF (Pulsador Seta NF) | 11, 12 | — |
| `8006` | Botão Cogumelo Duplo NA+NF (Pulsador Seta NA-NC) | 11, 13, 12, 14 | — |
| `8007` | Botão Cogumelo Comutador (Pulsador Seta CON) | 11, 12, 14 | — |
| `8008` | Chave Seletora / Interruptor NA (NO Switch) | 13, 14 | [FS463](Fichas.md#FS463), [FS468](Fichas.md#FS468) |
| `8009` | Chave Seletora / Interruptor NF (NC Switch) | 11, 12 | [FS462](Fichas.md#FS462) |
| `8010` | Chave Seletora / Interruptor Duplo NA+NF (NO-NC Switch) | 11, 13, 12, 14 | — |
| `8011` | Chave Seletora / Interruptor Comutador (CON/COM Switch) | 11, 12, 14 | [FS326](Fichas.md#FS326), [FS464](Fichas.md#FS464) |
| `8012` | Sensor Fim de Curso NA (Limit Switch NO) | 13, 14 | [FS453](Fichas.md#FS453), [FS454](Fichas.md#FS454) |
| `8013` | Sensor Fim de Curso NF (Limit Switch NC) | 11, 12 | [FS450](Fichas.md#FS450), [FS451](Fichas.md#FS451) |
| `8014` | Sensor Fim de Curso Duplo NA+NF (Limit Switch NO-NC) | 11, 13, 12, 14 | — |
| `8015` | Sensor Fim de Curso Comutador (Limit Switch CON/COM) | 11, 12, 14 | [FS456](Fichas.md#FS456), [FS457](Fichas.md#FS457), [FS458](Fichas.md#FS458) |
| `8016` | Contato Auxiliar Relé Térmico NA (97-98) | 97, 98 | [FS323](Fichas.md#FS323) |
| `8017` | Contato Auxiliar Relé Térmico NF (95-96) | 95, 96 | [FS323](Fichas.md#FS323) |
| `8018` | Contato Auxiliar Relé Térmico Duplo NA+NF (95-96 / 97-98) | 95, 97, 96, 98 | — |
| `8019` | Contato Auxiliar Relé Térmico Comutador (95-96-98) | 95, 96, 98 | — |
| `8020` | Chave Seletora 3 Posições (I-0-II) | 1, 3, 2, 4 | [FS319](Fichas.md#FS319), [FS326](Fichas.md#FS326) |
| `8021` | Chave Seletora 3 Posições (I-II-III) | 1, 3, 5, 2, 4, 6 | [FS319](Fichas.md#FS319), [FS326](Fichas.md#FS326) |
| `8022` | Chave Inversora / Cruzamento (Crossover Switch) | 1, 3, 2, 4 | [FS467](Fichas.md#FS467) |
| `9000` | Bobina de Contator / Relé | A1, A2 | [FS479](Fichas.md#FS479), [FS480](Fichas.md#FS480), [FS484](Fichas.md#FS484), [FS485](Fichas.md#FS485), [FS486](Fichas.md#FS486), [FS487](Fichas.md#FS487), [FS488](Fichas.md#FS488) |
| `9004` | Temporizador ao Trabalho (On-Delay) | A1, A2 | [FS444](Fichas.md#FS444), [FS445](Fichas.md#FS445), [FS446](Fichas.md#FS446), [FS481](Fichas.md#FS481), [FS489](Fichas.md#FS489), [FS562](Fichas.md#FS562), [FS565](Fichas.md#FS565) |
| `9005` | Temporizador à Desconexão (Off-Delay) | A1, A2 | [FS447](Fichas.md#FS447), [FS448](Fichas.md#FS448), [FS449](Fichas.md#FS449), [FS482](Fichas.md#FS482), [FS490](Fichas.md#FS490), [FS493](Fichas.md#FS493), [FS563](Fichas.md#FS563) |
| `9008` | Sinaleiro Luminoso (Piloto) | X1, X2 | [FS423](Fichas.md#FS423), [FS424](Fichas.md#FS424), [FS425](Fichas.md#FS425), [FS426](Fichas.md#FS426) |
| `9013` | Sirene / Alarme Sonoro (Buzzer) | X1, X2 | [FS427](Fichas.md#FS427) |
| `9003` | Bobina de Solenoide / Eletroválvula | A1, A2 | [FS418](Fichas.md#FS418), [FS585](Fichas.md#FS585), [FS589](Fichas.md#FS589) |
| `2008` | Contator Disjuntor Trifásico 3P | 1, 3, 5, 2, 4, 6 | — |
| `8023` | Botão Pulsador 2D (Painel) | — | — |
| `8030` | Botão de Emergência com Trava NF (Emergency Stop Latch NC) | 11, 12 | [FS466](Fichas.md#FS466) |
| `8031` | Botão de Emergência com Trava NA (Emergency Stop Latch NO) | 13, 14 | [FS465](Fichas.md#FS465) |
| `8032` | Botão de Emergência com Trava Duplo NA+NF (Emergency Stop NO-NC) | 11, 13, 12, 14 | — |
| `8033` | Botão de Emergência Girar para Destravar NF (Emergency Turn-to-Release) | 11, 12 | [FS466](Fichas.md#FS466) |
| `8034` | Botão de Emergência com Chave NF (Emergency Key-Release) | 11, 12 | [FS466](Fichas.md#FS466) |
| `3006` | Alimentação Trifásica + N (L1+L2+L3+N) | L1, L2, L3, N | [FS266](Fichas.md#FS266), [FS267](Fichas.md#FS267), [FS268](Fichas.md#FS268) |
| `3007` | Alimentação Trifásica + N + PE | L1, L2, L3, N, PE | — |
| `3010` | Alimentação CC Bipolar (+ / -) | +, - | [FS259](Fichas.md#FS259) |
| `3011` | Alimentação Fase + Neutro + PE | L, N, PE | — |
| `3012` | Transformador Monofásico | 1, 2, 3, 4 | [FS287](Fichas.md#FS287) |
| `3013` | Ponte Retificadora | &#126;, &#126;, +, - | — |
| `3014` | Fonte de Alimentação CA/CC Monofásica | L, N, PE, +, - | [FS265](Fichas.md#FS265) |
| `3015` | Alimentação Proteção (PE Barra) | PE | [FS270](Fichas.md#FS270) |
| `3016` | Diodo Semicondutor | A, K | [FS288](Fichas.md#FS288) |
| `3017` | Transformador Trifásico III | 1U, 1V, 1W, 2U, 2V, 2W | — |
| `3018` | Fonte de Alimentação Trifásica CA/CC III | L1, L2, L3, PE, +, - | — |
| `3019` | Bateria CC | +, - | [FS259](Fichas.md#FS259) |
| `3020` | Tomada de Corrente (Schuko 2P+T) | L, PE, N, L, PE, N | [FS271](Fichas.md#FS271), [FS416](Fichas.md#FS416) |
| `5001` | Fusível Bipolar I+N | 1, N, 2, N | — |
| `5002` | Fusível Bipolar II | 1, 3, 2, 4 | — |
| `5004` | Fusível Tetrapolar IIIN (3P+N) | 1, 3, 5, N, 2, 4, 6, N | — |
| `5005` | Fusível Seccionador 1P | 1, 2 | — |
| `5006` | Fusível Seccionador IN (1P+N) | 1, N, 2, N | — |
| `5007` | Fusível Seccionador II (2P) | 1, 3, 2, 4 | — |
| `5009` | Fusível Seccionador IIIN (3P+N) | 1, 3, 5, N, 2, 4, 6, N | — |
| `6001` | Disjuntor-Motor Guardamotor IN (1P+N) | 1, N, 2, N | — |
| `6005` | Disjuntor Diferencial Residual DR I+N (2P) | 1, N, 2, N | [FS325](Fichas.md#FS325) |
| `6006` | Disjuntor Diferencial Residual DR III+N (4P) | 1, 3, 5, N, 2, 4, 6, N | [FS325](Fichas.md#FS325) |
| `6010` | Disjuntor Termomagnético 1P | 1, 2 | [FS320](Fichas.md#FS320) |
| `6011` | Disjuntor Termomagnético I+N | 1, N, 2, N | — |
| `6012` | Disjuntor Termomagnético IIIN (3P+N) | 1, 3, 5, N, 2, 4, 6, N | — |
| `6013` | Limitador de Sobretensão (DPS I+N) | L, N, PE | — |
| `6014` | Limitador de Sobretensão (DPS III+N) | L1, L2, L3, N, PE | — |
| `2002` | Contator Tetrapolar IIII (4P) | 1, 3, 5, 7, 2, 4, 6, 8 | — |
| `2003` | Interruptor de Potência Bipolar (2P) | 1, 3, 2, 4 | — |
| `2005` | Interruptor de Potência Tetrapolar (4P) | 1, 3, 5, 7, 2, 4, 6, 8 | [FS318](Fichas.md#FS318) |
| `2007` | Interruptor de Potência Unipolar (1P) | 1, 2 | — |
| `2009` | Intertravamento Mecânico | — | — |
| `7010` | Contato Temporizado Duplo NA+NF (Off-Delay) | 15, 17, 16, 18 | — |
| `7011` | Contato Temporizado Comutador CON (Off-Delay) | 15, 16, 18 | [FS449](Fichas.md#FS449) |
| `7012` | Contato Temporizado NA (TON+TOF) | 67, 68 | — |
| `7013` | Contato Temporizado NF (TON+TOF) | 55, 56 | — |
| `7014` | Contato Temporizado Duplo NA+NF (TON+TOF) | 15, 17, 16, 18 | — |
| `7015` | Contato Temporizado Comutador CON (TON+TOF) | 15, 16, 18 | — |
| `9001` | Bobina Biestável (Set / Reset) | A1, A2, A3, A4 | [FS566](Fichas.md#FS566) |
| `9002` | Bobina de Telerruptor (Pulso Alternado) | A1, A2 | [FS494](Fichas.md#FS494), [FS567](Fichas.md#FS567) |
| `9006` | Temporizador Conexão-Desconexão (TON+TOF) | A1, A2 | [FS564](Fichas.md#FS564) |
| `9007` | Relé Intermitente (Pisca-Pisca) | A1, A2 | [FS491](Fichas.md#FS491), [FS492](Fichas.md#FS492), [FS572](Fichas.md#FS572), [FS573](Fichas.md#FS573) |
| `9009` | Piloto de Sinalização Intermitente | X1, X2 | — |
| `9010` | Timbre / Campainha | X1, X2 | — |
| `9011` | Zumbador (Buzzer) | X1, X2 | [FS427](Fichas.md#FS427) |
| `9012` | Sirene Industrial | X1, X2 | — |
| `9014` | Interruptor Horário Semanal | A1, A2 | [FS570](Fichas.md#FS570) |
| `9015` | Gerador de Pulsos | A1, A2 | [FS274](Fichas.md#FS274), [FS568](Fichas.md#FS568), [FS569](Fichas.md#FS569) |
| `9016` | Contador de Pulsos Eletromecânico | A1, A2, R1, R2 | [FS483](Fichas.md#FS483), [FS571](Fichas.md#FS571) |
| `4011` | Borne Quadrado (1P) | 1, 1 | [FS261](Fichas.md#FS261) |
| `4012` | Borne Redondo (1P) | 1, 1 | [FS261](Fichas.md#FS261) |
| `4015` | Régua de Bornes (2P) | 1, 2, 1, 2 | [FS264](Fichas.md#FS264) |
| `4016` | Régua de Bornes (3P) | 1, 2, 3, 1, 2, 3 | [FS264](Fichas.md#FS264) |
| `4017` | Régua de Bornes (4P) | 1, 2, 3, 4, 1, 2, 3, 4 | [FS264](Fichas.md#FS264), [FS502](Fichas.md#FS502) |
| `1003` | Motor Trifásico Dahlander (2 Velocidades) | 1U, 1V, 1W, PE, 2U, 2V, 2W | — |
| `1004` | Motor Trifásico de Rotor Bobinado (Anéis) | U, V, W, PE, K, L, M | — |
| `1005` | Motor 2 Velocidades (Enrolamentos Separados) | 1U, 1V, 1W, PE, 2U, 2V, 2W | — |
| `1006` | Motor CC de Ímã Permanente | +, -, PE | [FS346](Fichas.md#FS346), [FS354](Fichas.md#FS354), [FS355](Fichas.md#FS355), [FS417](Fichas.md#FS417) |
| `1007` | Motor CC de Excitação Independente | A1, A2, F1, F2, PE | [FS347](Fichas.md#FS347), [FS348](Fichas.md#FS348), [FS349](Fichas.md#FS349) |
| `1008` | Motor Monofásico 4 Fios (U1-U2 / Z1-Z2) | U1, U2, Z1, Z2, PE | — |
| `1009` | Freio Eletromagnético de Motor | B1, B2 | — |
| `1010` | Motor Trifásico Ligação Monofásica (Steinmetz) | U1, V1, W1, PE | — |
| `1011` | Motor de Passo Unipolar (5 Fios) | A, B, C, D, COM | — |
| `1012` | Motor de Passo Bipolar (4 Fios) | A+, A-, B+, B- | — |
| `1050` | Resistência de Potência (1P) | R1, R2 | [FS275](Fichas.md#FS275), [FS484](Fichas.md#FS484) |
| `1051` | Banco de Resistências Trifásico (3P) | U1, V1, W1, U2, V2, W2 | — |
| `1052` | Autotransformador Trifásico de Partida | U1, V1, W1, U2, V2, W2, K, L, M | — |
| `1053` | Soft-Starter CA (Estágio de Potência) | L1, L2, L3, U, V, W | — |
| `1054` | Inversor de Frequência VFD (Monofásico -&gt; 3&#126;) | L, N, PE, U, V, W | — |
| `1055` | Inversor de Frequência VFD (Trifásico 3&#126;) | L1, L2, L3, U, V, W | — |
| `1056` | Unidade de Controle VFD CA | FWD, REV, V1, V2, COM, ALM, OK | — |
| `1057` | Variador CC Monofásico 2Q | L, N, A+, A-, F+, F- | — |
| `1058` | Variador CC Monofásico 4Q Reversível | L, N, A+, A-, F+, F- | — |
| `1059` | Variador CC Trifásico 2Q | L1, L2, L3, A+, A-, F+, F- | — |
| `1060` | Variador CC Trifásico 4Q Reversível | L1, L2, L3, A+, A-, F+, F- | — |
| `1061` | Unidade de Controle Variador CC | FWD, REV, V1, V2, COM, OK | — |
| `1062` | Unidade de Controle Soft-Starter | A1, A2, RUN, STOP, BYP, ALM | — |
| `1063` | Unidade de Controle VFD CA Estendida | A1, A2, I1, I2, I3, I4, COM, R1, R2 | — |
| `1065` | Driver Motor de Passo Unipolar (CLK/DIR) | +V, 0V, CLK, DIR, A, B, C, D | — |
| `1066` | Driver Motor de Passo Bipolar (2 CLK) | +V, 0V, CW, CCW, A+, A-, B+, B- | — |
| `1067` | Driver Motor de Passo Bipolar (CLK/DIR) | +V, 0V, CLK, DIR, A+, A-, B+, B- | — |
| `1070` | Relé de Estado Sólido SSR (Controle CC) | A1+, A2-, 1, 2 | — |
| `1071` | Relé de Estado Sólido SSR (Controle CA) | A1, A2, 1, 2 | — |
| `1072` | Contator de Estado Sólido SSR Trifásico | A1, A2, L1, L2, L3, T1, T2, T3 | — |
| `1073` | Contator Inversor de Estado Sólido SSR 3&#126; | FWD, REV, COM, L1, L2, L3, T1, T2, T3 | — |
| `1074` | Relé Eletrônico SPST (NA) | A1, A2, 13, 14 | — |
| `1075` | Relé Eletrônico SPDT (Comutador) | A1, A2, 11, 12, 14 | — |
| `1076` | Módulo Relé Eletrônico 1 Canal | VCC, GND, IN, COM, NO, NC | — |
| `9040` | Relé Supervisor Falta de Fase + Neutro | L1, L2, L3, N, 11, 12, 14 | — |
| `9041` | Relé Supervisor Falta de Fase | L1, L2, L3, 11, 12, 14 | — |
| `9042` | Relé Supervisor Sequência de Fase + Neutro | L1, L2, L3, N, 11, 12, 14 | — |
| `9043` | Relé Supervisor Sequência de Fase | L1, L2, L3, 11, 12, 14 | — |
| `9044` | Proteção Sobretensões IGA + POP (2P) | 1, N, 2, N | — |
| `9045` | Proteção Sobretensões IGA + POP (4P) | 1, 3, 5, N, 2, 4, 6, N | — |
| `7500` | Detector Indutivo NA (Proximidade) | +, -, Q | [FS476](Fichas.md#FS476) |
| `7520` | Detector Indutivo NF (Proximidade) | +, -, Q | [FS476](Fichas.md#FS476) |
| `7506` | Detector Capacitivo NA | +, -, Q | [FS477](Fichas.md#FS477) |
| `7526` | Detector Capacitivo NF | +, -, Q | [FS477](Fichas.md#FS477) |
| `7512` | Detector Magnético (Reed) NA | +, -, Q | [FS455](Fichas.md#FS455), [FS458](Fichas.md#FS458), [FS475](Fichas.md#FS475) |
| `7532` | Detector Magnético (Reed) NF | +, -, Q | [FS452](Fichas.md#FS452), [FS475](Fichas.md#FS475) |
| `7550` | Detector Fotoelétrico Difuso NA | +, -, Q | [FS478](Fichas.md#FS478) |
| `7551` | Detector Fotoelétrico Barreira (Emissor) | +, - | [FS478](Fichas.md#FS478) |
| `7553` | Detector Fotoelétrico Barreira (Receptor) | +, -, Q | [FS478](Fichas.md#FS478) |
| `7559` | Detector Fotoelétrico Reflexivo (Espelho) | +, -, Q | [FS478](Fichas.md#FS478) |
| `7570` | Detector Ultrassônico NA | +, -, Q | — |
| `7582` | Detector Ultrassônico NF | +, -, Q | — |
| `7576` | Pressostato / Vacuostato Eletrônico NA | +, -, Q, 1 | [FS077](Fichas.md#FS077), [FS334](Fichas.md#FS334), [FS431](Fichas.md#FS431), [FS434](Fichas.md#FS434), [FS473](Fichas.md#FS473) |
| `7588` | Pressostato / Vacuostato Eletrônico NF | +, -, Q, 1 | [FS077](Fichas.md#FS077), [FS431](Fichas.md#FS431), [FS434](Fichas.md#FS434) |
| `7594` | Detector Final de Curso 2 Fios NA | 1, 2 | [FS455](Fichas.md#FS455) |
| `7600` | Detector Final de Curso 2 Fios NF | 1, 2 | [FS452](Fichas.md#FS452) |
| `10500` | Cilindro Simples Efeito (Retorno por Mola) | Y1+, Y1-, 1, 3 | [FS097](Fichas.md#FS097) |
| `10501` | Cilindro Simples Efeito (Avanço por Mola) | Y1+, Y1-, 1, 3 | [FS098](Fichas.md#FS098) |
| `10502` | Cilindro Pneumático Dupla Ação | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS099](Fichas.md#FS099) |
| `10503` | Cilindro Pneumático Sem Haste | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS104](Fichas.md#FS104), [FS105](Fichas.md#FS105), [FS106](Fichas.md#FS106) |
| `10504` | Cilindro Magnético (Para Sensores Reed) | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS031](Fichas.md#FS031) |
| `10505` | Cilindro Dupla Haste Passante | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS100](Fichas.md#FS100) |
| `10506` | Garra Pneumática Paralela / Angular | Y1+, Y1-, 1, 3, 5 | — |
| `10507` | Ventosa com Gerador de Vácuo (Venturi) | Y1+, Y1-, 1, 3 | [FS082](Fichas.md#FS082) |
| `10508` | Atuador Rotativo / Oscilador Pneumático | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS109](Fichas.md#FS109), [FS110](Fichas.md#FS110) |
| `10509` | Motor Pneumático Reversível | Y1+, Y1-, Y2+, Y2-, 1, 3, 5 | [FS108](Fichas.md#FS108) |
| `10550` | Atuador Linear Elétrico (Husillo) | AV, RET, COM | [FS418](Fichas.md#FS418) |

## Paleta de ar · 86

| Código | Componente | Bornes ou vias | Fichas relacionadas |
|---|---|---|---|
| `PPE1` | Fonte de ar comprimido | 1 | [FS001](Fichas.md#FS001) |
| `PRV` | Unidade de conservação | 1, 2 | [FS005](Fichas.md#FS005) |
| `ACOMP` | Compressor | 2, 1 | [FS002](Fichas.md#FS002) |
| `ACOMV` | Compressor de vazão variável | 2, 1 | [FS003](Fichas.md#FS003) |
| `PPE2` | Unidade de conservação simplificada | 1, 2 | [FS004](Fichas.md#FS004) |
| `AARPR` | Válvula de partida com filtro e reguladora | 1, 2 | [FS006](Fichas.md#FS006) |
| `ACOLE` | Distribuidor de ar de 8 saídas | 1, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8 | [FS007](Fichas.md#FS007) |
| `ADEP1` | Reservatório de ar | 1 | [FS008](Fichas.md#FS008) |
| `ADEP2` | Reservatório de ar de passagem | 1, 2 | [FS009](Fichas.md#FS009) |
| `AFILT` | Filtro de ar | 1, 2 | [FS010](Fichas.md#FS010) |
| `AFILM` | Filtro com dreno manual | 1, 2, D | [FS011](Fichas.md#FS011) |
| `AFILA` | Filtro com dreno automático | 1, 2, D | [FS012](Fichas.md#FS012) |
| `APURM` | Separador de água com dreno manual | 1, 2, D | [FS013](Fichas.md#FS013) |
| `APURA` | Separador de água com dreno automático | 1, 2, D | [FS014](Fichas.md#FS014) |
| `ALUBR` | Lubrificador | 1, 2 | [FS015](Fichas.md#FS015) |
| `AARRF` | Resfriador de ar | 1, 2 | [FS016](Fichas.md#FS016) |
| `ASECA` | Secador de ar | 1, 2 | [FS017](Fichas.md#FS017) |
| `PVP1` | Reguladora de pressão de 3 vias | 2, 1, 3 | [FS071](Fichas.md#FS071) |
| `PAL1` | Cilindro simples ação | 1 | [FS096](Fichas.md#FS096), [FS097](Fichas.md#FS097) |
| `PAL2` | Cilindro dupla ação | 1, 2 | [FS096](Fichas.md#FS096), [FS099](Fichas.md#FS099), [FS101](Fichas.md#FS101), [FS102](Fichas.md#FS102), [FS103](Fichas.md#FS103) |
| `PVWM1` | Válvula 3/2 botão (repouso fechada) | 2, 1, 3 | [FS032](Fichas.md#FS032) |
| `PVWM3` | Válvula 3/2 rolete | 2, 1, 12, 3 | [FS027](Fichas.md#FS027), [FS592](Fichas.md#FS592) |
| `PVWM8` | Válvula 5/2 seletor | 4, 2, 5, 1, 3 | [FS035](Fichas.md#FS035) |
| `PSG1` | Fim de curso pneumático 3/2 | 2, 1, 12, 3 | [FS027](Fichas.md#FS027), [FS592](Fichas.md#FS592) |
| `PVWP1` | Válvula 3/2 piloto | 2, 1, 12, 3 | [FS042](Fichas.md#FS042) |
| `PVWP3` | Válvula 5/2 piloto | 4, 2, 1, 14, 5, 3 | [FS044](Fichas.md#FS044) |
| `PVWP4` | Válvula 5/2 piloto impulso | 4, 2, 1, 14, 12, 5, 3 | [FS045](Fichas.md#FS045) |
| `PVWE1` | Válvula 3/2 solenóide | 2, 1, 3 | [FS036](Fichas.md#FS036) |
| `PVWE3` | Válvula 5/2 solenóide impulso | 4, 2, 1, 5, 3 | [FS039](Fichas.md#FS039) |
| `PVWE4` | Válvula 5/2 solenóide | 4, 2, 5, 1, 3 | [FS038](Fichas.md#FS038) |
| `PVS1` | Válvula de alternância (OU) | 1, 2, 3 | [FS048](Fichas.md#FS048) |
| `PVS3` | Válvula de duas pressões (E) | 1, 2, 3 | [FS050](Fichas.md#FS050) |
| `PVS2` | Escape rápido | 1, 2, 3 | [FS049](Fichas.md#FS049) |
| `PSW1` | Pressostato | 1, 13, 14 | [FS076](Fichas.md#FS076), [FS122](Fichas.md#FS122), [FS470](Fichas.md#FS470), [FS471](Fichas.md#FS471), [FS472](Fichas.md#FS472), [FS473](Fichas.md#FS473) |
| `PEW` | Conversor pressão → elétrico | 1, A1, A2, 2 | [FS078](Fichas.md#FS078), [FS469](Fichas.md#FS469) |
| `PVG2` | Temporizador pneumático NF | 2, 1, 12 | [FS086](Fichas.md#FS086) |
| `PVG3` | Temporizador pneumático NA | 2, 1, 12 | [FS087](Fichas.md#FS087) |
| `PVS4` | Estrangulamento com retenção | 1, 2 | [FS061](Fichas.md#FS061) |
| `PAV1` | Gerador de vácuo | 1, 2 | [FS079](Fichas.md#FS079), [FS080](Fichas.md#FS080), [FS081](Fichas.md#FS081), [FS082](Fichas.md#FS082) |
| `PAV1S` | Ventosa | 1 | [FS082](Fichas.md#FS082) |
| `PAR2` | Motor pneumático | 1, 2 | [FS107](Fichas.md#FS107), [FS108](Fichas.md#FS108) |
| `PVWE5` | Válvula 5/3 solenoide, centro fechado | 4, 2, 5, 1, 3 | [FS040](Fichas.md#FS040) |
| `PVWE5E` | Válvula 5/3 solenoide, centro em escape | 4, 2, 5, 1, 3 | — |
| `PVWE5P` | Válvula 5/3 solenoide, centro sob pressão | 4, 2, 5, 1, 3 | — |
| `VALV:M=AR;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=360` | Válvula configurável 2/2 | 2, 1 | [FS021](Fichas.md#FS021) |
| `VALV:M=AR;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=360` | Válvula configurável 4/2 | 4, 2, 1, 3 | [FS023](Fichas.md#FS023) |
| `VALV:M=AR;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=360` | Válvula configurável 6/2 | 2, 1, 4, 3, 6, 5 | [FS025](Fichas.md#FS025) |
| `VALV:M=AR;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=360` | Válvula configurável 8/2 | 2, 1, 4, 3, 6, 5, 8, 7 | [FS026](Fichas.md#FS026) |
| `PVWM4` | Válvula 3/2 rolete aberta | 2, 1, 12, 3 | [FS028](Fichas.md#FS028) |
| `PVWM5` | Válvula 3/2 rolete livre | 2, 1, 12, 3 | [FS029](Fichas.md#FS029) |
| `PVWM7` | Válvula 3/2 êmbolo | 2, 1, 12, 3 | [FS030](Fichas.md#FS030) |
| `PSGM` | Sensor de proximidade pneumático, magnético | 2, 1, 3 | [FS031](Fichas.md#FS031) |
| `PVWM2` | Válvula 3/2 botão (repouso aberta) | 2, 1, 3 | [FS033](Fichas.md#FS033) |
| `PVWM9` | Válvula 3/2 seletora ou de cogumelo | 2, 1, 3 | [FS034](Fichas.md#FS034) |
| `PVWE2` | Válvula 3/2 solenóide aberta | 2, 1, 3 | [FS037](Fichas.md#FS037) |
| `PVWEI` | Válvula 5/2 solenoide para terminal de válvulas | 4, 2, 5, 1, 3, 14 | [FS041](Fichas.md#FS041) |
| `PVWP2` | Válvula 3/2 piloto aberta | 2, 1, 12, 3 | [FS043](Fichas.md#FS043) |
| `PVWP5` | Válvula 5/3 piloto | 4, 2, 5, 1, 3, 14, 12 | [FS046](Fichas.md#FS046) |
| `AAMP` | Amplificador de baixa pressão, dois canais | 2.1, 1.1, 3.1, 12.1, 2.2, 1.2, 3.2, 12.2 | [FS047](Fichas.md#FS047) |
| `PRET` | Válvula de retenção | 1, 2 | [FS051](Fichas.md#FS051) |
| `PRETM` | Válvula de retenção com mola | 1, 2 | [FS052](Fichas.md#FS052) |
| `PRETA` | Válvula de retenção pilotada para abrir | 1, 2, 12 | [FS053](Fichas.md#FS053) |
| `PRETAM` | Válvula de retenção pilotada para abrir, com mola | 1, 2, 12 | [FS054](Fichas.md#FS054) |
| `PRETF` | Válvula de retenção pilotada para fechar | 1, 2, 10 | [FS055](Fichas.md#FS055) |
| `PRETFM` | Válvula de retenção pilotada para fechar, com mola | 1, 2, 10 | [FS056](Fichas.md#FS056) |
| `PBOC` | Bocal | 1, 2 | [FS057](Fichas.md#FS057) |
| `PEST` | Válvula estranguladora | 1, 2 | [FS058](Fichas.md#FS058) |
| `PORI` | Orifício | 1, 2 | [FS059](Fichas.md#FS059) |
| `PORV` | Orifício variável | 1, 2 | [FS060](Fichas.md#FS060) |
| `PVS4D` | Válvula reguladora de vazão com retenção, dupla | 1.1, 2.1, 1.2, 2.2 | [FS062](Fichas.md#FS062) |
| `PCNT` | Contador pneumático | 2, 1, 3, 12, 10 | [FS063](Fichas.md#FS063) |
| `PTNF` | Temporizador pneumático, NF | 2, 1, 3 | [FS064](Fichas.md#FS064) |
| `PTNA` | Temporizador pneumático, NA | 2, 1, 3, 10 | [FS065](Fichas.md#FS065) |
| `PANE` | Sensor de anel | 1, 2 | [FS066](Fichas.md#FS066) |
| `PVR2F` | Reguladora de pressão de 2 vias, fixa | 2, 1 | [FS067](Fichas.md#FS067) |
| `PVR2` | Reguladora de pressão de 2 vias | 2, 1 | [FS068](Fichas.md#FS068) |
| `PVRM` | Reguladora de pressão com manômetro | 2, 1 | [FS069](Fichas.md#FS069) |
| `PVR3F` | Reguladora de pressão de 3 vias, fixa | 2, 1, 3 | [FS070](Fichas.md#FS070) |
| `PCOF` | Compensador de pressão de fechamento, fixo | 2, 1, 3, 4 | [FS072](Fichas.md#FS072) |
| `PCOFV` | Compensador de pressão de fechamento | 2, 1, 3, 4 | [FS073](Fichas.md#FS073) |
| `PCOA` | Compensador de pressão de abertura, fixo | 2, 1, 3, 4 | [FS074](Fichas.md#FS074) |
| `PCOAV` | Compensador de pressão de abertura | 2, 1, 3, 4 | [FS075](Fichas.md#FS075) |
| `PVCS` | Vacuostato | 1, 13, 14 | [FS077](Fichas.md#FS077) |
| `VA 3/2` | Válvula configurável 3/2 | 2, 1, 3 | FS021, FS022, FS023, FS024, FS025, FS026, FS028, FS029, FS030, FS033, FS034, FS037, FS041, FS043, FS046 |
| `VA 5/2` | Válvula configurável 5/2 | 4, 2, 5, 1, 3 | FS021, FS022, FS023, FS024, FS025, FS026, FS028, FS029, FS030, FS033, FS034, FS037, FS041, FS043, FS046 |
| `VA 5/3` | Válvula configurável 5/3 | 4, 2, 5, 1, 3 | FS021, FS022, FS023, FS024, FS025, FS026, FS028, FS029, FS030, FS033, FS034, FS037, FS041, FS043, FS046 |

## Paleta de óleo · 18

| Código | Componente | Bornes ou vias | Fichas relacionadas |
|---|---|---|---|
| `HTANQ` | Reservatório | T | [FS125](Fichas.md#FS125), [FS126](Fichas.md#FS126), [FS137](Fichas.md#FS137) |
| `HBOMB` | Bomba de caudal constante | P, S | [FS125](Fichas.md#FS125), [FS126](Fichas.md#FS126), [FS127](Fichas.md#FS127), [FS133](Fichas.md#FS133), [FS134](Fichas.md#FS134) |
| `HLIMP` | Limitadora de pressão | P, T | FS125, FS126, FS133, FS134, FS141, FS189, FS190, FS192, FS198, FS199, FS200 |
| `HV42E` | Válvula 4/2 solenoide, retorno por mola | A, B, P, T | [FS169](Fichas.md#FS169) |
| `HV42M` | Válvula 4/2 de alavanca | A, B, P, T | [FS161](Fichas.md#FS161) |
| `HV43F` | Válvula 4/3 solenoide, centro fechado | A, B, P, T | [FS171](Fichas.md#FS171), [FS172](Fichas.md#FS172) |
| `HV43C` | Válvula 4/3 solenoide, centro em circulação | A, B, P, T | [FS175](Fichas.md#FS175), [FS176](Fichas.md#FS176) |
| `HRETN` | Válvula de retenção | 2, 1 | [FS178](Fichas.md#FS178), [FS179](Fichas.md#FS179), [FS180](Fichas.md#FS180), [FS181](Fichas.md#FS181), [FS182](Fichas.md#FS182), [FS183](Fichas.md#FS183), [FS184](Fichas.md#FS184), [FS185](Fichas.md#FS185), [FS186](Fichas.md#FS186) |
| `HREGB` | Reguladora de caudal | 2, 1 | [FS220](Fichas.md#FS220), [FS221](Fichas.md#FS221), [FS222](Fichas.md#FS222), [FS223](Fichas.md#FS223), [FS225](Fichas.md#FS225), [FS226](Fichas.md#FS226) |
| `HREGU` | Reguladora de caudal com retenção | 2, 1 | [FS224](Fichas.md#FS224) |
| `HCILD` | Cilindro hidráulico de duplo efeito | A, B | [FS242](Fichas.md#FS242), [FS243](Fichas.md#FS243), [FS244](Fichas.md#FS244), [FS245](Fichas.md#FS245), [FS247](Fichas.md#FS247), [FS248](Fichas.md#FS248) |
| `HCILS` | Cilindro hidráulico de simples efeito | A | [FS242](Fichas.md#FS242), [FS246](Fichas.md#FS246) |
| `HMOTO` | Motor hidráulico de dois sentidos | A, B | [FS249](Fichas.md#FS249), [FS250](Fichas.md#FS250), [FS257](Fichas.md#FS257) |
| `HMANO` | Manómetro | 1 | [FS148](Fichas.md#FS148), [FS251](Fichas.md#FS251), [FS252](Fichas.md#FS252), [FS253](Fichas.md#FS253) |
| `HPRES` | Pressostato hidráulico | 1 | [FS219](Fichas.md#FS219), [FS255](Fichas.md#FS255), [FS470](Fichas.md#FS470), [FS471](Fichas.md#FS471), [FS472](Fichas.md#FS472), [FS474](Fichas.md#FS474) |
| `HACUM` | Acumulador de gás | 1 | [FS139](Fichas.md#FS139), [FS140](Fichas.md#FS140), [FS141](Fichas.md#FS141) |
| `VH 4/2` | Válvula configurável 4/2 (óleo) | A, B, P, T | FS141, FS152, FS153, FS154, FS155, FS156, FS157, FS158, FS159, FS160, FS162, FS163, FS164, FS165, FS166, FS167, FS168, FS170, FS172, FS173, FS174, FS176, FS177 |
| `VH 4/3` | Válvula configurável 4/3 (óleo) | A, B, P, T | FS141, FS152, FS153, FS154, FS155, FS156, FS157, FS158, FS159, FS160, FS162, FS163, FS164, FS165, FS166, FS167, FS168, FS170, FS172, FS173, FS174, FS176, FS177 |
