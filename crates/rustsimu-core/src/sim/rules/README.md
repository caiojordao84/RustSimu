# As regras de cada peça

Que tipo de peça é, e quando dispara uma proteção.

Quem faz as contas da tensão é [`solver/`](../solver/README.md), que pergunta aqui.

| Ficheiro | O que tem |
|---|---|
| `fuses.rs` | Quanto tempo um fusível aguenta uma corrente, e quando funde |
| `kinds.rs` | Que tipo de peça é: conduz, protege, comanda-se à mão, fecha só enquanto se carrega |
| `regulated.rs` | O que se regula com a simulação a correr: cursor, luz e temperatura |
| `protection.rs` | Disparos: curto-circuito, sobrecarga, fuga à terra e sobretensão |
