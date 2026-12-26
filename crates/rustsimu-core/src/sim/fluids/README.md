# O ar e o óleo da folha

Passa as peças e os tubos ao cálculo, e traz de volta o movimento, as pressões e os contactos.

A ligação à parte elétrica faz-se pela TAG: `1Y1` comanda `1V1`, também noutra folha.

As contas não estão aqui: são da crate [`fluidos`](../../../../fluidos/README.md).

| Ficheiro | O que tem |
|---|---|
| `air.rs` | As peças de ar da folha, no cálculo |
| `commands.rs` | O que comanda as válvulas e as bombas: bobinas, a mão, a came e a pressão dos pilotos |
| `cylinders.rs` | Onde está cada cilindro, e os contactos que ele, o ar e os motores fecham |
| `links.rs` | Que bobina comanda cada solenoide e que cilindro toca em cada válvula, pelas TAGs |
| `motor.rs` | Montar o cálculo de ar e óleo a partir da folha |
| `oil.rs` | As peças de óleo da folha, no cálculo e de volta |
| `readback.rs` | O estado das peças de ar e de óleo de volta à folha: as hastes, os carretéis, os contactos |
| `reading.rs` | O que se lê ao passar o rato por uma peça de ar ou de óleo |
| `tubes.rs` | O que cada tubo da folha leva: ar, óleo, vácuo ou os dois por engano |
