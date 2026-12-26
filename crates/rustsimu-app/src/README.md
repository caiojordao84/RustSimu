# O Rust da aplicação

| Pasta | O que tem |
|---|---|
| [`app/`](app/README.md) | O arranque, o que está aberto e a placa gráfica |
| [`sheet/`](sheet/README.md) | A folha: editar, ver e simular, com os painéis |
| [`windows/`](windows/README.md) | As janelas, uma por ficheiro |

Cada ficheiro liga os seus próprios botões numa função `connect`, com a macro `on!`, e `app/start.rs` chama-as todas.

As regras estão no núcleo. Aqui leva-se o que se tocou e mostra-se a resposta.

| Ficheiro | O que tem |
|---|---|
| `lib.rs` | O RustSimu, para computador, tablet e telemóvel, em Slint |
| `main.rs` | A aplicação no computador: `cargo run -- [projeto.toml \| pasta]` |
