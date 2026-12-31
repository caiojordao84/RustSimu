# Os blocos de controlo na folha

**Decidido em** 30/12/2026, ao pôr na folha os dezoito blocos, o comparador e as duas placas do lote E. Completa a [decisão 54](54-um-bloco-duas-vistas.md). São escolhas nossas, aprovadas com as peças no mesmo dia.

## O que se decidiu

- **A linha de sinal é um tipo de ligação próprio** (4020), para os blocos em diagrama. Um traço que chega a um borne deles fica uma linha de sinal sem se escolher nada. Liga como um fio, mas não é um condutor: não leva número, secção nem cor, e não entra nos cabos. Exportada para `.cad`, que não a conhece, vai como fio de comando.
- **As tensões medem-se em relação ao zero da folha.** Uma fonte solta não o define, e a verificação do projeto avisa.
- **Um relógio de meio milissegundo,** seja qual for o passo da simulação. Em cada período a rede é resolvida, as saídas calculadas e a rede resolvida outra vez.
- **A derivada é a média do período.** Numa rampa dá o declive certo; um degrau espalha-se por meio milissegundo, com a mesma área. Calculada só no instante da amostra, errava 34 % numa rampa com o filtro de origem.
- **O sinal de um sensor vai a direito de um passo ao outro** quando há peças de controlo na folha. Em degraus, a derivada dava picos.
- **O comparador faz as duas coisas:** liga a saída `y` aos 24 V e atua os contactos com a TAG dele. Liga meia histerese acima da referência e desliga meia abaixo.
- **Uma malha sem nenhum atraso não se resolve.** A peça di-lo durante a simulação e a verificação do projeto diz antes quais são os blocos.
- **Valores nossos, que não vêm nas fichas:** 10 MΩ em cada entrada, 1 Ω na saída, 10 MΩ entre a alimentação e o zero, e 1 ms no filtro da derivada do PID.

## Onde não chega

- Entre a parte elétrica e a parte de ar ou de óleo há um passo da simulação de atraso.
- As saídas seguem em degraus de meio milissegundo: um sinal de centenas de hertz já se vê aos degraus.

## O que ficou de fora

- **Usar o fio de comando nos diagramas:** levava número, entrava nos cabos e lia-se como um condutor.
- **Resolver uma malha sem atraso por tentativas:** pela razão da decisão 54.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/grid/controls.rs`, `comparator.rs` e `control_parts.rs`; as provas em `tests/pecas/controle.rs` e `ligacao_controle.rs`; a folha em `tests/pecas/folha_de_controle.rs`.
