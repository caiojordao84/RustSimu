# O guia do editor de símbolos

As páginas do PDF que o programa faz nas quatro línguas, com as figuras desenhadas pelo próprio editor.

Depois de mudar o editor ou o guia, refazem-se os de `Docs/utilizador/`:

```bash
cargo test -p rustsimu-app --lib escreve_o_guia_em_docs -- --ignored
```

Os textos estão no catálogo das línguas, como os outros.

| Ficheiro | O que tem |
|---|---|
| `draw.rs` | O papel onde o guia se desenha: textos medidos, caixas, ícones e a tela do editor, em SVG |
| `drawing.rs` | As páginas de desenhar: o primeiro símbolo, as ferramentas e mudar o que está feito |
| `ending.rs` | As últimas páginas: pôr o símbolo na folha e as teclas |
| `example.rs` | Os símbolos e os circuitos que o guia mostra, feitos com os mesmos gestos que ele ensina |
| `start.rs` | As primeiras páginas: a janela e como se abre |
| `window.rs` | As peças da janela do programa, para as figuras do guia: iguais às de `ui/`, no tema claro e na língua de quem lê |
