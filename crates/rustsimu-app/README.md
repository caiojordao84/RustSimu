# A aplicação

A interface do RustSimu, em Slint: uma só para Windows, Linux, macOS e Android, no computador, no tablet e no telemóvel.

```bash
cargo run -- projeto.toml                      # ou uma pasta, para o menu dos projetos
RUSTSIMU_JANELA=390x844 cargo run              # com o tamanho de um telemóvel
RUSTSIMU_APARELHO=dedo cargo run               # a interface dos aparelhos, com o rato a fazer de dedo
```

| Pasta | O que tem |
|---|---|
| [`src/`](src/README.md) | O Rust: o que está aberto e o que cada botão faz |
| [`ui/`](ui/README.md) | As janelas, em `.slint` |
| [`tests/`](tests/README.md) | A edição e as traduções |
| [`examples/`](examples/README.md) | O retrato do programa e a medida do desenho |

Nenhuma regra de esquemas, de simulação ou de formatos: essas estão em [`rustsimu-core`](../rustsimu-core/README.md).

**Usa:** `rustsimu-core`, `slint`, `femtovg` e `glow` para a placa gráfica, `resvg` sem ela, e `rfd` para as janelas do sistema.

| Ficheiro | O que tem |
|---|---|
| `build.rs` | Antes de compilar: a interface `.slint` e, no Windows, o ícone, a versão e o manifesto |
