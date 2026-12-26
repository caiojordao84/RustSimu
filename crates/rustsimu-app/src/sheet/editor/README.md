# O editor da folha

As partes de [`editor.rs`](../editor.rs), que não sabe nada do Slint e por isso se testa sem janelas.

O que se liga a quê é decidido no núcleo.

| Ficheiro | O que tem |
|---|---|
| `drag.rs` | Arrastar o que está escolhido, ou uma ponta de um fio |
| `history.rs` | Mudar o projeto com a hipótese de desfazer |
| `place.rs` | Pôr peças, blocos, fios e formas na folha |
| `selection.rs` | O que está escolhido, e o que se lhe faz de uma vez |
| `sheets.rs` | As folhas do projeto: criar, apagar, mover, agrupar e mudar as propriedades |
| [`tests/`](tests/README.md) | Os testes do editor da folha |
