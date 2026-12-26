# Uma TAG repetida não dá aviso

**Decidido em** 21/12/2026.

## O que se decidiu

O programa não avisa nem corrige TAGs repetidas, nem ao desenhar nem na verificação do projeto. Os exemplos e os blocos prontos que vão com ele é que não as podem ter.

Ao colar, duplicar ou colocar um bloco, um aparelho que o projeto já tenha recebe uma TAG livre, e os contactos que vieram com ele também (26/12/2026).

## Porquê

Repetir uma TAG é, muitas vezes, de propósito: uma bobina e os contactos dela têm a mesma. Um aviso que se ignora ensina a ignorar os outros.

## O que ficou de fora

Fica para rever se quem experimenta o programa o pedir.

## Onde se vê

`project/checks.rs`; o teste `relatorios/exemplos.rs` vigia os exemplos.
