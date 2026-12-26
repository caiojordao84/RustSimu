# A janela principal

As barras, os menus e os atalhos. O que ela mostra e os botões dela estão no global `App`, em `state.slint`, que no Rust é `ui.app()`.

- A barra de menus só pode estar numa janela: a principal herda de `MenuWindow`, e o conteúdo entra pelo `Rectangle { @children }` dela, senão tapa a barra.
- Os atalhos chegam antes das teclas dos campos de texto. Um que também sirva num campo (`Ctrl+V`, `Ctrl+Z`…) leva `!Typing.on` no `enabled`.

O que cada botão faz está em [`src/app/`](../../src/app/README.md) e em [`src/sheet/`](../../src/sheet/README.md).

| Ficheiro | O que tem |
|---|---|
| `bars.slint` | As barras à volta da folha: a do projeto e a da simulação em cima, a de estado e a do telemóvel em baixo |
| `body.slint` | O meio da janela: a folha e os painéis de cada lado dela |
| `keys.slint` | Os atalhos de teclado que não são de um menu (a lista da Ajuda está em `rustsimu_core::text::help`) |
| `menus.slint` | A barra de menus do computador, com os atalhos |
| `projects-menu.slint` | O menu dos projetos do tablet e do telemóvel, que não têm barra de menus |
| `projects.slint` | Os projetos abertos: um separador para cada um, por baixo da folha |
| `state.slint` | O que o Rust dá à janela principal e o que recebe dela, e o que as partes dela partilham |
| `tools.slint` | A barra das ferramentas |
