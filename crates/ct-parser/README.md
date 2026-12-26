# O leitor de `.ct`

Lê o corpo de um `.ct` do FluidSIM, já decifrado, e passa-o a um esquema com peças, portas e tubos.

| Pasta | O que tem |
|---|---|
| [`src/`](src/README.md) | A leitura e a passagem a esquema |
| [`tests/leitura/`](tests/leitura/README.md) | A comparação com resultados validados |
| [`tests/fixtures/`](tests/fixtures/README.md) | Os ficheiros com que se compara |
| [`dados/`](dados/README.md) | O catálogo de desenhos do FluidSIM |

Não decifra o ficheiro nem escolhe a peça nossa que fica na folha: isso é de `files/ct`, no núcleo. E não grava `.ct`.

**Usa:** nenhuma outra crate.
