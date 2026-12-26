# A folha no ecrã

As ordens dos menus e dos dedos, os painéis à volta da folha, as páginas e a simulação.

As regras de edição estão em `rustsimu_core::editing`, e o desenho da folha em `rustsimu_core::sheet`.

| Ficheiro | O que tem |
|---|---|
| `catalog.rs` | As linhas da biblioteca de peças: grupos que se abrem, ou o resultado da procura |
| `draw.rs` | Pôr o desenho da folha no ecrã, pela placa gráfica ou pela thread do desenho |
| `edit.rs` | As ordens de edição que vêm dos menus, dos botões e do teclado |
| `editor.rs` e [`editor/`](editor/README.md) | O projeto aberto e a sua edição: ferramenta, seleção, traçado de fios, arrasto e desfazer |
| `pages.rs` | Mudar, mover, criar e apagar folhas |
| `panel.rs` | O painel de propriedades aberto: abrir, escrever, escolher, fechar |
| `properties.rs` e [`properties/`](properties/README.md) | O painel de propriedades: o que mostra de cada peça e o que muda ao tocar-lhe |
| `screens.rs` e [`screens/`](screens/README.md) | A biblioteca, a lista de peças e os formulários: o que mostram e o que mudam |
| `simulation.rs` | Ligar e parar a simulação, e o painel dos comandos e das leituras |
| `touch.rs` | Os dedos na folha: premir um comando, tocar, arrastar uma peça ou a folha, traçar um fio e ampliar com dois dedos |
| `tree.rs` | A árvore das folhas, no lugar das peças ou por cima da folha no telemóvel |
| `view.rs` | Exibir: tema, grelha, encaixe, grade de texto e fundo da folha |
