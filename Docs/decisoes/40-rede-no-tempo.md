# Só se segue no tempo a malha que o pede

**Decidido em** 29/12/2026. Os desenhos do condensador, do polarizado e da bobina foram aprovados nesse dia, e depois as quatro peças a trabalhar. Para as ver, há a `.provas/Prova ondas e trifásico.toml` e a `.provas/Prova condensadores, bobinas e transformador.toml`.

## O que se decidiu

- **Uma malha com uma só frequência resolve-se com fasores,** como na [decisão 39](39-rede-com-valores.md). É o caso de quase todas as folhas.
- **Um díodo em alternada, ou duas frequências juntas, seguem-se instante a instante,** até a onda se repetir. Guarda-se o valor médio, o eficaz e a potência.
- **Um gerador de 10 Hz ou mais conta pelo valor eficaz,** seja qual for o passo da simulação. Abaixo disso, vê-se piscar.
- **Uma lâmpada e uma bobina decidem pelo valor eficaz.** Um PWM de 24 V ligado metade do tempo vale 17 V: chega para a bobina atrair, à justa.
- **Várias fases que chegam por díodos ao mesmo ponto são um retificador,** e não um curto-circuito.
- **Um condensador, uma bobina e um transformador guardam a energia de um passo para o outro.** Cada passo parte do que ficou no anterior, e parar a simulação volta aos valores iniciais das propriedades. Um condensador em curto perde a carga; uma bobina em curto mantém a corrente.
- **Em alternada, mede-se um período inteiro para a frente,** para a leitura não depender do ritmo da simulação.
- **Um transformador é o circuito equivalente dele:** fio, fuga, magnetização e relação de espiras. O secundário fica isolado do primário. «230/24V» dá 24 V sem carga; em contínua, só passa um impulso ao ligar.
- **Os díodos de uma malha mudam de estado todos juntos nas primeiras 12 voltas, e depois um de cada vez.** Numa ponte com filtro, todos juntos andavam às voltas sem assentar.
- **O método no tempo é o Radau IIA de ordem 3.** Uma fonte que salta não deixa oscilações falsas, e uma ressonância mantém a amplitude.

## O que muda nos projetos antigos

A simulação de cada projeto comparado saiu igual, e nos 275 exemplos `.ct` cada lâmpada e bobina está como a cor dos fios manda. Mudam duas coisas fora deles:

- **O transformador monofásico dá a tensão do secundário.** Antes, a lâmpada recebia 230 V com «230/24V» escrito. Com contínua no primário, dá um impulso ao ligar.
- **Uma bateria, uma fonte contínua, um alternador e as fases à parte dão cor aos fios** também com a simulação parada, e a linha já não atravessa um transformador.

## Onde não chega

- Uma onda que peça mais de 24 000 instantes não se mede, por exemplo 100 kHz com 50 Hz. Vale então a cor dos fios.
- A corrente de uma fonte de dois bornes não se mostra quando a onda está deformada.
- O núcleo do transformador não satura, e a bobina também não.
- Reabrir um projeto começa dos valores iniciais: a energia não se guarda no ficheiro.

## O que ficou de fora

- **Euler implícito,** o método anterior: a 100 passos por período errava 38,6 % numa ressonância.
- **SDIRK de ordem 2:** mais simples, mas errava 22 % na corrente que a fonte dá a uma bobina e a um condensador em paralelo (C18).
- **Seguir todas as folhas no tempo:** numa folha grande não cabe no tempo real.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/grid/timed.rs`, `sim/solver/values/circuit.rs` e, nos testes, `energia.rs`, `trifasico.rs`, `ondas_na_folha.rs` e `energia_na_folha.rs`.
