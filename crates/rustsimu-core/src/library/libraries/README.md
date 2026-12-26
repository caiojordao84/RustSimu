# As bibliotecas de símbolos do utilizador

Uma pasta com um `biblioteca.toml` e um `.svg` por desenho. Um símbolo diz de que peça é o desenho, e simula como ela.

As bibliotecas do programa têm o mesmo formato, mas quem as lê é `symbols/canonical.rs`.

| Ficheiro | O que tem |
|---|---|
| `drawing.rs` e [`drawing/`](drawing/README.md) | O desenho de um símbolo do utilizador, seu ou de outro programa |
| `editor.rs` e [`editor/`](editor/README.md) | O editor de símbolos: os dois desenhos de um símbolo (em repouso e acionado), os bornes, as ferramentas, a seleção e o desfazer |
| `known.rs` | Os símbolos do utilizador que o programa já conhece nesta sessão |
| `store.rs` | Uma biblioteca no disco: a pasta, o `biblioteca.toml` e os desenhos |
| `swap.rs` | Mudar o símbolo de peças que já estão na folha, com os fios atrás dos bornes |
| `symbol.rs` | Um símbolo do utilizador como peça da folha: os bornes, o desenho e a etiqueta |
| `transfer.rs` | Levar uma biblioteca para outro computador ou aparelho: um `.zip` com a pasta dela |
