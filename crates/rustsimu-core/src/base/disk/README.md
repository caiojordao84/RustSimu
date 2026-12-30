# O disco do navegador

Uma página não tem pastas. Aqui está um disco em memória com as funções de `std::fs` que o programa usa; quem escolhe entre os dois é [`../disk.rs`](../disk.rs).

O que fica entre visitas é com a aplicação, que ouve cada mudança (`on_change`) e repõe o que guardou (`put_back`).

| Ficheiro | O que tem |
|---|---|
| `memory.rs` | O disco em memória, o aviso das mudanças e o pacote de ficheiros que vem com a página |
