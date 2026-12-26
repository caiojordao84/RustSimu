# O núcleo

Tudo o que o RustSimu sabe fazer sem uma janela. A aplicação e os testes usam-no da mesma maneira.

| Pasta | O que tem |
|---|---|
| [`src/`](src/README.md) | O código, em onze pastas que só dependem umas das outras num sentido |
| [`desenhos/`](desenhos/README.md) | Os desenhos das peças de ar e de óleo |
| [`tests/`](tests/README.md) | Os testes que juntam várias partes |

Nada de janelas, de Slint nem de seletores de ficheiros.

**Usa:** [`fluidos`](../fluidos/README.md) e [`ct-parser`](../ct-parser/README.md). De fora, `resvg` e `svg2pdf` para
as imagens e o PDF, `quick-xml` e `roxmltree` para o `.qet`, e `serde` com `toml` e `serde_json` para os projetos.
