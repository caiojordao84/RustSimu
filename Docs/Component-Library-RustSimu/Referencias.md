# Referências externas e compatibilidade

[Voltar ao plano](README.md)

Este anexo fica fora da contagem da [biblioteca própria](RustSimu.md). As relações com as fichas indicam onde comparar a função ou investigar a importação. Todas as fichas terão uma versão nossa, conforme o [plano](README.md). Os desenhos daqui servem para comparar a função, e não se copiam.

[Revisão das correspondências](#origem) · [Desenhos de terceiros](#qet) · [Classes históricas](#classes) · [Tipos retirados](#legado)

<a id="origem"></a>
## Revisão das correspondências com a coleção externa

As 91 fichas que citavam QET foram revistas com a paleta do RustSimu. Em 70 falta a versão própria. Outras 7 têm correspondência direta, 8 têm uma base própria parcial e 6 podem ser montadas com recursos próprios. A presença de um desenho externo não altera o resultado.

Por exemplo, a bomba fixa FS127 tem `HBOMB` na paleta. Para a variável FS128 ainda falta o modelo próprio. O mesmo critério vale para o filtro FS142 e o resfriador FS143.

| Ficha | Componente | Resultado | Recurso próprio confirmado | Referência de terceiros |
|---|---|---|---|---|
| [FS002](Fichas.md#FS002) | Compressor | Falta | — | `QET 022E3` |
| [FS003](Fichas.md#FS003) | Variable compressor | Falta | — | `QET 022E4` |
| [FS005](Fichas.md#FS005) | Air service unit | Parcial | Base `PRV` | `QET 02310` |
| [FS006](Fichas.md#FS006) | Start-up valve with filter control valve | Falta | — | `QET 0234D` |
| [FS008](Fichas.md#FS008) | Air pressure reservoir | Falta | — | `QET 022E8` |
| [FS009](Fichas.md#FS009) | Air pressure reservoir | Falta | — | `QET 022E7` |
| [FS010](Fichas.md#FS010) | Air filter | Falta | — | `QET 022EF` |
| [FS011](Fichas.md#FS011) | Manual drain filter | Falta | — | `QET 022F3` |
| [FS012](Fichas.md#FS012) | Automatic drain filter | Falta | — | `QET 022F0` |
| [FS015](Fichas.md#FS015) | Lubricator | Falta | — | `QET 022F5` |
| [FS016](Fichas.md#FS016) | Cooler | Falta | — | `QET 022EC` |
| [FS017](Fichas.md#FS017) | Air Dryer | Falta | — | `QET 022EE` |
| [FS051](Fichas.md#FS051) | Check valve | Falta | — | `QET 0232C`, `QET 0232D` |
| [FS052](Fichas.md#FS052) | Spring loaded check valve | Falta | — | `QET 0232A` |
| [FS053](Fichas.md#FS053) | Check valve with pilot control | Falta | — | `QET 02331` |
| [FS054](Fichas.md#FS054) | Spring loaded pilot-operated check valve | Falta | — | `QET 02331` |
| [FS058](Fichas.md#FS058) | Throttle valve | Falta | — | `QET 02327` |
| [FS060](Fichas.md#FS060) | Variable orifice | Falta | — | `QET 02328` |
| [FS067](Fichas.md#FS067) | Pressure reducing valve | Parcial | Base `PVP1` | `QET 022F8` |
| [FS095](Fichas.md#FS095) | Proportional pressure regulator | Falta | — | `QET 02304` |
| [FS100](Fichas.md#FS100) | Cylinder, Double-acting, with in and out Piston Rod | Parcial | Base `10505` | `QET 0240F` |
| [FS114](Fichas.md#FS114) | Pressure gauge | Falta | — | `QET 0233C` |
| [FS115](Fichas.md#FS115) | Differential pressure gauge | Falta | — | `QET 02337` |
| [FS116](Fichas.md#FS116) | Pressure indicator | Falta | — | `QET 0233D` |
| [FS119](Fichas.md#FS119) | Flow meter | Falta | — | `QET 02338`, `QET 02339` |
| [FS120](Fichas.md#FS120) | Flow meter | Falta | — | `QET 02338`, `QET 02339` |
| [FS121](Fichas.md#FS121) | Analog flow meter | Falta | — | `QET 02338` |
| [FS124](Fichas.md#FS124) | Flow sensor | Falta | — | `QET 02338` |
| [FS127](Fichas.md#FS127) | Fixed displacement pump | Direto | `HBOMB` | `QET 02139` |
| [FS128](Fichas.md#FS128) | Variable displacement pump | Falta | — | `QET 02143` |
| [FS129](Fichas.md#FS129) | Reversible pump-motor unit with two directions of flow and variable displacement volume, external drain and two directions | Falta | — | `QET 02140`, `QET 02141`, `QET 02142` |
| [FS130](Fichas.md#FS130) | Proportional adjustable pump | Falta | — | `QET 02143` |
| [FS137](Fichas.md#FS137) | Tank | Direto | `HTANQ` | `QET 020E9` |
| [FS141](Fichas.md#FS141) | Diaphragm accumulator with shutoff block | Configurável | Compor com `HACUM` + `HLIMP` · Direcional configurável de óleo | `QET 02127`, `QET 020E8` |
| [FS142](Fichas.md#FS142) | Filter | Falta | — | `QET 02145` |
| [FS143](Fichas.md#FS143) | Cooler | Falta | — | `QET 02144` |
| [FS152](Fichas.md#FS152) | 2/n Way Valve | Configurável | Direcional configurável de óleo | `QET 0211F`, `QET 02120` |
| [FS153](Fichas.md#FS153) | 3/n Way Valve | Configurável | Direcional configurável de óleo | `QET 02121`, `QET 02122` |
| [FS154](Fichas.md#FS154) | 4/n Way Valve | Configurável | Direcional configurável de óleo | `QET 02123` |
| [FS160](Fichas.md#FS160) | 3/2-way hand-lever valve | Configurável | Direcional configurável de óleo | `QET 0212E`, `QET 0212C` |
| [FS169](Fichas.md#FS169) | 4/2-way solenoid valve (i) | Direto | `HV42E` | `QET 02123` |
| [FS177](Fichas.md#FS177) | Shutoff valve | Configurável | Direcional configurável de óleo | `QET 02127`, `QET 02130` |
| [FS178](Fichas.md#FS178) | Check valve | Direto | `HRETN` | `QET 02126` |
| [FS232](Fichas.md#FS232) | 4/3-ways control valve | Falta | — | `QET 020FC` |
| [FS243](Fichas.md#FS243) | Double acting cylinder | Direto | `HCILD` | `QET 02132`, `QET 02133` |
| [FS245](Fichas.md#FS245) | Double acting cylinder with in and out piston rod and shock adsorber at stroke end | Parcial | Base `HCILD` | `QET 02131` |
| [FS246](Fichas.md#FS246) | Single acting cylinder | Direto | `HCILS` | `QET 02137` |
| [FS249](Fichas.md#FS249) | Hydraulic motor | Direto | `HMOTO` | `QET 0213A`, `QET 0213B`, `QET 0213C` |
| [FS255](Fichas.md#FS255) | Pressure switch, electronic | Parcial | Base `HPRES` | `QET 0212A` |
| [FS259](Fichas.md#FS259) | Constant voltage source | Parcial | Base `3010` · Base `3019` | `QET 002D1` |
| [FS262](Fichas.md#FS262) | Ground | Falta | — | `QET 00034` |
| [FS273](Fichas.md#FS273) | Transformer DC/DC | Falta | — | `QET 001B5` |
| [FS275](Fichas.md#FS275) | Resistor | Parcial | Base `1050` | `QET 002D9` |
| [FS276](Fichas.md#FS276) | Resistor, temperature-dependent (NTC) | Falta | — | `QET 002D5` |
| [FS277](Fichas.md#FS277) | Resistor, temperature-dependent (PTC) | Falta | — | `QET 002D8` |
| [FS278](Fichas.md#FS278) | Resistor, voltage-dependent (VDR) | Falta | — | `QET 002DA` |
| [FS279](Fichas.md#FS279) | Resistor, light-dependent (LDR) | Falta | — | `QET 002D4` |
| [FS280](Fichas.md#FS280) | Light-dependent resistor (LDR) with lamp | Falta | — | `QET 002D4`, `QET 004CF` |
| [FS282](Fichas.md#FS282) | Potentiometer | Falta | — | `QET 002D6` |
| [FS283](Fichas.md#FS283) | Double potentiometer | Falta | — | `QET 002D6` |
| [FS284](Fichas.md#FS284) | Capacitor | Falta | — | `QET 002DC` |
| [FS285](Fichas.md#FS285) | Capacitor, polarized | Falta | — | `QET 002DE` |
| [FS286](Fichas.md#FS286) | Coil | Falta | — | `QET 002E0` |
| [FS288](Fichas.md#FS288) | 1N4007, Diode | Parcial | Base `3016` | `QET 002EE` |
| [FS289](Fichas.md#FS289) | LED, red | Falta | — | `QET 002F3` |
| [FS290](Fichas.md#FS290) | LED, green | Falta | — | `QET 002F3` |
| [FS291](Fichas.md#FS291) | LED, blue | Falta | — | `QET 002F3` |
| [FS292](Fichas.md#FS292) | LED, red or green | Falta | — | `QET 002F3` |
| [FS293](Fichas.md#FS293) | Z-diode | Falta | — | `QET 002FA` |
| [FS294](Fichas.md#FS294) | BC140, NPN transistor | Falta | — | `QET 002FC` |
| [FS295](Fichas.md#FS295) | BC160, PNP transistor | Falta | — | `QET 002FF` |
| [FS298](Fichas.md#FS298) | BUZ10, N-channel MOSFET transistor | Falta | — | `QET 00302` |
| [FS299](Fichas.md#FS299) | BS250, P-channel MOSFET transistor | Falta | — | `QET 0030C` |
| [FS301](Fichas.md#FS301) | Thyristor | Falta | — | `QET 00315` |
| [FS302](Fichas.md#FS302) | Diac | Falta | — | `QET 0030E` |
| [FS303](Fichas.md#FS303) | Triac | Falta | — | `QET 00316` |
| [FS304](Fichas.md#FS304) | Photodiode | Falta | — | `QET 002F4` |
| [FS305](Fichas.md#FS305) | Photodiode with lamp | Falta | — | `QET 002F4`, `QET 004CF` |
| [FS306](Fichas.md#FS306) | Operational amplifier | Falta | — | `QET 0032A` |
| [FS307](Fichas.md#FS307) | Operational amplifier with power supply pins | Falta | — | `QET 0032C` |
| [FS308](Fichas.md#FS308) | Ohmmeter | Falta | — | `QET 0027C` |
| [FS311](Fichas.md#FS311) | Wattmeter | Falta | — | `QET 0027E` |
| [FS312](Fichas.md#FS312) | Wattmeter (3 phases) | Falta | — | `QET 0027E` |
| [FS324](Fichas.md#FS324) | Safety relay PNOZ | Falta | — | `QET 008CD` |
| [FS336](Fichas.md#FS336) | Capacitor motor | Falta | — | `QET 002DC` |
| [FS337](Fichas.md#FS337) | Capacitor motor | Falta | — | `QET 002DC` |
| [FS363](Fichas.md#FS363) | Difference amplifier | Falta | — | `QET 0032A` |
| [FS372](Fichas.md#FS372) | Difference amplifier | Falta | — | `QET 0032A` |
| [FS421](Fichas.md#FS421) | Voltmeter | Falta | — | `QET 0027D` |
| [FS422](Fichas.md#FS422) | Ammeter | Falta | — | `QET 0027B` |
| [FS428](Fichas.md#FS428) | Displacement encoder | Falta | — | `QET 0028D` |

<a id="qet"></a>
## Coleção externa do QElectroTech

O [QET.csv](QET.csv) identifica os 2.693 símbolos externos distribuídos com a aplicação. A tabela abaixo reúne apenas as referências selecionadas para comparação. Os desenhos pertencem à coleção [QElectroTech](https://qelectrotech.org/), sob [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/), convertidos para SVG e ajustados à grade conforme o manifesto local.

Mesmo quando o núcleo entende um símbolo ou permite conectá-lo, a origem continua externa. O campo `native_for_slug` indica associação por nome e `fluidsim_class_of` identifica o modelo de cálculo associado ao item de biblioteca testado. Uma associação vazia também pode exigir outras verificações.

Por exemplo, `02143` usa a classe `HBOMB`, que representa uma bomba de vazão constante. A bomba variável FS128 ainda precisa de versão própria. O trocador `02144` e o filtro `02145` usam `QPASS`, uma passagem simples. As funções de resfriamento e filtragem continuam pendentes.

Os links abrem os desenhos externos instalados. Os IDs são texto, inclusive os zeros à esquerda.

| ID QET | Desenho externo | Grupo da coleção | Fichas de comparação |
|---|---|---|---|
| `00034` | [Massa de chassis / Carcaça metálica (Aterramento)](../../simbolos/QET/ground.svg) | Alimentação de rede | FS262 |
| `001B5` | [Conversor DC/DC](../../simbolos/QET/dc-dc-converter.svg) | Converters | FS273 |
| `0027B` | [Amperímetro horizontal](../../simbolos/QET/horizontal-ammeter.svg) | Meters measuring indicators | FS422 |
| `0027C` | [Ohmímetro horizontal](../../simbolos/QET/horizontal-ohmmeter.svg) | Meters measuring indicators | FS308 |
| `0027D` | [Voltímetro horizontal](../../simbolos/QET/horizontal-voltmeter.svg) | Meters measuring indicators | FS421 |
| `0027E` | [Wattímetro horizontal](../../simbolos/QET/horizontal-wattmeter.svg) | Meters measuring indicators | FS311, FS312 |
| `0028D` | [Encoder incremental](../../simbolos/QET/incremental-encoder.svg) | Encoder | FS428 |
| `002D1` | [Fonte de tensão (novo)](../../simbolos/QET/voltage-source-new.svg) | Voltage current sources | FS259 |
| `002D4` | [Resistência dependente da luz LDR](../../simbolos/QET/light-dependent-resistor-ldr.svg) | Resistors | FS279, FS280 |
| `002D5` | [NTC](../../simbolos/QET/ntc.svg) | Resistors | FS276 |
| `002D6` | [Potenciômetro](../../simbolos/QET/potentiometer.svg) | Resistors | FS282, FS283 |
| `002D8` | [PTC](../../simbolos/QET/ptc.svg) | Resistors | FS277 |
| `002D9` | [Resistência](../../simbolos/QET/resistor.svg) | Resistors | FS275 |
| `002DA` | [Varistor](../../simbolos/QET/varistor.svg) | Resistors | FS278 |
| `002DC` | [Condensador](../../simbolos/QET/capacitor.svg) | Capacitors | FS284, FS336, FS337 |
| `002DE` | [Condensador polarizado](../../simbolos/QET/polarized-capacitor.svg) | Capacitors | FS285 |
| `002E0` | [Inductância](../../simbolos/QET/inductor.svg) | Inductors | FS286 |
| `002EE` | [Díodo](../../simbolos/QET/diode.svg) | Diodes | FS288 |
| `002F3` | [LED](../../simbolos/QET/led.svg) | Diodes | FS289, FS290, FS291, FS292 |
| `002F4` | [Fotodíodo](../../simbolos/QET/photodiode.svg) | Diodes | FS304, FS305 |
| `002FA` | [Díodo Zener](../../simbolos/QET/zener-diode.svg) | Diodes | FS293 |
| `002FC` | [Transístor bipolar npn](../../simbolos/QET/bipolar-transistor-npn.svg) | Transistors | FS294 |
| `002FF` | [Transístor bipolar PNP](../../simbolos/QET/bipolar-transistor-pnp.svg) | Transistors | FS295 |
| `00302` | [MOSFET tipo N enriquecido](../../simbolos/QET/mosfet-n-enh-type.svg) | Transistors | FS298 |
| `0030C` | [Transístor unipolar MOSFET](../../simbolos/QET/unipolar-transistor-mosfet.svg) | Transistors | FS299 |
| `0030E` | [Diac](../../simbolos/QET/diac.svg) | Thyristors | FS302 |
| `00315` | [Tiristor](../../simbolos/QET/thyristor.svg) | Thyristors | FS301 |
| `00316` | [Triac](../../simbolos/QET/triac.svg) | Thyristors | FS303 |
| `0032A` | [Amplificador operacional 3 pinos](../../simbolos/QET/operational-amplifier-3-pins.svg) | Integrated circuits | FS306, FS363, FS372 |
| `0032C` | [Amplificador operacional 5 pinos](../../simbolos/QET/operational-amplifier-5-pins.svg) | Integrated circuits | FS307 |
| `004CF` | [Lâmpada](../../simbolos/QET/lamp-2.svg) | Architectural | FS280, FS305 |
| `008CD` | [mypnoz_yh1](../../simbolos/QET/mypnoz-yh1-2.svg) | Mypnoz | FS324 |
| `020E8` | [Acumulador hidráulico](../../simbolos/QET/hydraulic-accumulator.svg) | Tanques | FS141 |
| `020E9` | [Tubagens sob o nível](../../simbolos/QET/pipings-under-level.svg) | Tanques | FS137 |
| `020FC` | [Servoválvula 4-3](../../simbolos/QET/servovalve-4-3.svg) | Actuation | FS232 |
| `0211F` | [Válvula de comando normalmente fechada 2-2](../../simbolos/QET/control-valve-normally-closed-2-2.svg) | -2 | FS152 |
| `02120` | [Válvula de comando normalmente aberta 2-2](../../simbolos/QET/control-valve-normally-open-2-2.svg) | -2 | FS152 |
| `02121` | [Válvula de comando 3-2](../../simbolos/QET/control-valve-3-2.svg) | -2 | FS153 |
| `02122` | [Válvula de comando 3-2](../../simbolos/QET/control-valve-3-2-2.svg) | -2 | FS153 |
| `02123` | [Válvula de comando 4-2](../../simbolos/QET/control-valve-4-2.svg) | -2 | FS154, FS169 |
| `02126` | [Válvula de retenção](../../simbolos/QET/check-valve.svg) | Válvulas | FS178 |
| `02127` | [Válvula manual](../../simbolos/QET/manual-valve.svg) | Válvulas | FS141, FS177 |
| `0212A` | [Pressostato](../../simbolos/QET/pressostat.svg) | Válvulas | FS255 |
| `0212C` | [Válvula de três vias](../../simbolos/QET/three-way-valve.svg) | Válvulas | FS160 |
| `0212E` | [Válvula de três vias - manual](../../simbolos/QET/three-way-valve-manual.svg) | Válvulas | FS160 |
| `02130` | [Válvula - manual](../../simbolos/QET/valve-manual.svg) | Válvulas | FS177 |
| `02131` | [Cilindros de dupla ação - haste de pistão passante](../../simbolos/QET/double-acting-cylinders-double-ended-piston-rod.svg) | Cylinders | FS245 |
| `02132` | [Cilindros de dupla ação esquerdos](../../simbolos/QET/double-acting-cylinders-left.svg) | Cylinders | FS243 |
| `02133` | [Cilindros de dupla ação direitos](../../simbolos/QET/double-acting-cylinders-right.svg) | Cylinders | FS243 |
| `02137` | [Cilindro de ação simples - retorno por mola](../../simbolos/QET/single-acting-cylinder-returned-by-spring.svg) | Cylinders | FS246 |
| `02139` | [Bomba hidráulica de cilindrada fixa](../../simbolos/QET/fixed-displacement-hydraulic-pump.svg) | Bombas | FS127 |
| `0213A` | [Motor hidráulico 1](../../simbolos/QET/hydraulic-motor-1.svg) | Bombas | FS249 |
| `0213B` | [Motor hidráulico 2](../../simbolos/QET/hydraulic-motor-2.svg) | Bombas | FS249 |
| `0213C` | [Motor hidráulico 3](../../simbolos/QET/hydraulic-motor-3.svg) | Bombas | FS249 |
| `02140` | [Bomba motor hidráulico 1](../../simbolos/QET/pump-hydraulic-motor-1.svg) | Bombas | FS129 |
| `02141` | [Bomba motor hidráulico 2](../../simbolos/QET/pump-hydraulic-motor-2.svg) | Bombas | FS129 |
| `02142` | [Bomba motor hidráulico 3](../../simbolos/QET/pump-hydraulic-motor-3.svg) | Bombas | FS129 |
| `02143` | [Bomba hidráulica de cilindrada variável](../../simbolos/QET/variable-displacement-hydraulic-pump.svg) | Bombas | FS128, FS130 |
| `02144` | [Trocador de calor água-óleo](../../simbolos/QET/water-oil-exchanger.svg) | Exchangers | FS143 |
| `02145` | [Filtro](../../simbolos/QET/filter.svg) | Filters | FS142 |
| `022E3` | [compressor de ar em geral](../../simbolos/QET/air-compressor-in-general.svg) | Geração de ar | FS002 |
| `022E4` | [Velocidade variável do compressor de ar](../../simbolos/QET/air-compressor-variable-speed.svg) | Geração de ar | FS003 |
| `022E7` | [Acumulador de ar comprimido duas conexões](../../simbolos/QET/compressed-air-accumulator-two-connections.svg) | Reservatório | FS009 |
| `022E8` | [armazenamento de ar comprimido](../../simbolos/QET/compressed-air-storage.svg) | Reservatório | FS008 |
| `022EC` | [refrigeração de ar comprimido](../../simbolos/QET/compressed-air-cooling.svg) | Tratamento | FS016 |
| `022EE` | [secador de ar comprimido](../../simbolos/QET/compressed-air-dryer.svg) | Tratamento | FS017 |
| `022EF` | [filtro de ar comprimido](../../simbolos/QET/compressed-air-filter.svg) | Tratamento | FS010 |
| `022F0` | [Filtro de ar comprimido com separação automática de água](../../simbolos/QET/compressed-air-filter-with-automatic-water-separation.svg) | Tratamento | FS012 |
| `022F3` | [Filtro de ar comprimido com separação manual de água](../../simbolos/QET/compressed-air-filter-with-manual-water-separation.svg) | Tratamento | FS011 |
| `022F5` | [lubrificador de ar comprimido](../../simbolos/QET/compressed-air-lubricator.svg) | Tratamento | FS015 |
| `022F8` | [Regulador de pressão manual](../../simbolos/QET/manual-pressure-regulator.svg) | Controle | FS067 |
| `02304` | [Ponto de ajuste analógico do controlador de pressão](../../simbolos/QET/pressure-controller-analog-setpoint.svg) | Controle | FS095 |
| `02310` | [Unidade de manutenção + filtro + separador de água + manômetro](../../simbolos/QET/maintenance-unit-filter-water-separator-manometer.svg) | Filter regulator lubricator | FS005 |
| `02327` | [Válvula de aceleração ajustável](../../simbolos/QET/adjustable-throttle-valve.svg) | Flow | FS058 |
| `02328` | [Válvula de aceleração ajustável](../../simbolos/QET/adjustable-throttle-valve-2.svg) | Flow | FS060 |
| `0232A` | [Válvula de retenção com mola](../../simbolos/QET/check-valve-with-spring.svg) | Flow | FS052 |
| `0232C` | [Válvula de retenção](../../simbolos/QET/non-return-valve.svg) | Flow | FS051 |
| `0232D` | [Válvula de retenção](../../simbolos/QET/non-return-valve-2.svg) | Flow | FS051 |
| `02331` | [Retorno de mola controlado por válvula](../../simbolos/QET/valve-controlled-spring-return.svg) | Flow | FS053, FS054 |
| `02337` | [Pressão diferencial](../../simbolos/QET/differential-pressure.svg) | Indicator | FS115 |
| `02338` | [medição de vazão](../../simbolos/QET/flow-measurement.svg) | Indicator | FS119, FS120, FS121, FS124 |
| `02339` | [Medidor de vazão integral](../../simbolos/QET/integral-flowmeter.svg) | Indicator | FS119, FS120 |
| `0233C` | [Manômetro](../../simbolos/QET/manometer.svg) | Indicator | FS114 |
| `0233D` | [Indicador de pressão](../../simbolos/QET/pressure-indicator.svg) | Indicator | FS116 |
| `0234D` | [Válvula de enchimento, operada pneumaticamente](../../simbolos/QET/filling-valve-pneumatically-operated.svg) | Pneu | FS006 |
| `0240F` | [Cilindro duplo + haste de pistão em ambos os lados](../../simbolos/QET/double-cylinder-piston-rod-on-both-sides.svg) | Cylinder tandem double | FS100 |

<a id="classes"></a>
## Classes do dicionário histórico

O indicador `simular` é um campo do dicionário de importação. Algumas classes são associadas a componentes próprios e outras só aparecem em arquivos importados. O cadastro de uma peça é confirmado na paleta.

| Classe | Conceito em português | Indicador original | Fichas relacionadas |
|---|---|---|---|
| `PPE1` | Fonte de ar comprimido | true | FS001, FS002 |
| `PRV` | Unidade de conservação | true | FS004, FS005 |
| `PVP1` | Válvula reguladora de pressão | true | FS067, FS068, FS069, FS070, FS071 |
| `PAL1` | Cilindro simples ação | true | FS096, FS097 |
| `PAL2` | Cilindro dupla ação | true | FS096, FS099, FS101, FS102, FS103 |
| `PVWM1` | Válvula 3/2 botão (repouso fechada) | true | FS032 |
| `PVWM3` | Válvula 3/2 rolete | true | FS027, FS592 |
| `PVWM8` | Válvula 5/2 seletor | true | FS035 |
| `PSG1` | Fim de curso pneumático 3/2 | true | FS027, FS031, FS592 |
| `PVWP1` | Válvula 3/2 piloto | true | FS042 |
| `PVWP3` | Válvula 5/2 piloto | true | FS044 |
| `PVWP4` | Válvula 5/2 piloto impulso | true | FS045 |
| `PVWE1` | Válvula 3/2 solenóide | true | FS036 |
| `PVWE4` | Válvula 5/2 solenóide | true | FS038 |
| `PVWE3` | Válvula 5/2 solenóide impulso | true | FS039 |
| `PVS1` | Válvula de alternância (OU) | true | FS048 |
| `PVS3` | Válvula de duas pressões (E) | true | FS050 |
| `PVS2` | Escape rápido | true | FS049 |
| `E_Y001` | Bobina / solenóide de comando | true | FS585 |
| `E_S011` | Botão impulsivo NA | true | FS460 |
| `E_S031` | Interruptor NA | true | FS463 |
| `PSW1` | Pressostato | true | FS076, FS122, FS470, FS471, FS472, FS473, FS534, FS535, FS536 |
| `PEW` | Conversor pressão → elétrico | true | FS078, FS469 |
| `PPE2` | Unidade de conservação simples | true | FS004 |
| `PAL3` | Cilindro linear | false | — |
| `R_SCHALT` | Sensor de deslocamento | false | FS590 |
| `PVWM2` | Válvula 3/2 botão (repouso aberta) | false | — |
| `PVWM6` | Válvula 3/2 batente | false | — |
| `PVWM4` | Válvula 3/2 rolete aberta | false | — |
| `PVWM5` | Válvula 3/2 rolete livre | false | — |
| `PVWM7` | Válvula 3/2 êmbolo | false | — |
| `PVWP2` | Válvula 3/2 piloto aberta | false | — |
| `PVWP5` | Válvula 5/3 piloto | false | — |
| `PVWPV` | Válvula 3/2 piloto com mola | false | — |
| `PVWE2` | Válvula 3/2 solenóide aberta | false | — |
| `PVWE5` | Válvula 5/3 solenoide, centro fechado | true | FS040, FS041 |
| `PVS4` | Estrangulamento com retenção | true | FS051, FS061, FS062 |
| `PVG1` | Válvula de pressão | false | FS085 |
| `PVG1V` | Válvula de vácuo | false | FS084 |
| `PVG2` | Temporizador pneumático NF | true | FS064, FS086 |
| `PVG3` | Temporizador pneumático NA | true | FS065, FS087 |
| `PG1` | Estágio de passo A | false | FS088 |
| `PG2` | Estágio de passo B | false | FS089 |
| `PAZ1` | Contador pneumático | false | FS063 |
| `PAV1` | Gerador de vácuo | true | FS079, FS080, FS081, FS082 |
| `PVS5` | Retenção com alívio | false | — |
| `PSG2` | Sensor reflexivo | false | — |
| `152841` | Manômetro | false | FS069, FS114, FS123, FS435 |
| `PAV1S` | Ventosa | false | FS082 |
| `PAR2` | Motor pneumático | true | FS107, FS108 |
| `PAR1b` | Motor de giro | false | — |
| `lampe` | Lâmpada | false | FS423 |
| `hupe` | Sirene | false | FS427 |
| `pol1` | Polo 0 | true | FS408 |
| `pol2` | Polo + | true | FS409 |
| `Generator` | Gerador de sinal | true | FS410, FS411 |
| `VMeter` | Voltímetro | true | FS421 |
| `LoopController` | Controlador de malha | true | FS497 |
| `LoopControllerPID` | Controlador PID | true | FS496 |
| `E_S032` | Interruptor NF | false | FS462 |
| `E_S033` | Interruptor comutador | false | FS464 |
| `E_S012` | Botão impulsivo NF | false | FS459 |
| `E_S013` | Botão impulsivo comutador | false | FS461 |
| `text` | Texto | false | — |
| `ELW` | Conversor elétrico → pressão | false | — |
| `E_S001` | Contato de relé NA | false | FS441 |
| `E_S002` | Contato de relé NF | false | FS440 |
| `E_S003` | Contato de relé comutador | false | FS442, FS509 |
| `E_P010` | Bobina contadora | false | FS483, FS544 |
| `E_K001` | Bobina de relé | false | FS479 |
| `E_K007` | Bobina temporizada à desconexão | false | FS482 |
| `E_K008` | Bobina temporizada à energização | false | FS481, FS542 |
| `E_B002` | Sensor indutivo | false | FS476, FS538 |
| `E_B003` | Sensor capacitivo | false | FS477, FS539 |
| `E_B008` | Sensor óptico | false | FS478, FS540 |
| `E_B001` | Sensor magnético | false | FS475, FS537 |

<a id="legado"></a>
## Tipos retirados

Esses identificadores preservam projetos antigos e estão fora da contagem da paleta ativa. A aproximação indica interesse histórico. Exige nova verificação de bornes e lógica.

| Tipo | Peça antiga | Referência aproximada |
|---|---|---|
| `10000` | Porta Lógica AND (&amp;) | FS553 |
| `10010` | Porta Lógica OR (&gt;=1) | FS557 |
| `10020` | Porta Lógica NAND | FS555 |
| `10030` | Porta Lógica NOR | FS558 |
| `10056` | Porta Lógica Inversora (NOT) | FS560 |
| `10057` | Porta Lógica XOR (=1) | FS559 |
| `10080` | Flip-Flop Biestável RS | FS566 |
| `10081` | Divisor Binário (Flip-Flop T) | — |
| `10082` | Temporizador Lógico ao Trabalho (TON) | FS562 |
| `10097` | Temporizador Lógico Pulso Conexão (TP) | FS568 |
| `10083` | Temporizador Lógico ao Desligar (TOF) | FS563 |
| `10084` | Temporizador Intermitente Lógico | FS572 |
| `10085` | Gerador de Pulsos / Clock Lógico | FS573 |
| `10079` | Contador Lógico Crescente (CTU) | — |
| `10091` | Contador Lógico Ascendente/Descendente (CTUD) | — |
| `10093` | Contador Binário 4 bits Crescente (0..15) | — |
| `10094` | Contador Binário 4 bits Decrescente (15..0) | — |
| `10098` | Contador Binário 4 bits ASC/DES | — |
| `10099` | Contador de Décadas BCD 4 bits (0..9) | — |
| `10096` | Decodificador BCD -&gt; 7 Segmentos | — |
| `10088` | Display Numérico BCD (4 bits) | — |
| `10089` | Display 7 Segmentos (a..g + dp) | — |
| `10090` | Preselector Numérico BCD (0..9) | — |
| `10086` | Entrada Lógica de Teste (Prueba 0/1) | — |
| `10087` | Indicador Lógico (Visualiza 0/1) | — |
| `10050` | Contato Ladder NA -\[ \]- | — |
| `10051` | Contato Ladder NF -\[/\]- | — |
| `10052` | Contato Ladder Borda Ascendente -\[P\]- | — |
| `10053` | Contato Ladder Borda Descendente -\[N\]- | — |
| `10092` | Contato Ladder First Scan (1º Ciclo) | — |
| `10060` | Bobina Ladder Asignar -( )- | — |
| `10061` | Bobina Ladder Set -(S)- | — |
| `10062` | Bobina Ladder Reset -(R)- | — |
| `10100` | GRAFCET Etapa Inicial | — |
| `10101` | GRAFCET Etapa | FS575 |
| `10102` | GRAFCET Transição | FS576 |
| `10103` | GRAFCET Ação Associada | FS577 |
| `10104` | GRAFCET Divergência em E (=) | FS578 |
| `10105` | GRAFCET Convergência em E (=) | — |
| `10106` | GRAFCET Linha de Enlace | — |
| `10107` | GRAFCET Enlace de Entrada (Destino) | — |
| `10108` | GRAFCET Enlace de Saída (Origem) | — |
| `10109` | GRAFCET Divergência em OU (-) | — |
| `10110` | GRAFCET Convergência em OU (-) | — |
| `10111` | GRAFCET Macro Etapa | FS579 |
| `10112` | GRAFCET Conector Bifurcação Y | — |
| `10200` | Tabela de Entradas (I) | FS545 |
| `10201` | Tabela de Saídas (Q) | FS546 |
| `10202` | CLP Siemens LOGO! 8 (24RCE) | FS561 |
| `10214` | Módulo Expansão LOGO! DM8 (4DI/4DO) | — |
| `10203` | CLP Siemens S7-1200 CPU 1214C (14DI/10DO) | — |
| `10215` | Módulo S7-1200 SM 1223 (8DI/8DO) | — |
| `10204` | Módulo Entrada Digital PLC (8DI) | — |
| `10205` | Módulo Saída Digital PLC (8DO) | — |
| `10206` | CPU PLC Digital | — |
| `10207` | Fonte Alimentação PLC 24VCC | — |
| `10208` | Módulo I/O Digital Misto PLC (4DI/4DO) | — |
| `10209` | CLP Siemens S7-1500 CPU | — |
| `10210` | Módulo Siemens S7-1500 (8DI/8DO) | — |
| `10211` | Estação Remota Siemens ET-200 | — |
| `10212` | Módulo Siemens ET-200 8DI | — |
| `10213` | Módulo Siemens ET-200 8DO | — |
| `10220` | Placa Microcontroladora Arduino UNO | — |
