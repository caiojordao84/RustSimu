# A rede no tempo

Resolve uma rede passo a passo, com bobinas, condensadores, díodos, semicondutores e transformadores, e os veios que os motores fazem rodar. Não conhece a folha: recebe nós e ramos.

| Ficheiro | O que tem |
|---|---|
| `circuit.rs` e [`circuit/`](circuit/README.md) | Os nós, os ramos e o passo no tempo |
| `curves.rs` | As curvas dos semicondutores: a corrente e a inclinação em cada ponto |
| `devices.rs` | As peças feitas de várias curvas: díodo com resistência, MOSFET, IGBT, optoacoplador e fonte de corrente |
| `factors.rs` | A eliminação de Gauss de uma matriz, guardada para se usar outra vez |
| `heat.rs` | As resistências que mudam com o calor, a tensão ou a luz: termístores, varístor e LDR |
| `memory.rs` | As peças que se lembram do passo anterior: tirístor, TRIAC, DIAC, unijunção, operacional e filamento de uma lâmpada |
| `shaft.rs` | O que gira: a carga e o atrito de um veio, e as máquinas de contínua, série e universais |
| `windings.rs` | As máquinas de campo girante: indução, síncrona, monofásica e de passo, com o interruptor centrífugo |
