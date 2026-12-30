# O óleo anda na mesma rede do ar

**Decidido em** 27/12/2026. As diferenças nos circuitos que já havia foram aprovadas no mesmo dia.

## O que se decidiu

- **Uma só conta para os dois fluidos:** troços de tubo com uma pressão, e passagens entre eles. O óleo só difere no que cede (0,7 % do volume a 100 bar) e na queda de pressão.
- **A queda é a resistência vezes o quadrado do caudal** (bar·min²/l²), que é como as fichas das válvulas a dão.
- **Uma bomba empurra sempre o mesmo caudal,** e a pressão é a que for precisa para ele passar. A pressão da carga, a da limitadora no fim do curso, a multiplicação numa câmara fechada e a que fica presa num troço saem todas daí. Antes, cada uma era uma regra escrita à parte.
- **As válvulas que a pressão comanda descrevem-se todas da mesma maneira:** passagens que abrem com uma soma de pressões, em que um piloto com mais área pesa mais. Serve para retenções pilotadas, contrabalanço, sequência, redutoras, compensadores, sensor de carga e divisores.
- **Um acumulador enche e esvazia com o tempo,** pela boca dele, e o gás segue o expoente que se lhe der.
- **Uma retenção pilotada decide-se no princípio de cada passo:** a pressão que a fecha cai assim que ela abre, e tanto aberta como fechada batiam certo com as pressões.
- **Se faltar óleo, abre-se um vazio.** Não aparece óleo que ninguém deu.

## Porquê

O cálculo antigo repartia o caudal por grupos de bombas e impunha pressões. Não tinha onde pôr uma relação de áreas, um dreno com contrapressão ou um compensador, e é disso que são feitas as peças que faltam.

## O que mudou no que já funcionava

Os circuitos de ar dão exatamente o mesmo. Nos de óleo:

- A pressão lê-se com as perdas: mais 0,1 a 0,2 bar com 10 l/min.
- Os tempos dos cilindros mudam menos de 1 %. Com um acumulador, o avanço do ensaio passa de 0,503 para 0,510 s, por causa da queda na boca dele.
- Um motor a 30 bar gira 0,2 % mais devagar, porque o óleo ocupa menos.
- Um cilindro sem saída para o óleo ainda anda até 0,3 % do curso, que é o que o óleo preso cede.

## O que se assumiu

| | |
|---|---|
| Compressibilidade do óleo | 1,4 GPa |
| Resistência das peças que ainda não têm a da ficha | 0,0005 bar·min²/l², quase nada, para os projetos antigos ficarem como estavam |
| Boca de um acumulador | 0,011 bar·min²/l²: 10 bar a 30 l/min |
| Gás do acumulador que já existe | Temperatura constante, como estava |

## O que ficou de fora

- **A temperatura do óleo.** Entrou com os permutadores: ver a [decisão 35](35-alimentacao-de-oleo.md).
- Golpes de aríete: um troço tem uma só pressão, sem ondas.

## Onde se vê

`rede/liquido.rs` e `oleo/montagem.rs`, na crate `fluidos`; as provas em `tests/calculo/oleo.rs` e `oleo_valvulas.rs`, contra contas feitas à parte.
