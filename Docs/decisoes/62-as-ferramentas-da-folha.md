# As ferramentas da folha

**Decidido em** 31/12/2026, no lote I, com os desenhos e o comportamento aprovados pelo utilizador em [revisao-lote-i.html](../Estilo-Valvulas-SVG/revisao-lote-i.html). Completa a decisão [52](52-o-que-entra-na-0-0-4a.md).

## O que se decidiu

- **A régua é do cilindro com a TAG dela, na mesma folha.** Encaixa no mais perto quando se larga, recebe a TAG e o curso dele e anda com ele. As marcas são zonas do curso, com um início e um fim, e atuam tudo o que tiver o nome delas, em qualquer folha.
- **O indicador de estado não é uma peça que se põe.** Com a simulação parada, o programa vê onde está cada cilindro e desenha atuado o que ele toca, com uma seta. A correr, vale o estado real. Cobre fins de curso, detetores, contactos e válvulas de comando mecânico ou magnético. Um rolete escamoteável só atua de passagem, e os pressostatos ficam de fora.
- **A imagem vai dentro do projeto.** Até 40 MB no ficheiro, reduzida a 2000 píxeis no lado maior. Um projeto antigo, que só tinha o caminho, recebe-a ao abrir se o ficheiro ainda lá estiver.
- **A proporção mantém-se por a imagem caber na caixa,** e não por a caixa mudar. Deformar é uma escolha nas propriedades.
- **As figuras à frente desenham-se no fim, e é nelas que se pega primeiro.** Por omissão ficam atrás, como antes.
- **A lista de um `.ct` entra como a nossa tabela,** com as linhas tiradas do esquema. Fica onde estava, ou por baixo de tudo se aí tapasse alguma coisa.

## Onde não chega

- O retângulo, a elipse, a imagem e o indicador provam-se só dentro do programa: nenhum dos 275 exemplos `.ct` os tem.
- A ordem da lista num `.ct` (`sort`, de 0 a 2) não se conseguiu saber o que quer dizer. A lista entra ordenada pela TAG.
- Num DXF, a imagem sai como um contorno com o nome.
- Num `.qet`, uma imagem espelhada, deformada ou em SVG vai como PNG já desenhado, com a original ao lado para nós a relermos. Vistas no QElectroTech 0.200.1: ficam no sítio e na posição certa. Gravado lá, o ficheiro perde a original e as escolhas, e fica com o PNG.
- O preenchimento das figuras é translúcido: à frente, o fio continua a ver-se por baixo dele.

## O que ficou de fora

- **Guardar só o caminho da imagem:** perdia-se ao mudar o projeto de pasta, e uma página do navegador não tem ficheiros.
- **Uma seta que o utilizador põe à mão:** podia dizer o contrário do que o circuito faz.

## Onde se vê

No núcleo: `project/rulers.rs`, `symbols/pneu/regua.rs`, `symbols/held.rs`, `sim/fluids/held.rs`, `model/figure.rs`, `sheet/parts_table.rs` e `files/ct/listas.rs`. As provas estão em `tests/pecas/regua.rs`, `indicador.rs` e `ferramentas.rs`.
