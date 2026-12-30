# As peças com memória guardam o modo entre passos

**Decidido em** 29/12/2026. Vale para o tirístor, o TRIAC, o DIAC, o unijunção, o operacional e o filamento do fotodíodo com lâmpada (FS300 a FS307). Continua a [decisão 41](41-semicondutores-por-curvas.md).

## O que se decidiu

- **Cada peça guarda um modo de um passo para o outro:** cortado ou a conduzir, ou no limite de baixo, linear ou no de cima. As curvas assentam nesse modo, e só depois se pergunta se ele ainda serve. Se não servir, muda-se e repete-se a conta.
- **Um passo em que uma peça dispara ou larga parte-se ao meio,** até seis vezes, para acertar no instante. Conta também quem disparou e largou dentro do mesmo passo: sem isso, um oscilador com unijunção parava num passo de 100 ms.
- **Um operacional que se afasta do ponto em que está salta para um limite.** É o que faz um comparador com realimentação positiva.
- **Os limites da saída são uma percentagem de metade da alimentação,** contada do meio dela, como na ficha. Com ±15 V, 92 % e 83 % dão +13,8 V e −12,45 V.
- **O operacional de três bornes tem a alimentação dentro dele,** e a saída conta-se do zero da contínua da folha. O de cinco bornes usa a que lhe ligarem, e sem ela não dá nada.
- **A taxa de variação limita a saída em cada passo.** Quando não chega para ir de um limite ao outro num passo, seguem-se 20 períodos, para não ficar um desvio contínuo.
- **O filamento aquece em 50 ms,** e a resistência dele sobe com o calor. À potência nominal, a lâmpada dá 100 lx ao fotodíodo.
- **O fotodíodo tem uma fuga própria,** à medida da corrente de escuro. A fuga de 1 nS das outras peças escondia-a.

## Onde não chega

- Na contínua, uma mudança na entrada vê-se logo na saída do operacional: a taxa de variação só conta com ondas.
- Um filamento com uma onda muito rápida, a partir de 10 kHz com passos de 100 ms, aquece mais devagar do que devia. A temperatura final é a certa.
- Um oscilador com unijunção mais rápido do que o passo da simulação não se vê a oscilar no painel: lê-se a tensão do fim de cada passo.
- Não há tempo de disparo nem de recuperação, nem disparo por subida rápida da tensão.

## O que ficou de fora

- **Uma curva com resistência negativa,** em vez dos dois modos: a conta fica com três soluções, e não escolhe sempre a mesma.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/values/memory.rs` e `circuit/modes.rs`; os ensaios C31 a C34 e C58 em `tests/simulacao/disparo.rs`. Na folha, `sim/solver/grid/chips/read.rs`; as provas em `tests/pecas/disparo.rs`, `luz_e_operacionais.rs` e `folha_do_disparo.rs`.
