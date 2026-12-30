# As regras da casa, e quem as vigia

**Decidido em** 25/12/2026 e 26/12/2026.

## O que se decidiu

- Um ficheiro tem até 800 linhas e uma função até 150. As tabelas de dados podem passar.
- Os testes de um módulo estão em `<nome>/tests.rs`; os que juntam partes, em `tests/<assunto>/`.
- Cada pasta de código tem um `README.md` que diz o que ela faz e fala de cada ficheiro.
- O código que também corre no navegador não usa o disco, o relógio nem as threads do sistema diretamente.
- Limpar o código e mudar o que o programa faz são passos separados. Numa limpeza, o **retrato do programa** tem de dar zero diferenças.

## Porquê

Em menos de dois meses, 42 dos 164 ficheiros tinham passado das 800 linhas, e a função que calcula a simulação chegou às 1 159. Sem um teste a vigiar, voltava tudo ao mesmo.

## O que ficou de fora

Ferramentas externas para medir. O guardião é um teste como os outros, e corre com eles.

## Onde se vê

`crates/rustsimu-core/tests/guardiao/` e `crates/rustsimu-app/examples/retrato/`. O caminho até aqui está no [plano](../Plano-Higienizacao.md).
