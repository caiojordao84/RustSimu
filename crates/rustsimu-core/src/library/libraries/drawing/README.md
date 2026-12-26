# Um desenho de fora

Lê um SVG feito noutro programa e escreve-o só com as formas que a folha, a simulação e as exportações conhecem.

Não grava nada: quem guarda o desenho é `../store.rs`.

| Ficheiro | O que tem |
|---|---|
| `fit.rs` | Encaixar um desenho de fora na nossa grelha, pelos bornes |
| `reader.rs` | Ler um SVG de fora: grupos, caminhos, tracejados e textos |
| `runs.rs` | Curvas e linhas seguidas passadas a formas simples |
| `text.rs` | Os textos de um desenho: onde ficam e o contorno das letras |
| `write.rs` | Escrever as formas de um desenho em SVG |
