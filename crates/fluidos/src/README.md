# O cálculo

Cada tubo é um nó, e uma válvula é a tabela das vias que liga em cada posição. O ar e o óleo partilham os nós, mas são calculados em separado.

É para ensinar: o óleo é calculado em regime permanente, sem fugas nem golpes de aríete.

| Ficheiro | O que tem |
|---|---|
| `contrato.rs` | Os tipos do cálculo: o estado de um nó, o pistão e a válvula com a tabela das suas vias |
| `lib.rs` | O cálculo do ar comprimido e do óleo: que tubos têm pressão, quanto caudal passa e para onde andam os cilindros |
| `motor.rs` e [`motor/`](motor/README.md) | O cálculo de um circuito, passo a passo: o ar, o óleo e o que os comanda |
| `oleo.rs` e [`oleo/`](oleo/README.md) | Circuito de óleo: caudal, pressão e retorno ao reservatório |
