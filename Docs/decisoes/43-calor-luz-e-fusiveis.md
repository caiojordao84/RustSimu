# O calor conta-se no tempo, e um fusível funde pela curva dele

**Decidido em** 29/12/2026. Vale para as resistências, os termístores, o varístor, o LDR, os potenciómetros e os fusíveis (FS275 a FS283). Continua a [decisão 42](42-pecas-com-memoria.md).

## O que se decidiu

- **A tolerância não é um sorteio.** Escolhe-se se a resistência está no valor nominal, no mais baixo ou no mais alto, e fica assim. Uma folha dá sempre o mesmo resultado.
- **As faixas de cor são outra maneira de escrever o valor.** Mudar uma cor muda os ohms, a tolerância ou o coeficiente, e o contrário também. Um valor que não cabe nas faixas mostra a cor mais próxima, com um aviso, e a conta usa o valor escrito.
- **Um termístor segue a curva pelos pontos da ficha:** o logaritmo da resistência em função do inverso da temperatura absoluta, sem ondas entre os pontos. Aquece com a potência que gasta e arrefece para o ambiente, com uma constante de tempo e os watts que perde por grau.
- **A tensão e a temperatura dele resolvem-se juntas.** Resolvidas à vez, uma peça que embala (mais quente, menos resistência, mais corrente) andava às voltas da resposta.
- **Um varístor é uma potência da tensão,** I = 1 mA · (V / V1mA)^α, igual nos dois sentidos.
- **Um LDR soma condutâncias:** a do escuro e a da luz elevada a um expoente. No que tem lâmpada, a luz é a do filamento.
- **O cursor pode chegar ao fim da pista.** Aí sobra a resistência de proteção, ou 1 µΩ: nunca há divisão por zero. Na pista logarítmica, a meio do curso estão 10 % da resistência.
- **Um fusível gasta uma parte da vida em cada passo.** O tempo até fundir sai da reta, em escala logarítmica, entre dois pontos da ficha: o de uma hora e o de dez vezes a corrente nominal. Daí para cima conta I²t. Sem corrente que o funda, o elo arrefece 63 % por minuto.
- **Cada polo tem o seu elo.** Funde só o que levou corrente a mais, e o neutro nunca abre.
- **Um fusível é uma resistência de 10 mΩ na conta.** Num curto-circuito franco funde na mesma no próprio passo.
- **A temperatura, a luz e o cursor mudam-se com a simulação a correr,** na mesma janela dos variadores.

## Onde não chega

- Os seccionadores fusíveis (5005 a 5009) fundem pela mesma curva desde 30/12/2026. O cartucho troca-se abrindo e fechando o seccionador; o comando fica fechado quando o cartucho funde.
- Uma resistência avisa que passou da potência máxima, mas não se queima.
- A temperatura de uma resistência é um ajuste: ela não aquece com a corrente.

## O que ficou de fora

- **Sortear a tolerância em cada peça:** dois alunos com a mesma folha liam valores diferentes.
- **Uma resistência fixa em vez da curva,** que os critérios do lote C recusam.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/values/heat.rs`, `src/sim/rules/fuses.rs` e `regulated.rs`, e `src/symbols/bands.rs`. Os ensaios em `tests/simulacao/calor.rs`; as provas na folha em `tests/pecas/resistencias.rs`, `fusiveis.rs` e `folha_das_resistencias.rs`.
