# A simulação

Um passo de cada vez: que fios têm tensão, que peças atuam, que contactos mudam e o que dispara. O ar e o óleo são calculados na crate [`fluidos`](../../../fluidos/README.md).

Não muda o projeto, só o estado. Não desenha: a cor e a posição de uma peça saem do estado, em `symbols/state.rs`.

**Usa:** `text`, `base`, `model`, `symbols`.

| Ficheiro | O que tem |
|---|---|
| `actuators.rs` | O atuador linear elétrico (`10550`). Os de ar com eletroválvula estão em `fluids/native.rs` |
| `cache.rs` | A rede da folha guardada entre passos: só se refaz quando um fio ou uma peça muda |
| `commands.rs` | O que se pode premir numa folha durante a simulação, e a leitura curta do estado dos aparelhos |
| `detectors.rs` | Os detetores industriais (`7500..=7600`): o que os aciona e a saída deles |
| `drives.rs` e [`drives/`](drives/README.md) | Eletrónica de potência: arrancadores, variadores, controladores de passo e relés eletrónicos |
| `fluids.rs` e [`fluids/`](fluids/README.md) | O ar e o óleo da folha: leva-os ao cálculo (crate `fluidos`) e traz de volta o que mudou |
| `graph.rs` | A rede elétrica da folha: que bornes e que fios se tocam |
| `instruments.rs` e [`instruments/`](instruments/README.md) | Os aparelhos de medida: voltímetro, wattímetro, osciloscópio, ohmímetro, capacímetro e cronómetro |
| `measures.rs` e [`measures/`](measures/README.md) | O que se lê da rede elétrica: a tensão, a corrente e a potência de cada peça |
| `motors.rs` e [`motors/`](motors/README.md) | Os motores elétricos (1000–1016), o travão que os segura (1009) e a bancada (1017) |
| `rules.rs` e [`rules/`](rules/README.md) | As regras de cada tipo de peça: se conduz, se protege, como se comanda e quando dispara |
| `solver.rs` e [`solver/`](solver/README.md) | Um passo da simulação: a tensão em cada fio, as peças que ela atua e os contactos que mudam |
| `start.rs` | O estado com que cada peça começa a simulação |
| `timers.rs` | Os temporizadores: atraso ao ligar, atraso ao desligar e intermitente |
