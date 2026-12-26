# As janelas em Slint

A janela principal é `app.slint`. A divisão é a mesma do Rust:

| Pasta | O que tem |
|---|---|
| [`app/`](app/README.md) | As barras, os menus, os atalhos e o global `App` |
| [`sheet/`](sheet/README.md) | A folha e os painéis à volta dela |
| [`windows/`](windows/README.md) | As janelas que se abrem por cima |
| [`controls/`](controls/README.md) | As cores, os botões e os campos de todas |
| [`icons/`](icons/README.md) | Os ícones |

Um texto que se vê passa sempre por `I18n.t("…")`, com a chave em pt-BR.

Nenhuma conta sobre o esquema: o que se mostra vem do Rust, já feito.

| Ficheiro | O que tem |
|---|---|
| `app.slint` | A janela principal, com a folha, os painéis e as barras, e por cima as janelas que se abrem |
