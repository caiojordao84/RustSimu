# Blocos de controlo

O que cada bloco faz a um sinal, e as duas maneiras de os ligar: em diagrama ou na rede elétrica. O bloco é o mesmo nas duas. A folha usa-os por `grid/controls.rs`; a ordem e o relógio de `diagram.rs` são só da bancada.

Em cada amostra, primeiro calculam-se todas as saídas, com o estado e as entradas desse instante; depois os estados andam um período, com as entradas paradas. A definição de cada bloco está em `blocks.rs`.

| Ficheiro | O que tem |
|---|---|
| `board.rs` | Os blocos na rede elétrica: a alimentação `A1` e `A2`, a saída que ela limita e a corrente que lhe tira |
| `diagram.rs` | Os blocos em diagrama: a ordem de cálculo, o relógio e a recusa de um anel sem estado |
| `pid.rs` | O PID: limites, integral bloqueada no limite, manual e automático, e a perda da medida |
| `second_order.rs` | A conta exata do atraso de segunda ordem |
| `state.rs` | A realimentação de estado, com os estados pelo nome, e a velocidade e a aceleração tiradas da posição |
