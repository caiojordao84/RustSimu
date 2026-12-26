# Os relatórios do projeto

A capa, o índice, as listas de peças, as réguas, as ligações e os cabos, em páginas A4 e em Excel.

Os dados vêm de [`project`](../../project/README.md): aqui só se paginam.

| Ficheiro | O que tem |
|---|---|
| `cables.rs` | Relatórios de cabos: o resumo de todos e o diagrama de cada um, com os condutores e os bornes a que vão de um lado e do outro |
| `connections.rs` | Lista de ligações: de que borne a que borne vai cada fio |
| `page.rs` | Os relatórios em páginas A4 deitadas, todas com o mesmo cabeçalho |
| `qr.rs` | QR code de um endereço, para o ler da lista de peças impressa com um telemóvel |
| `xlsx.rs` e [`xlsx/`](xlsx/README.md) | Os relatórios num ficheiro de Excel (`.xlsx`), para o utilizador continuar a trabalhar neles |
| [`tests/`](tests/README.md) | Os testes dos relatórios |
