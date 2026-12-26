# O `.qet` do QElectroTech

Ler e gravar. Gravar por cima de um ficheiro de lá mantém os elementos que ele tinha.

O desenho de cada peça para o `.qet` está em `../qet_drawing.rs`.

| Ficheiro | O que tem |
|---|---|
| `attributes.rs` | O que o programa guarda a mais num `.qet`: os dados da página, dos fios, dos cabos e das peças que o formato não prevê |
| `definitions.rs` | Ler o desenho de um elemento da coleção (`definition`) |
| `our_elements.rs` e [`our_elements/`](our_elements/README.md) | Os desenhos das nossas peças como elementos do `.qet`, na coleção que vai dentro do projeto |
| `parts.rs` | Marca e modelo de cada peça, entre a lista de peças do projeto e os elementos do `.qet` |
| `read.rs` e [`read/`](read/README.md) | Ler um `.qet`: o projeto, as folhas e a coleção que ele traz |
| `text.rs` | Textos, cores e datas como o `.qet` os escreve |
| `to_diagram.rs` e [`to_diagram/`](to_diagram/README.md) | Da nossa folha para a do `.qet` |
| `to_document.rs` e [`to_document/`](to_document/README.md) | De uma folha do `.qet` para a nossa |
| `write.rs` | Gravar um `.qet` |
| `xml.rs` | O texto XML de um `.qet` |
