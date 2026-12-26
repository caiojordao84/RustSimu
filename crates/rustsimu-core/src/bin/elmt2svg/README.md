# Conversor de elementos

Passa elementos do QElectroTech (`.elmt`) para uma biblioteca de símbolos nossa: um `.svg` por elemento e uma entrada no `biblioteca.toml`.

```bash
cargo run -p rustsimu-core --bin elmt2svg -- <pasta>
```

É uma ferramenta de quem desenvolve: não vai nos pacotes nem tem janela.

| Ficheiro | O que tem |
|---|---|
| `bornes.rs` | Os bornes de um elemento e o nome que cada um tem |
| `element.rs` | Um `.elmt` do QElectroTech passado a SVG, com os bornes a 48 px uns dos outros |
| `figures.rs` | As figuras e os textos de um `.elmt`, uma etiqueta de SVG por cada |
| `kind.rs` | O que cada elemento é na simulação, pelas palavras com que os elementos do QElectroTech se chamam |
| `main.rs` | Converte elementos do QElectroTech (`.elmt`) em símbolos de uma biblioteca do programa |
