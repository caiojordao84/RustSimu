# O cálculo

Cada ponta de tubo é um nó, e uma válvula é a tabela das vias que liga em cada posição. O ar e o óleo partilham os nós, mas cada um tem a sua rede.

É para ensinar. Os dois enchem volumes com o tempo, a temperatura constante, pela mesma conta; o óleo quase não cede. Não há golpes de aríete.

| Ficheiro | O que tem |
|---|---|
| `contrato.rs` | Os tipos do cálculo: o estado de um nó, o pistão e a válvula com a tabela das suas vias |
| `lib.rs` | O cálculo do ar comprimido e do óleo: que tubos têm pressão, quanto caudal passa e para onde andam os cilindros |
| `motor.rs` e [`motor/`](motor/README.md) | O cálculo de um circuito, passo a passo: o ar, o óleo e o que os comanda |
| `oleo.rs` e [`oleo/`](oleo/README.md) | Circuito de óleo: caudal, pressão e retorno ao reservatório |
| `rede.rs` e [`rede/`](rede/README.md) | O ar ou o óleo numa rede de volumes: cada um tem uma pressão, e enche ou esvazia pelas passagens |
