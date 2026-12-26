# Os testes do cálculo

```bash
cargo test -p fluidos
```

Não usam peças da folha: esses testes estão em `crates/rustsimu-core/tests/fluidos`.

| Ficheiro | O que tem |
|---|---|
| `circuitos.rs` | Circuitos de prova (pneumático e eletropneumático) |
| `contrato.rs` | O contrato: uma válvula é a tabela das vias que liga em cada posição |
| `eletropneumatico.rs` | Solenoide A1–A2 e pressostato, com o contacto elétrico de saída |
| `main.rs` | O cálculo do ar e do óleo: vias, pressões, caudais e movimento |
| `motor.rs` | O cálculo do ar: válvulas, cilindros, portas lógicas e fins de curso |
| `oleo.rs` | Circuito de óleo: os valores esperados são calculados à mão a partir de áreas e caudais |
