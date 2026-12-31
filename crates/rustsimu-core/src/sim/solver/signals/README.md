# Sinais analógicos

O caminho de uma medida: a peça que mede, a ligação pela TAG, a escala, a saída elétrica, o laço e a leitura por períodos. Só `output.rs` conhece a rede; o resto recebe valores e tempo. A folha usa `link.rs` e a saída em corrente ([`sensors/`](../sensors/README.md)); o resto, por agora, é só da bancada.

Cada valor traz a qualidade dele (`Sample`). Uma leitura que falta não é zero.

| Ficheiro | O que tem |
|---|---|
| `link.rs` | Que peça mede para uma TAG: nenhuma, uma ou várias, e se mede a mesma grandeza; o âmbito e a mudança de nome |
| `measure.rs` | As grandezas e as unidades, a pressão absoluta, relativa e diferencial, e o caudal de ar em condições de referência |
| `output.rs` | O transmissor, a saída em tensão, a saída em corrente com o limite que a alimentação lhe dá, e a entrada que a lê |
| `sampling.rs` | O filtro do sensor, a leitura por períodos com prazo de validade, e o conversor para números |
| `span.rs` | A escala entre a medida e o sinal, nos dois sentidos |
