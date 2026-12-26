# A simulação

Um passo de cada vez: que fios têm tensão, que peças atuam, que contactos mudam e o que dispara. O ar e o óleo são calculados na crate [`fluidos`](../../../fluidos/README.md).

Não muda o projeto, só o estado. Não desenha: a cor e a posição de uma peça saem do estado, em `symbols/state.rs`.

**Usa:** `text`, `model`, `symbols`.

| Ficheiro | O que tem |
|---|---|
| `actuators.rs` | Os atuadores elétricos e eletropneumáticos nativos (`10500..=10509` e `10550`) |
| `cache.rs` | A rede da folha guardada entre passos: só se refaz quando um fio ou uma peça muda |
| `commands.rs` | O que se pode premir numa folha durante a simulação, e a leitura curta do estado dos aparelhos |
| `detectors.rs` | Os detetores industriais (`7500..=7600`): o que os aciona e a saída deles |
| `drives.rs` e [`drives/`](drives/README.md) | Eletrónica de potência: arrancadores, variadores, controladores de passo e relés eletrónicos |
| `fluids.rs` e [`fluids/`](fluids/README.md) | O ar e o óleo da folha: leva-os ao cálculo (crate `fluidos`) e traz de volta o que mudou |
| `graph.rs` | A rede elétrica da folha: que bornes e que fios se tocam |
| `motors.rs` e [`motors/`](motors/README.md) | Os motores elétricos (1000–1012) e o travão que os segura (1009) |
| `rules.rs` e [`rules/`](rules/README.md) | As regras de cada tipo de peça: se conduz, se protege, como se comanda e quando dispara |
| `solver.rs` e [`solver/`](solver/README.md) | Um passo da simulação: a tensão em cada fio, as peças que ela atua e os contactos que mudam |
| `timers.rs` | Os temporizadores: atraso ao ligar, atraso ao desligar e intermitente |
