# As regras de edição

O que está debaixo do dedo, o encaixe nos bornes, colocar peças, traçar e arrastar fios, grupos e blocos prontos.

Não guarda o desfazer nem a ferramenta escolhida: isso é do editor da aplicação, em `src/sheet/editor.rs`.

**Usa:** `text`, `base`, `model`, `symbols`, `sim`, `project`, `sheet`, `library`, `files`.

| Ficheiro | O que tem |
|---|---|
| `align.rs` | Ligar bornes alinhados: uma peça pousada em linha com outra fica logo ligada a ela, sem se traçarem os fios um a um |
| `circuits.rs` e [`circuits/`](circuits/README.md) | Blocos prontos: circuitos guardados que se colocam na folha de uma vez, já ligados |
| `drag.rs` | Arraste de elementos mantendo os cabos ligados a todos os bornes |
| `properties.rs` | O que o painel de propriedades muda numa peça |
| `selection.rs` | Seleção de várias peças e o que se faz com ela: grupos, copiar, colar, duplicar, agrupar e alinhar |
| `splice.rs` | Intercalar uma peça nos fios: largada em cima deles, corta-os e fica em série |
| `tags.rs` | As TAGs do que entra de uma vez na folha, um bloco pronto ou peças coladas: quais são, quais ficam livres no projeto e o que anda atrás delas |
| `transform.rs` | Rodar e espelhar à volta do centro: de uma peça, ou do conjunto selecionado |
