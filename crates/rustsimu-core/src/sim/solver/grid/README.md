# A conta da rede

As tensões e as correntes da folha, em contínua e em alternada, pelas propriedades das peças. É ela que decide se uma lâmpada acende e se uma bobina atrai.

1. Os nós ligados por fios e contactos fechados são um só ponto.
2. As fontes ligadas entre si dão a tensão umas das outras: duas de 12 V em série são 24 V. Duas tensões diferentes no mesmo ponto são um conflito, com as duas peças.
3. Nos pontos que sobram, a soma das correntes é zero.

Uma fonte sem ligação ao zero da folha tem o seu próprio zero, e a tensão entre duas ilhas não se sabe. Onde a conta não chega (a saída de um variador, uma onda longa de mais), vale a cor dos fios, como antes.

| Ficheiro | O que tem |
|---|---|
| `block.rs` | Um bloco da rede: as incógnitas que dependem umas das outras, e a conta delas com fasores |
| `chips.rs` e [`chips/`](chips/README.md) | Os semicondutores, a fonte de corrente, as lâmpadas que aquecem e a corrente de ensaio de um aparelho: a curva de cada um pelos ajustes, os caminhos por onde a corrente passa e quais conduzem |
| `controls.rs` | As peças de controlo na rede da folha: os blocos, o PID e a placa de estado |
| `machines.rs` e [`machines/`](machines/README.md) | Os motores de contínua e universais, a bancada de ensaio e os veios que os unem |
| `parts.rs` e [`parts/`](parts/README.md) | O que cada peça é para a conta: uma resistência, uma carga, um condensador, uma bobina ou um transformador, e a tensão com que uma carga trabalha |
| `rig.rs` | A montagem de um bloco no motor que o resolve no tempo, e o salto por muitos períodos iguais |
| `solve.rs` e [`solve/`](solve/README.md) | A conta, a corrente das fontes e a cor dos fios depois de uma resistência |
| `timed.rs` | O que se segue no tempo, e o que os aparelhos querem ver ponto a ponto: semicondutores, duas frequências, bobinas e condensadores. Guarda-se o valor médio, o eficaz, a potência e a energia no fim do passo |
| `tests.rs` | Provas das fontes ligadas entre si e dos pontos sem fonte |
