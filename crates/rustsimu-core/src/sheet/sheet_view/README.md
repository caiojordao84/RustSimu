# O desenho da folha

Cada coisa da folha passada a formas de `base/scene.rs`, com as cores do tema e do estado.

O SVG usa as mesmas transformações das peças: uma mudança aqui vê-se também nas exportações.

| Ficheiro | O que tem |
|---|---|
| `catalog_part.rs` | As peças elétricas do catálogo: desenho, cor do estado, bornes e textos |
| `frame.rs` | O papel, a grelha, a moldura e a legenda |
| `graphics.rs` | Linhas, caixas, textos livres, tabelas e cabos |
| `items.rs` | Cada coisa da folha, no ficheiro do que ela é |
| `library_part.rs` | As peças com desenho de uma biblioteca: as de ar e óleo, as importadas e as do utilizador |
| `parts.rs` | As formas de uma peça: o SVG dela ou os comandos do catálogo |
| `status.rs` | O que se escreve ao lado de uma peça: o valor dela ou, com a simulação a correr, o estado |
| `tokens.rs` | As cores da folha, em claro e em escuro |
| `wires.rs` | A cor, a grossura e os textos dos fios e dos tubos |
