# O `.ct` do FluidSIM

Decifra, descomprime e passa às nossas peças. As linhas e as portas são lidas pela crate [`ct-parser`](../../../../ct-parser/README.md).

`fluidsim_dec.bin` é a tabela com que se decifra o ficheiro.

Não grava `.ct`. O que ainda não se traduz está em [Pecas-CT-Em-Falta.md](../../../../../Docs/Pecas-CT-Em-Falta.md).

| Ficheiro | O que tem |
|---|---|
| `ajustes.rs` | Os ajustes que cada peça traz no ficheiro: pressões, aberturas, tempos, e contagens |
| `cilindros.rs` | Que cilindro nosso é cada um do ficheiro, e as medidas que ele traz |
| `cursos.rs` | As réguas de fins de curso (`R_SCHALT`) e o cilindro a que cada uma pertence |
| `desvios.rs` | Desvia os tubos e os fios que passam por cima do que não é deles |
| `folha.rs` | A folha de um `.ct`: o tamanho em que o desenho cabe e a data da legenda |
| `import.rs` | De um `.ct` para uma folha nossa (`SchematicDocument`) |
| `lz77.rs` | Descomprimir o corpo de um `.ct` (LZ77 próprio do FluidSIM; port de `decomprime_lz.py`) |
| `pecas.rs` | Cada peça do `.ct` passa a ser uma das nossas, encaixada nas portas do ficheiro |
| `valvulas.rs` | As válvulas direcionais do FluidSIM, com os acionamentos que o ficheiro lhes dá |
