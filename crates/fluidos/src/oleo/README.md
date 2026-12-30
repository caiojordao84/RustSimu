# O óleo

As partes de [`oleo.rs`](../oleo.rs).

A conta das pressões e dos caudais está em [`rede/`](../rede/README.md), e o ar em [`motor/`](../motor/README.md).

| Ficheiro | O que tem |
|---|---|
| `montagem.rs` | O que cada peça de óleo põe na rede, e o que lê dela no fim do passo |
| `alimentacao.rs` | O que dá óleo ao circuito: bombas, motores, fugas e permutadores |
| `atuadores.rs` | Os atuadores de óleo: cilindros, rotativos de dois batentes e simuladores de carga |
| `calor.rs` | A temperatura do óleo, que só se calcula se houver uma peça que a mude |
| `pecas.rs` | As peças de um circuito de óleo, com o que se lê e o que se muda em cada uma |
| `valvulas.rs` | As válvulas direcionais de óleo mais usadas, prontas a pôr num circuito |
