# As classes do FluidSIM

Que conceito nosso é cada classe do FluidSIM. É uma tabela, partida em três.

O leitor do `.ct` tem a dele, com os bornes, em `crates/ct-parser/src/dicionario/`.

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | O resto das peças de ar |
| `eletricas.rs` | O resto das peças elétricas e os instrumentos dos exemplos analógicos |
| `principais.rs` | As classes que o programa simula desde o início, de ar e de comando |
