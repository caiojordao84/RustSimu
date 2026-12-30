# A tensão decide se uma carga trabalha

**Decidido em** 29/12/2026. Os critérios do lote C são do utilizador, que aprovou no mesmo dia as seis fichas que esta decisão reabriu.

## O que se decidiu

- **Na folha, a tensão e a corrente saem de uma conta,** com os valores das propriedades. É a mesma para a leitura e para o estado: uma lâmpada com 1 MΩ em série apaga-se.
- **Uma resistência não é um fio.** Entre o positivo e o negativo já não dá curto-circuito, e o fio depois dela tem a tensão que a conta der.
- **Uma fonte de dois bornes só impõe a diferença entre eles.** Duas de 12 V em série são 24 V. Sem ligação ao zero da folha, a ilha tem o seu próprio zero.
- **Duas tensões diferentes no mesmo ponto são um conflito,** e a leitura de cada fonte diz com qual.
- **Uma lâmpada acende a partir de 10 % da tensão nominal, e uma bobina atrai a partir de 70 %.** A tensão nominal é a escrita no valor da peça («24 V»). Sem ela, a bobina é da tensão da rede, e a lâmpada de 24 V, exceto numa rede de mais de 48 V.
- **Uma lâmpada gasta 6 W e uma bobina 3 W** à tensão nominal, até a ficha de cada uma declarar o seu valor.
- **Uma fonte CA/CC pede à rede o que dá, a dividir pelo rendimento.** O conversor CC/CC não tem perdas, e precisa de 1 V à entrada: a ficha não dá um mínimo.

## Porquê

O lote C ensina eletrónica: um divisor, uma ponte ou um LED não fazem sentido se só houver fios com e sem tensão.

Os contactores e as proteções continuam a seguir a cor dos fios e os contactos fechados. Só a decisão de cada carga mudou de sítio.

## O que muda nos projetos antigos

- Nos exemplos de `Projetos/`, na LE01 e nos 275 exemplos `.ct` usados nos testes, nenhuma lâmpada nem bobina mudou de estado.
- Duas cargas em série passam a trabalhar com a tensão repartida. Antes, nenhuma ligava.
- Uma resistência direta entre dois polos deixa de ser um curto-circuito.

## Onde não chega

Vale a cor dos fios, como antes: nas saídas dos variadores. As ondas e o tempo estão na [decisão 40](40-rede-no-tempo.md).

Os motores, os detetores e a eletrónica de potência ainda não gastam corrente. A corrente não passa de uma folha para outra; a tensão passa.

## O que ficou de fora

- **Usar a conta da bancada** (`solver/values.rs`) em cada passo: resolve tudo numa só matriz e custa mais do que uma folha grande pode gastar. A nova só resolve os pontos que nenhuma fonte fixa.
- **Pôr a corrente na cor dos fios.** Lê-se no painel.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/grid`, `sim/measures.rs` e `tests/simulacao/rede.rs`.
