# O modelo do projeto

Os tipos que se gravam: o projeto, as folhas, as peças, os fios, a legenda e as opções. E o estado da simulação de cada peça.

Não simula, não desenha e não lê ficheiros. Mudar um tipo daqui obriga a rever `sim`, `symbols` e `files/io.rs`, e um campo novo é sempre opcional, para os projetos antigos abrirem.

**Usa:** `text`, `base`.

| Ficheiro | O que tem |
|---|---|
| `document.rs` | O projeto e as folhas dele |
| `drive.rs` | O que um amplificador pede a uma válvula proporcional |
| `instruments.rs` e [`instruments/`](instruments/README.md) | O que os aparelhos de medida guardam durante a simulação |
| `sensors.rs` | O que cada sensor de medida leu e o que a parte elétrica dele tem na saída |
| `item.rs` | Uma coisa da folha: peça, fio, tubo, texto, desenho livre, cabo ou tabela |
| `network.rs` | O que a simulação sabe da rede: os nós elétricos e o ar ou o óleo de cada tubo |
| `page.rs` | As medidas da folha |
| `parts_list.rs` | O que o utilizador preencheu na lista de peças |
| `settings.rs` | As opções de um projeto: grelha, folha, moldura, legenda e o que se mostra |
| `state.rs` | O estado da simulação de cada peça e dos fios |
| `symbol.rs` | Um símbolo e o de uma biblioteca do utilizador, com a ligação que uma peça da folha tem a ele |
| `tables.rs` | O desenho das tabelas de peças e dos cabos, refeito a partir do esquema |
| `title_block.rs` e [`title_block/`](title_block/README.md) | A legenda da folha: o modelo com que se desenha e o lugar da folha no projeto |
| `units.rs` | Pressão e caudal, nas unidades em que se escrevem |
| `figure.rs` e `figure/` | As imagens da folha e as escolhas das figuras e dos textos: à frente ou atrás do esquema, a proporção e o lado do texto |
