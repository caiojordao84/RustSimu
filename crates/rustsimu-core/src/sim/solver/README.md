# Um passo da simulação

Por ordem: a tensão das alimentações, os caminhos que as peças deixam, as cargas e os contactos. Repete até nada mudar.

Não decide o que é cada peça: pergunta a [`rules/`](../rules/README.md).

| Ficheiro | O que tem |
|---|---|
| `cascade.rs` | Que peças ficam atuadas: repete o cálculo até nada mudar |
| `contacts.rs` | Que contactos ficam atuados: à mão, pela bobina, pelo tempo, por um cilindro ou por um disparo |
| `impulses.rs` | As bobinas que se lembram: retenção, telerruptor, contador e interruptor horário |
| `interlocks.rs` | Pares de contactores com encravamento mecânico |
| `loads.rs` | O que fica ligado com a tensão que chega: bobinas, lâmpadas, fontes e cargas de fora |
| `pages.rs` | Um projeto com várias folhas, em que uma bobina comanda os contactos das outras |
| `paths.rs` | Que bornes cada peça liga entre si, com os contactos no estado em que estão |
| `supply.rs` | A tensão em cada nó: das alimentações, pelos fios e contactos, e através de transformadores e fontes |
| `unwired.rs` | O estado das peças de uma folha sem um único fio: nada recebe tensão |
