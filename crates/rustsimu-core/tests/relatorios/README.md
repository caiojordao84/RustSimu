# Os testes dos relatórios

Listas de peças, referências cruzadas, as línguas e os exemplos que vão com o programa.

```bash
cargo test -p rustsimu-core --test relatorios
```

As páginas em PDF e o Excel têm os seus em `src/export/project_reports/tests/`.

| Ficheiro | O que tem |
|---|---|
| `exemplos.rs` | Os projetos de exemplo que vão com o programa |
| `idiomas.rs` | O que sai do programa muda de língua, e o projeto não |
| `lista_de_pecas.rs` | A lista de peças, gerada de todas as folhas, com os dados do utilizador guardados |
| `main.rs` | Listas, relatórios, referências cruzadas e o que muda com a língua |
| `referencias.rs` | Referências cruzadas entre folhas e réguas de bornes |
