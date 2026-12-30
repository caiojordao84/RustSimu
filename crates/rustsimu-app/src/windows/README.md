# As janelas

Uma por ficheiro: o que mostra e o que muda no projeto. O aspeto de cada uma está no `.slint` do mesmo assunto, em [`ui/windows/`](../../ui/windows/README.md).

As regras de cada assunto estão no núcleo.

| Ficheiro | O que tem |
|---|---|
| `articles.rs` e [`articles/`](articles/README.md) | A janela do catálogo de artigos: a lista, o artigo à vista e o que se faz com ele no projeto |
| `checks.rs` | Janela "Verificação do projeto": a lista do que ficou por ligar ou por acabar, e ir até cada peça |
| `circuits.rs` | Os blocos prontos: a janela onde se escolhem, guardar a seleção como bloco e o desenho deles |
| `conductors.rs` | As cores dos condutores: uma por linha, e repor as de partida |
| `drive.rs` | Durante a simulação: a janela de um variador e os testes das proteções |
| `guide.rs` e [`guide/`](guide/README.md) | O guia ilustrado do editor de símbolos: um PDF que o programa faz na língua de quem lê |
| `help.rs` | Ajuda: a lista dos atalhos, o guia do editor de símbolos e "Sobre o RustSimu" |
| `meters.rs` | Durante a simulação: a janela de um aparelho de medida. Leva os botões aos ajustes da peça, e guarda o gráfico ou o traço em CSV |
| `prices.rs` | A tabela de preços de um fornecedor, na janela do catálogo: escolher as colunas, ver o que muda e aceitar |
| `report.rs` | O relatório de conversão: o que não passou ao abrir ou exportar, e enviá-lo ao programador |
| `reports.rs` | Os relatórios do projeto: escolher, ver as páginas e levá-las em PDF, para a impressora, em Excel ou em CSV |
| `symbol_editor.rs` e [`symbol_editor/`](symbol_editor/README.md) | A janela do editor de símbolos: leva os toques, as teclas e as escolhas a `editor` e mostra o que ele responde |
| `symbols.rs` e [`symbols/`](symbols/README.md) | A janela das bibliotecas de símbolos: a lista, a biblioteca ou o símbolo à vista e o que se faz com eles no projeto |
| `title_blocks.rs` e [`title_blocks/`](title_blocks/README.md) | A legenda da folha: a janela onde se escolhe um modelo e o editor em tabela |
| `xrefs.rs` | Janela das referências cruzadas: procurar um aparelho pela TAG em todas as folhas e ir até uma das peças dele |
