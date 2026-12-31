# A rede de ar e de óleo

As partes de [`rede.rs`](../rede.rs).

| Ficheiro | O que tem |
|---|---|
| `caudal.rs` | O caudal por uma passagem: o do ar pela ISO 6358, e o do óleo pela raiz da diferença de pressão |
| `embolo.rs` | O êmbolo de um cilindro: a força das duas câmaras contra a mola, o atrito e a carga |
| `liquido.rs` | O óleo na rede: quanto cede com a pressão, a queda numa passagem e o gás de um acumulador |
| `proporcional.rs` | O que abre aos poucos: o carretel com a área de cada aresta, a redutora com um ajuste que muda e a bomba de cilindrada comandada |
| `rotor.rs` | Um motor de ar ou de óleo: gira com a diferença de pressão e leva o que o empurra de um lado para o outro |
| `sistema.rs` | Um passo da rede: as pressões com que o que entra em cada volume é o que ele ganha |
