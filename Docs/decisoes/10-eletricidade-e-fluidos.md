# Um solenoide liga-se à válvula pela TAG

**Decidido em** 17/12/2026.

## O que se decidiu

A parte elétrica e a de fluidos ligam-se pela TAG, como a bobina e os contactos de um contactor, e funciona de folha para folha. Sem nada preenchido, deduz-se do nome: `1V1` com `1Y1`, `1A1` com `1S1` e `1S2`. Nas propriedades pode dizer-se outra.

O ar e o óleo são calculados em separado. Um tubo que junte os dois fica sem pressão e com a cor de erro.

## Porquê

É assim que se lê um esquema em papel, e não obriga a desenhar as duas partes na mesma folha.

## O que ficou de fora

Golpes de aríete. O óleo era calculado em regime permanente até à [decisão 34](34-oleo-na-mesma-rede.md).

## Onde se vê

`sim/fluids/links.rs` e a crate `fluidos`.
