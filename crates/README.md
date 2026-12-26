# As quatro crates

| Crate | O que é |
|---|---|
| [`rustsimu-app/`](rustsimu-app/README.md) | A aplicação, em Slint. É o que `cargo run` abre |
| [`rustsimu-core/`](rustsimu-core/README.md) | O núcleo: modelo, símbolos, simulação, ficheiros e exportação |
| [`fluidos/`](fluidos/README.md) | O cálculo do ar e do óleo |
| [`ct-parser/`](ct-parser/README.md) | A leitura do `.ct` do FluidSIM |

```text
rustsimu-app  →  rustsimu-core  →  fluidos
                               →  ct-parser
```

A seta quer dizer "usa". Nunca ao contrário: o núcleo não conhece a interface, e as duas de baixo não conhecem
o núcleo. `cargo test` sozinho só corre as duas primeiras; para as quatro, `cargo test --workspace --all-targets`.

Cada pasta de código tem um README que fala de cada ficheiro, e o teste
[`guardiao`](rustsimu-core/tests/guardiao/README.md) falha se faltar um. Os testes de um ficheiro estão numa pasta
com o nome dele (`recents.rs` e `recents/tests.rs`) e não aparecem nos READMEs.
