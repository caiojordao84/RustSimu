# Os testes da aplicação

```bash
cargo test -p rustsimu-app --test edicao
cargo test -p rustsimu-app --test traducao
```

Não abrem janelas. Para as comparar, há o guião de [`examples/retrato`](../examples/retrato/README.md).

| Ficheiro | O que tem |
|---|---|
| `edicao.rs` | Regras de edição do ponto de vista de quem desenha |
| `traducao.rs` | Todos os textos da aplicação estão no catálogo das línguas |
