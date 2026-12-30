# Os ensaios das direcionais de óleo

O que [`direcionais_oleo.rs`](../direcionais_oleo.rs) corre em cada válvula. Uma válvula nova é uma linha nesse ficheiro: que vias se juntam em cada posição, quem a comanda e onde tem molas.

| Ficheiro | O que tem |
|---|---|
| `circuito.rs` | A válvula montada entre bombas e mangueiras, quem a comanda, e a conta à parte das pressões e do óleo em cada via |
| `ensaios.rs` | O que se prova em todas: caminhos nos dois sentidos, resistência, forças, tempos, tensão, posição mantida e avarias |
| `outros.rs` | O que só uma configurável tem: quatro posições, pilotagem a óleo e servopilotagem |
| `folha.rs` | A folha de prova, para experimentar todas no programa |
