# Os testes do leitor

Comparam a leitura com resultados validados, em `../fixtures/`.

```bash
cargo test -p ct-parser
```

Não se juntam aqui mais exemplos do FluidSIM, que são da Festo. Os testes com a coleção inteira correm a pedido e estão em `crates/rustsimu-core/tests/ficheiros/fluidsim.rs`.

| Ficheiro | O que tem |
|---|---|
| `adaptador.rs` | Uma página `.ct` passa a ser um esquema nosso, com as mesmas ligações |
| `corpus.rs` | Testes de corpus: paridade exata com o `parse_ct.py` validado (4/4 corpus) |
| `dicionario.rs` | O dicionário: que peça nossa é cada classe do FluidSIM, com os bornes e se trabalha |
| `escala.rs` | A escala dos desenhos: 10240 unidades são 48 px, e os bornes são os códigos 10 a 15 |
| `main.rs` | Ler um `.ct` já aberto: páginas, símbolos, desenhos, escala, dicionário e a passagem a esquema |
| `pics.rs` | Testes do PIC.BIN: paridade com o `parse_pic.py` validado (binário real + SVGs dourados byte a byte) |
| `syms.rs` | Os desenhos que vêm no `.ct`, comparados byte a byte com os validados |
