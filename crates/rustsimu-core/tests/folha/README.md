# Os testes da folha

Medidas, textos, propriedades, fios e o que está debaixo do cursor.

```bash
cargo test -p rustsimu-core --test folha
```

A edição do ponto de vista de quem desenha está em `crates/rustsimu-app/tests/edicao.rs`.

| Ficheiro | O que tem |
|---|---|
| `cursor.rs` | O que está debaixo do cursor, e por que ordem |
| `fios.rs` | Os fios: a cor pelo que levam, e o que lhes acontece ao rodar, ligar e apagar peças |
| `main.rs` | A folha: medidas, textos, propriedades, fios e o que está debaixo do cursor |
| `medida.rs` | Tamanho da folha: vem do formato, e `custom_width_mm` × `custom_height_mm` (largura × altura) só contam no formato personalizado |
| `propriedades.rs` | O que o painel de propriedades muda numa peça, com as regras das normas |
| `textos.rs` | Os números dos bornes, a etiqueta e o valor de uma peça não ficam por cima do desenho, seja qual for a rotação ou o espelho |
