# O ar e o óleo da folha

Passa as peças e os tubos ao cálculo, e traz de volta o movimento, as pressões e os contactos.

A ligação à parte elétrica faz-se pela TAG: `1Y1` comanda `1V1`, também noutra folha.

As contas não estão aqui: são da crate [`fluidos`](../../../../fluidos/README.md).

| Ficheiro | O que tem |
|---|---|
| `actuators.rs` | Os atuadores de ar da folha, no cálculo e de volta: cilindros, motores, rotativos e músculos |
| `air.rs` | As peças de ar da folha, no cálculo |
| `blocks.rs` | Os blocos de válvulas da folha, no cálculo e de volta: comutadas, temporizadores, módulos de passo, sequenciador, bimanual e redundantes |
| `commands.rs` | O que comanda as válvulas e as bombas: bobinas, a mão, a came e a pressão dos pilotos |
| `cylinders.rs` | Onde está cada cilindro, e os contactos que ele, o ar e os motores fecham |
| `flow.rs` | O bloqueio, o caudal, a pressão e a comutação do ar da folha, no cálculo e de volta |
| `links.rs` | Que bobina comanda cada solenoide e que cilindro toca em cada válvula, pelas TAGs |
| `meters.rs` | Os medidores de ar da folha: o que põem no cálculo e o que leem dele |
| `motor.rs` | Montar o cálculo de ar e óleo a partir da folha |
| `native.rs` | Os atuadores com a eletroválvula embutida (`10500` a `10509`), no cálculo e de volta |
| `oil.rs` | As peças de óleo da folha, no cálculo e de volta |
| `oil_actuators.rs` | Os atuadores de óleo da folha, no cálculo e de volta: cilindros, simuladores de carga, motor e rotativo |
| `oil_flow.rs` e [`oil_flow/`](oil_flow/README.md) | O bloqueio e a pressão do óleo: retenções, limitadoras, contrabalanço, sequência, prioridade, redutoras, compensadores, cartuchos e o pressostato |
| `oil_meters.rs` | Os medidores de óleo da folha: o que põem no cálculo e o que leem dele |
| `oil_regulators.rs` | O caudal do óleo da folha: bocais, orifícios, reguladoras, divisores e a válvula de lavagem |
| `oil_supply.rs` e `oil_supply/` | O que dá, guarda e trata o óleo: bombas, unidades, centrais, direções, acumuladores, filtros e distribuidores |
| `proportional.rs` e [`proportional/`](proportional/README.md) | Os proporcionais: válvulas, reguladoras e bomba, à medida do que o amplificador com a TAG delas pede, e as duas de alavanca |
| `readback.rs` | O estado das peças de ar e de óleo de volta à folha: as hastes, os carretéis, os contactos |
| `reading.rs` | O que se lê ao passar o rato por uma peça de ar ou de óleo |
| `sensors.rs` | Os sensores de medida da folha: o que leem do ar e do óleo, e o que isso é nas saídas deles |
| `treatment.rs` | A alimentação e o tratamento do ar da folha, no cálculo e de volta |
| `tubes.rs` | O que cada tubo da folha leva: ar, óleo, vácuo ou os dois por engano |
| `vacuum.rs` | Os geradores de vácuo, a ventosa e a economizadora da folha, no cálculo e de volta |
| `valves.rs` | As direcionais de ar da folha, no cálculo: forças, tempos e avarias |
| `held.rs` | O que os cilindros já deixam atuado antes de a simulação começar, para a folha parada o mostrar |
