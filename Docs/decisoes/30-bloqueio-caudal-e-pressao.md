# As pressões abrem e fecham estas válvulas

**Decidido em** 27/12/2026. O utilizador aprovou os desenhos no mesmo dia, com as vias novas da `PVS2` e da `PVP1` e os arcos corrigidos na `PVS4`, `PVG2` e `PVG3`.

## O que se decidiu

- **Quem abre é a diferença de pressões, sem carretel:** retenções, OU, E, escape rápido, reguladoras e compensadores decidem em cada instante do cálculo, e não um passo depois.
- **Uma mola perde pressão:** o que chega à saída é a entrada menos a pressão de abertura.
- **Os pilotos têm uma relação de áreas.** O 12 abre a retenção nos dois sentidos; o 10 fecha-a.
- **Uma reguladora fecha aos poucos,** ao longo de uma faixa abaixo do ajuste. Com consumo, a pressão desce um pouco; sem ele, volta ao ajuste. As de três vias deitam fora o que há a mais; as de duas não têm por onde.
- **Um compensador compara as vias 3 e 4.** Com a 3 na saída, o de fecho é uma reguladora; com a 3 na entrada, o de abertura é uma válvula de sequência.
- **O contador desconta** até zero e fica aberto até ao rearme, pela via 10 ou à mão.
- **O temporizador conta com ar no sinal,** e recomeça se ele faltar: o fechado conta desde o ar na via 1, o aberto desde o ar na 10.
- **O pressostato fecha no ajuste e abre no ajuste menos a histerese.** O vacuostato é o mesmo aparelho ao contrário, e o conversor compara duas pressões.
- **As que têm uma seta de regular** mudam-se com a simulação a correr, na janela que os variadores já tinham.
- **A `PVG2` e a `PVG3` ficam,** porque o tempo delas sai do depósito. As fichas FS064 e FS065 têm peças próprias, com o tempo em segundos.
- **Um bocal pode soprar para a sala:** a saída solta não dá aviso.

## O que se assumiu

As fichas não dão estes números:

| | |
|---|---|
| Piloto do contador e dos temporizadores | Conta a partir de 1,5 bar; o impulso do contador acaba abaixo de 1 bar |
| Sensor de anel | Jato de 10 l/min contra um anel de 100 livre, ou de 1 com um objeto |
| Peças já colocadas em projetos antigos | Ficam com a abertura e a pressão que tinham |

## O que ficou de fora

- O tempo que a esfera ou a membrana demoram a mexer-se.
- O ar que um piloto gasta.
- Os restantes ajustes da `PVG2` e da `PVG3`, que vêm com as fichas FS086 e FS087.

## Onde se vê

`crates/fluidos/src/motor/{passagens,retencao,comandos}.rs`; `sim/fluids/flow.rs`, `symbols/pneu/bloqueio.rs` e `symbols/params/flow.rs` no núcleo; as provas em `tests/pecas/bloqueio.rs` e `tests/pecas/pressao.rs`, contra uma conta feita à parte.
