# Uma medida traz a qualidade com ela

**Decidido em** 30/12/2026, no começo do lote E. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-E-criterios.md) são do utilizador; as provas desta página são E01 a E20. Os sensores da folha usam-na desde o mesmo dia ([decisão 58](58-a-peca-que-mede-da-o-nome.md)).

## O que se decidiu

- **Um valor anda sempre com a qualidade dele:** bom, sem sensor, fora do prazo, sem alimentação, limitado, laço aberto, abaixo ou acima da gama. Uma leitura que falta não é zero, e quem a recebe sabe que não a pode usar.
- **Sem leitura, a saída dá o que se escolheu para a falha,** por exemplo 3,6 mA. Nunca o sinal de uma medida zero.
- **Um sensor são duas peças com a mesma TAG:** a que mede e a elétrica. O programa nunca escolhe entre dois sensores com a mesma TAG: diz quais são e não liga nenhum. Também não liga um caudal a uma saída de pressão.
- **Uma TAG vale no âmbito em que está escrita.** Para ler um sensor de outro âmbito escreve-se a TAG inteira, `=A1-LT01`. Se não o encontrar no seu, o programa não o vai buscar a outro sem avisar.
- **O nome muda nas duas metades de uma vez.** Se já for de outra peça, nada muda.
- **A saída em corrente está na rede elétrica,** com a tensão mínima de que o transmissor precisa. Com uma carga grande demais, a corrente baixa na conta, e a peça avisa.
- **Num laço de 4–20 mA, menos de 3,6 mA é um laço aberto.** Num sinal de 0 a 10 V, zero é um valor como os outros: não há como o distinguir.
- **As leituras são feitas em períodos a contar do instante zero,** depois do que acontece nesse instante, e uma só vez por período. Quando o prazo acaba, a leitura deixa de valer nesse instante, e diz-se qual foi a última.

## Onde não chega

- A cópia e a mudança de nome na folha (E06 e E07) têm regras próprias, na [decisão 58](58-a-peca-que-mede-da-o-nome.md).
- As duas vistas da E09 (circuito e diagrama) estão provadas com os blocos, na [decisão 54](54-um-bloco-duas-vistas.md).
- O filtro do sensor é de primeira ordem. Não há ruído, deriva nem erro de calibração.

## O que ficou de fora

- **Usar um valor especial para a falta de leitura** (zero, ou «não é um número»): espalha-se pelas contas seguintes sem dizer de onde veio.
- **Ficar com o primeiro sensor encontrado:** o resultado dependia da ordem em que as peças foram postas na folha.
- **Cortar a corrente depois da conta:** a tensão na carga e a potência da fonte ficavam erradas.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/signals.rs` e a pasta `signals/`; os ensaios em `tests/simulacao/sinais.rs`.
