# A parte elétrica das proporcionais

Do pedido em tensão até à força no carretel. O carretel, as passagens, os reguladores e a bomba estão na crate `fluidos`, em `rede/proporcional.rs`. À válvula, o pedido chega pela TAG (`SimState::drives`).

| Ficheiro | O que tem |
|---|---|
| `amplifier.rs` | O amplificador de um ou dois canais: a corrente máxima, o salto inicial e a saída para a bobina |
| `card.rs` | O cartão de valores pedidos, com as rampas |
| `sheet.rs` | As peças da folha: o que fazem à rede, o que pedem às válvulas e o que se vê nelas |
| `solenoid.rs` | A força de dois solenoides contra a mola |
