# Os textos do programa

As quatro línguas, a lista dos atalhos e as mensagens de erro.

Não traduz o que o utilizador escreveu, nem TAGs, nem os nomes internos dos símbolos.

**Usa:** nenhuma outra pasta do núcleo.

| Ficheiro | O que tem |
|---|---|
| `failure.rs` | Erros das camadas de baixo (ficheiros, formatos, exportação), traduzíveis |
| `help.rs` | Ajuda: a lista dos atalhos de teclado, rato e toque, e o texto de "Sobre o RustSimu" |
| `i18n.rs` e [`i18n/`](i18n/README.md) | As línguas: a do sistema, a escolhida e a procura de um texto |
