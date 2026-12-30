# Os testes dos ficheiros

Abrir, gravar, converter e exportar. O que se grava tem de voltar igual, com os mesmos bornes ligados.

```bash
cargo test -p rustsimu-core --test ficheiros
```

Os do leitor de `.ct` estão em `crates/ct-parser/tests/leitura`.

| Ficheiro | O que tem |
|---|---|
| `cad.rs` | O `.cad` do CADe_SIMU: abrir, gravar e o que se perde |
| `conversao.rs` | Gravar noutro formato e reabrir não pode mudar o que está ligado a quê |
| `exportar.rs` | A janela "Exportar": cada formato e alcance dá um ficheiro com o cabeçalho certo, e o nome sugerido vem do projeto e da folha |
| `fluidsim.rs` | O `.ct` do FluidSIM: o que se importa trabalha como no original |
| `fluidsim/` | Os testes do `.ct` por assunto: os 275 exemplos de uma vez, e uma peça de cada vez |
| `main.rs` | Abrir, gravar e converter: `.toml`, `.json`, `.qet`, `.cad`, `.ct` e a exportação |
| `pecas_retiradas.rs` | Peças que saíram do catálogo: continuam a abrir-se, a desenhar-se e a gravar-se |
| `projeto.rs` | O projeto inteiro: o que se grava volta igual, e um ficheiro estragado diz porquê |
| `projetos_antigos.rs` | Projetos gravados antes de uma peça mudar de tamanho: os fios religam-se ao abrir |
| `projetos_antigos/` | Projetos gravados antes de uma peça ter ajustes |
| `qet.rs` | O `.qet` do QElectroTech: abrir projetos dele e gravar por cima sem estragar nada |
| `qet_ida_e_volta.rs` | O `.qet` leva o desenho da folha e tudo o que é preciso para o reabrir igual, mesmo depois de gravado no QElectroTech, que só guarda os atributos que conhece |
