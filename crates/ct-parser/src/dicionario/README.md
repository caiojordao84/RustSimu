# O dicionário do FluidSIM

Que peça nossa é cada classe, com os bornes. É uma tabela, partida por assunto.

A mesma lista, para o catálogo, está em `crates/rustsimu-core/src/symbols/fluidsim_kb/`: uma classe nova entra nas duas.

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | O resto das peças de ar |
| `bornes.rs` | Os nomes dos bornes de cada tipo de peça, pela ISO 1219 e pela IEC |
| `eletricas.rs` | O resto das peças elétricas |
| `principais.rs` | As classes que o programa simula desde o início, de ar e de comando |
| `sensores.rs` | Os sensores analógicos e a válvula proporcional: a parte do ar e a elétrica, juntas pela etiqueta |
