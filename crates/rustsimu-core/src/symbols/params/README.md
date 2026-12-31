# Os ajustes e as falhas de cada família

Uma tabela por família de peças: cada linha diz a peça, as fichas que ela cumpre, os ajustes e as falhas. O que se faz com eles está em [`params.rs`](../params.rs).

As chaves vão para os projetos e não mudam. A faixa e o valor inicial são os da ficha, e o teste `pecas` confere-os com o [`Fichas.md`](../../../../../Docs/Component-Library-RustSimu/Fichas.md) ou, nas peças só nossas, com o [`Fichas-Proprias.md`](../../../../../Docs/Component-Library-RustSimu/Fichas-Proprias.md).

**Usa:** nada, além dos tipos de `params.rs`.

| Ficheiro | O que tem |
|---|---|
| `actuators.rs` | Os atuadores de ar: cilindros, motores, rotativos e músculos |
| `air.rs` | As chaves que várias peças de ar têm, e a forma de declarar um número |
| `blocks.rs` | Os blocos de válvulas de ar: pressões de comutação, reservatórios, posições iniciais e tempos |
| `commands.rs` | Botões e interruptores de comando |
| `electric.rs` | Fontes de tensão, fases, geradores e ligações elétricas |
| `flow.rs` | O bloqueio, o caudal, a pressão e a comutação do ar: retenções, estranguladores, reguladoras, contadores e pressostatos |
| `control.rs` | Os ajustes das peças de controlo: os ganhos, os tempos, os limites e a histerese |
| `instruments.rs` | Os aparelhos de medida elétricos, o cronómetro e os sensores de força e Hall |
| `lamps.rs` | O sinaleiro, as lâmpadas e os zumbadores, com as avarias dos filamentos |
| `machines.rs` | As máquinas de contínua e universais e a bancada: a placa, a carga do veio e a inércia |
| `mains.rs` | As alimentações com vários condutores, a ponte retificadora, o transformador trifásico e a fonte trifásica, que não têm ficha |
| `meters.rs` | Os medidores de ar: manómetros, indicador de pressão e medidores de vazão |
| `native.rs` | Os atuadores com a eletroválvula embutida: a válvula, os reguladores de velocidade e o que cada um move |
| `oil_actuators.rs` | Os atuadores de óleo: cilindros, simuladores de carga, motor e rotativo, com os atritos e as cargas de cada sentido |
| `oil_flow.rs` | O bloqueio e a pressão do óleo: molas, faixas, resistências, áreas e cursos |
| `oil_meters.rs` | Os medidores de óleo: manómetros, indicador de pressão e medidores de vazão |
| `oil_regulators.rs` | O caudal do óleo: bocais, orifícios, reguladoras, divisores e a válvula de lavagem |
| `oil_supply.rs` | O que dá, guarda e trata o óleo |
| `oil_values.rs` | Os números que as peças de óleo tinham no valor («10 l/min», «40/25x200 30 bar») até haver ajustes |
| `oil_valves.rs` | Válvulas direcionais de óleo: a resistência, as forças do carretel, as falhas, e o que valiam nos projetos antigos |
| `passives.rs` | Resistências, termístores, varístor, LDR, potenciómetros e fusíveis |
| `semiconductors.rs` | Díodos, LED, transístores, optoacoplador e fonte de corrente, e os valores típicos de cada tipo e de cada cor |
| `proportional.rs` | Os proporcionais: válvulas, reguladoras e bomba, cartão de valores pedidos, solenoides e amplificadores |
| `sensors.rs` | Os sensores de medida: a escala da saída contínua, os limites das saídas de comutação e a alimentação |
| `supply.rs` | A alimentação e o tratamento do ar: fontes, compressores, reservatórios, filtros e unidades |
| `vacuum.rs` | O vácuo: a curva dos geradores, o que a ventosa segura e as molas da economizadora |
| `valves.rs` | Válvulas direcionais de ar: caudal, tempos, forças, áreas e falhas |
| `tests.rs` | Ler, escrever e limitar um ajuste, e as falhas que se excluem |
| `ruler.rs` | A régua de distâncias: em que lugar do cilindro fica, e o nome, o início e o fim de cada marca |
