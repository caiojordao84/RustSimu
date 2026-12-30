# O estado dos aparelhos de medida

O valor que cada aparelho mostra, a energia, o tempo e o traço. Não conhecem a folha nem o relógio do computador: recebem leituras com o tempo da simulação.

**Usa:** `model::network`.

| Ficheiro | O que tem |
|---|---|
| `counters.rs` | A energia em joules e em Wh, e o cronómetro |
| `gauge.rs` | O voltímetro e o amperímetro, com o valor médio e os eficazes, e as potências do wattímetro |
| `ohms.rs` | O que mostram o ohmímetro, a continuidade e o capacímetro |
| `scope.rs` | O osciloscópio: amostras, disparo, dois canais e o que se mede no traço |
