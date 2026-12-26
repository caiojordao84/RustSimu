# O `.cad` do CADe_SIMU

Uma folha só, em Windows-1252. Os comentários `// RE: 0x…` dizem onde cada campo está no programa original: não se apagam.

Não é formato de projeto: guardar nele perdia as outras folhas.

| Ficheiro | O que tem |
|---|---|
| `read.rs` | Abrir um `.cad` |
| `write.rs` | Gravar um `.cad`, com o mesmo texto que o CADe_SIMU escreve |

A legenda são dez campos de largura fixa, com os nomes da janela "Cajetín" do CADe_SIMU: desenhado (data e nome),
verificado (data e nome), entidade, título, data, número, "de" e arquivo. A nossa só tem uma data, a do desenho: ao abrir
vale a do desenho e, se faltar, a outra; ao gravar vai nas duas. O subtítulo e a revisão não têm lá lugar.
