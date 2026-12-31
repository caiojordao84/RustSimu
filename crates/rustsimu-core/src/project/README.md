# O que se sabe do projeto

O que se tira do esquema sem o mudar: os fios por potencial e por cor, os cabos, a lista de peças, as referências cruzadas e a verificação.

Quase nada disto se guarda: calcula-se de cada vez. As páginas impressas são de [`export/project_reports`](../export/project_reports/README.md).

**Usa:** `text`, `base`, `model`, `symbols`, `sim`.

| Ficheiro | O que tem |
|---|---|
| `cables.rs` | Cabos: um traço que atravessa os fios e faz de cada um deles um condutor do cabo |
| `checks.rs` e [`checks/`](checks/README.md) | Verificação do projeto: o que ficou por ligar ou por acabar no esquema |
| `numbering.rs` e [`numbering/`](numbering/README.md) | Números dos fios, por potencial, e a secção e o comprimento de cada fio |
| `parts.rs` | Lista de peças: gerada a partir de todas as folhas do projeto |
| `wires.rs` | Condutores: de que linha é cada fio (L1, L2, L3, N, PE, CC) e com que cor se desenha |
| `xref.rs` e [`xref/`](xref/README.md) | Referências cruzadas: onde está cada aparelho, os contactos dele e as réguas de bornes, em todas as folhas |
| `rulers.rs` e `rulers/` | As réguas de distâncias nos cilindros: encaixam no mais perto, recebem a TAG, o curso e os sensores dele e andam com ele |
