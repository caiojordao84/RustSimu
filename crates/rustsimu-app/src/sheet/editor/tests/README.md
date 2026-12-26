# Os testes do editor da folha

Correm com `cargo test -p rustsimu-app --lib sheet::editor`. O que é comum está em `../tests.rs`.

| Ficheiro | O que tem |
|---|---|
| `project.rs` | O que muda o projeto todo: as folhas, os números dos fios, as propriedades e a tabela de peças |
| `wiring.rs` | Traçar, esticar, ligar e desligar fios e cabos |
