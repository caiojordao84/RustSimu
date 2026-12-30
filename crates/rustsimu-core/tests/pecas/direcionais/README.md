# Os ensaios das direcionais

O que [`direcionais.rs`](../direcionais.rs) corre em cada válvula. Uma válvula nova é uma linha nesse ficheiro: que saídas têm ar em cada posição, quem a comanda, onde tem molas e por onde descarrega.

| Ficheiro | O que tem |
|---|---|
| `circuito.rs` | A válvula montada com a alimentação, um reservatório em cada saída e quem a comanda |
| `ensaios.rs` | O que se prova em todas: caminhos, escapes, forças e áreas, tempos, caudal, tensão e avarias |
| `folha.rs` | A folha de prova, para experimentar todas no programa |

Os tempos de encher e de esvaziar vêm de uma integração feita à parte (ISO 6358, passos de 1 µs), escrita na tabela de `Valve::flow`.
