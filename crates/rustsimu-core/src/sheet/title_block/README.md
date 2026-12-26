# A legenda da folha

Os modelos do programa e do utilizador, o cálculo de onde fica cada texto, e a troca com `.titleblock`.

`layout.rs` serve ao ecrã, ao SVG, ao PDF, ao PNG e ao DXF.

O que vai no projeto está em [`model/title_block`](../../model/title_block/README.md).

| Ficheiro | O que tem |
|---|---|
| `editor.rs` e [`editor/`](editor/README.md) | O editor de modelos de legenda: uma tabela com a célula ou o bloco escolhido, como numa folha de cálculo |
| `exchange.rs` | Os modelos de moldura do QElectroTech (`.titleblock`), para importar e exportar |
| `gallery.rs` | Os modelos de legenda do programa |
| `layout.rs` | O desenho da legenda, em unidades da folha: os traços, os textos com a letra já à medida da célula e os logótipos |
| `shelf.rs` | Os modelos de legenda do utilizador: um ficheiro `.toml` por modelo, numa pasta do programa |
