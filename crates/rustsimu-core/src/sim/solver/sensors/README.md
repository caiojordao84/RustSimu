# A parte elétrica dos sensores de medida

Faz parte de [`sensors.rs`](../sensors.rs). A parte que mede está em
[`sim/fluids/sensors.rs`](../../fluids/sensors.rs).

| Ficheiro | O que tem |
|---|---|
| `compare.rs` | O conversor de sinais: a tensão que entra, os limites e o tempo de comutação |
| `feed.rs` | O consumo, a alimentação mínima e as saídas de cada sensor na rede da folha |
| `link.rs` | A leitura que cada parte elétrica recebe, pela TAG e pelo local da folha |
| `pairs.rs` | Que parte elétrica é de que peça, no projeto todo e sem simular: para a verificação e para mudar o nome |

Um passo da folha: `link` traz as leituras, `feed` põe as saídas na rede, o ar e o óleo avançam, `link`
traz as leituras novas, `compare` vê a entrada dos conversores e `show` escreve as marcas do desenho.
