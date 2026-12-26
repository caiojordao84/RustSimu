# A folha

O desenho da folha em formas, o sítio dos textos, a legenda, as páginas e o enquadramento.

O tamanho dos textos é em unidades da folha. Nunca se põe um mínimo nem um máximo em píxeis.

Não pinta: a aplicação e [`export`](../export/README.md) é que passam as formas ao ecrã e aos ficheiros. O que segue o rato é da aplicação.

**Usa:** `text`, `base`, `model`, `symbols`, `sim`, `project`.

| Ficheiro | O que tem |
|---|---|
| `cable_drawing.rs` | O desenho dos cabos na folha: o traço, o nome e os condutores |
| `labels.rs` | Sítio dos textos de uma peça na folha: nomes dos bornes, etiqueta, valor e estado |
| `pages.rs` | As folhas do projeto: inserir, apagar, mover e numerar |
| `parts_table.rs` | Tabela de peças dentro da folha |
| `sheet_tree.rs` | A árvore das folhas: por local ("Quadro", "Máquina") e, dentro dele, por função ("Potência", "Comando"), como na IEC 81346 |
| `sheet_view.rs` e [`sheet_view/`](sheet_view/README.md) | Desenho de uma folha em formas (`scene`), sem interface gráfica |
| `tag.rs` | Sítio da etiqueta (-Q1, -KM1), do valor e do estado de uma peça em pé |
| `title_block.rs` e [`title_block/`](title_block/README.md) | A legenda da folha (o carimbo): um modelo em tabela, com colunas, linhas e células, e os campos que a folha lhe dá |
| `viewport.rs` | A vista da folha: o zoom, o deslocamento e o histórico deles |
