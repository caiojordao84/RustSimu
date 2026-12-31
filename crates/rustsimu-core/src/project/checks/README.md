# A verificação do projeto

Um assunto por ficheiro. Só entra o que quase nunca é de propósito.

Uma peça nova com bornes opcionais tem de entrar aqui, senão dá avisos falsos.

Não avisa de TAGs repetidas: é cuidado de quem desenha.

| Ficheiro | O que tem |
|---|---|
| `fluids.rs` | Ramais sem ar nem óleo, pressão que vai direta ao escape e tubos com os dois |
| `layout.rs` | Peças umas por cima das outras ou fora da folha |
| `power.rs` | Curtos-circuitos e peças a que não chega alimentação |
| `control.rs` | Os blocos de controlo: uma malha sem atraso, um limitador sem faixa e a falta do zero da folha |
| `sensors.rs` | As partes elétricas dos sensores de medida que não têm uma só peça de que ler |
| `sheet.rs` | Uma folha vista pela verificação: as peças, os bornes e o que se liga a cada um |
| `solenoids.rs` | Os solenoides que nenhum circuito elétrico comanda |
| `tags.rs` | TAGs em falta, referências sem par e bornes por numerar |
| `wires.rs` | Fios com uma ponta solta |
| `tests/` | Os ensaios do ar e do óleo |
