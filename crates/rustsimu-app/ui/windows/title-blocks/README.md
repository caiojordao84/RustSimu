# O editor de legendas

As partes de [`title-blocks.slint`](../title-blocks.slint).

A tabela e as medidas estão no núcleo, em `sheet/title_block`.

| Ficheiro | O que tem |
|---|---|
| `forms.slint` | O que se escreve sobre a célula, a linha, a coluna ou a legenda toda |
| `grid.slint` | A tabela do editor de legendas, como a de uma folha de cálculo |
| `page.slint` | O editor de legendas |
| `picture.slint` | O desenho de uma legenda, medido em unidades da folha e multiplicado por `unit` |
| `state.slint` | O que o Rust dá à janela das legendas e ao editor delas, e o que recebe deles |
| `toolbar.slint` | A barra do editor de legendas |
