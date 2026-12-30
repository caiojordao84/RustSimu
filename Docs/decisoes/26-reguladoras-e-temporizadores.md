# Uma reguladora não dá ar, e o tempo sai do depósito

**Decidido em** 27/12/2026.

## O que se decidiu

- **Só uma fonte dá ar.** Uma reguladora entrega na via 2 o que recebe na 1, até à pressão escolhida. Regulada a zero, está fechada e descarrega a saída.
- **Na `PVP1` o ar entra por baixo (1) e sai por cima (2)**, como a seta do desenho e os exemplos `.ct` mostram. As vias não mudaram de sítio, só os números. Aprovado pelo utilizador em 27/12/2026.
- **Se a entrada descarregar, a saída descarrega por ela.** Se a entrada só ficar fechada, a saída guarda o ar.
- **O tempo de um temporizador de ar não se escreve:** é o que o depósito demora a encher pelo estrangulador, com a abertura, a vazão nominal e o volume da peça. As contas são as da ISO 6358.
- **Uma peça só conta como convertida se fizer alguma coisa.** A importação pergunta-o ao cálculo, não a uma lista.

## O que se assumiu

Não vem em nenhum ficheiro, e revê-se com o cálculo de ar com volumes (parte 4 do plano):

- a válvula do temporizador comuta aos 3 bar;
- a relação crítica dos estranguladores é 0,3, e a vazão nominal é a de 6 para 5 bar.

## Porquê

A `PVP1`, a `PRV` e a `PPE2` davam ar sem compressor, e os temporizadores demoravam sempre meio segundo, qualquer que fosse a regulação.

## O que ficou de fora

- Vazão pelas reguladoras e pressão a descer devagar: vieram com a [decisão 27](27-ar-em-volumes.md).

## Onde se vê

`Dispositivo::Regulador` e `Enchimento`, em `crates/fluidos/src/motor`; `sim/fluids/air.rs`; `sim::fluids::takes_part`; os ensaios em `tests/pecas/ar.rs`.
