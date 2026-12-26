# Ler o SVG de uma peça

Do ficheiro às formas que a folha pinta, com os bornes na grelha e os estados que se compõem.

Escolher o ficheiro é de `../drawing.rs`.

| Ficheiro | O que tem |
|---|---|
| `parse.rs` e [`parse/`](parse/README.md) | Ler um SVG: formas, caminhos, arcos e bornes |
| `states.rs` | Os estados que se compõem a partir do desenho em repouso |
| `terminals.rs` | Os bornes de um desenho de fora na nossa grelha, e os traços que o ligam a eles |
