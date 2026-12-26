# A folha em SVG

Uma coisa da folha por ficheiro. O PDF e as imagens saem deste SVG.

As formas das peças e a legenda vêm calculadas de `sheet`.

| Ficheiro | O que tem |
|---|---|
| `area.rs` | A parte da folha que uma seleção ocupa, com as etiquetas |
| `frame.rs` | A moldura da folha, as referências das zonas e a legenda |
| `graphics.rs` | Linhas, formas, imagens, textos livres, tabelas e cabos |
| `parts.rs` | As peças, com os bornes, as TAGs e os valores |
| `shapes.rs` | As formas de uma peça: o SVG dela ou os comandos do catálogo, com as mesmas transformações da folha (`sheet_view::parts`) |
| `wires.rs` | Os fios, os tubos, os nós e os números deles |
