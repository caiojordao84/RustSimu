# Fichas das nossas peças

[Voltar ao plano](README.md)

As peças da biblioteca que a coleção de referência não tem. A ficha é nossa: diz o que a peça faz, os ajustes com a faixa e o valor inicial, e o que nela se pode avariar. O teste `pecas` confere a declaração de cada peça com ela, como faz com o [`Fichas.md`](Fichas.md).

Uma ficha chama-se `RS` e o tipo da peça.

## Atuadores com a eletroválvula embutida

Cada um é um pequeno circuito dentro de uma peça: uma eletroválvula de comando direto, dois reguladores de velocidade e o atuador. O cálculo é o das peças soltas.

- **Comando.** Um solenoide liga com tensão entre os bornes dele, ou quando liga a bobina com a TAG escrita nas propriedades. Abaixo da tensão mínima não comuta. A válvula comuta também sem ar.
- **Dois solenoides ao mesmo tempo.** Uma válvula biestável fica onde estava, e uma de três posições vai ao centro.
- **Ar.** Só entra pela via 1. Um tubo de óleo nessa via não conta. Um escape com um regulador ou um silenciador ligado sai por ele.
- **Reguladores.** Nos de duas câmaras estrangulam o ar que sai: a dianteira no avanço e a traseira no recuo. Nos de uma câmara, o ar que entra e o que sai dela.
- **Mola e centro.** Só a mola move o atuador sem ar. No centro fechado o ar fica preso, e o atuador para assim que ele se equilibra; no centro em exaustão fica solto.
- **Fins de curso.** As TAGs das propriedades acionam contactos, detectores e válvulas de rolete, nesta folha e nas outras: até 5 % do curso o recuado, a partir de 95 % o avançado, e a 5 % da posição intermediária o do meio.

A percentagem dos reguladores fica onde os projetos antigos tinham a velocidade. O valor inicial dá o mesmo ritmo: cerca de um segundo por curso a 6 bar. Uma eletroválvula que a peça não pode ter, num projeto antigo, passa à que faz o mesmo com as vias dela.

<a id="RS3003"></a>
### RS3003 · Alimentação F+N

**Peça** · `3003` · bornes `L`, `N`

Uma fase e o neutro, com a tensão entre os dois.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |

**Falhas para ensaiar**

- Condutor interrompido

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Condutor | L, N | L |

<a id="RS3005"></a>
### RS3005 · Alimentação trifásica com terra

**Peça** · `3005` · bornes `L1`, `L2`, `L3`, `PE`

Três fases com 120° entre elas. A tensão é a de cada fase; entre fases há 1,732 vezes mais.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |

**Falhas para ensaiar**

- Condutor interrompido

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Condutor | L1, L2, L3, PE | L1 |

<a id="RS3007"></a>
### RS3007 · Alimentação trifásica com neutro e terra

**Peça** · `3007` · bornes `L1`, `L2`, `L3`, `N`, `PE`

Três fases com 120° entre elas, o neutro e a terra de proteção.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |

**Falhas para ensaiar**

- Condutor interrompido

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Condutor | L1, L2, L3, N, PE | L1 |

<a id="RS3011"></a>
### RS3011 · Alimentação F+N+PE

**Peça** · `3011` · bornes `L`, `N`, `PE`

Uma fase, o neutro e a terra de proteção.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |

**Falhas para ensaiar**

- Condutor interrompido

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Condutor | L, N, PE | L |

<a id="RS3013"></a>
### RS3013 · Ponte retificadora

**Peça** · `3013` · bornes `~`, `~`, `+`, `-`

Quatro díodos iguais: o 1 e o 2 vão das entradas para o `+`, o 3 e o 4 do `-` para as entradas. A saída é a onda retificada, com a queda de dois díodos.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Tensão de referência | 0.1 ... 100 V | 0.7 |
| Corrente de referência | 1 ... 10000 mA | 12.6 |
| Resistência em série | 0.001 ... 1000 Ohm | 0.0341512 |
| Corrente de saturação | 1E-15 ... 100 A | 7.02767E-9 |
| Tensão de ruptura | 1 ... 10000 V | 1000 |

**Falhas para ensaiar**

- Diodo interrompido
- Diodo em curto-circuito

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diodo | 1, 2, 3, 4 | 1 |
| Diodo | 1, 2, 3, 4 | 1 |

<a id="RS3017"></a>
### RS3017 · Transformador trifásico

**Peça** · `3017` · bornes `1U`, `1V`, `1W`, `2U`, `2V`, `2W`

Três núcleos iguais. As espiras são as de cada enrolamento, e as duas tensões escritas no valor («380/220V») são entre fases. Os centros das estrelas não têm borne.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Grupo de ligação | Yy0 (estrela-estrela), Dd0 (triângulo-triângulo), Dy11 (triângulo-estrela), Yd11 (estrela-triângulo) | Yy0 (estrela-estrela) |
| Indutância 1 | 1E-3 ... 1E4 mH | 595 |
| Espiras 1 | 0.001 ... 50000 | 600 |
| Espiras 2 | 0.001 ... 50000 | 600 |
| Coeficiente de acoplamento | 0 ... 1 | 0.99 |
| Resistência do fio | 0.001 ... 10000 Ohm | 10 |

<a id="RS3018"></a>
### RS3018 · Fonte trifásica CA/CC

**Peça** · `3018` · bornes `L1`, `L2`, `L3`, `PE`, `+`, `-`

Uma saída contínua estabilizada. Pede o mesmo às três fases e para sem uma delas. A tensão mínima é entre fases.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz mínima | 10 ... 690 V | 90 |
| Frequência CA mínima | 10 ... 100 Hz | 30 |
| Tensão CC | 0 ... 400 V | 24 |
| Rendimento | 0.1 ... 1 | 0.9 |

<a id="RS5005"></a>
### RS5005 · Fusível seccionador I

**Peça** · `5005` · bornes `1`, `2`

Um cartucho na lâmina. Abre e fecha à mão. Fundir não o abre: troca-se o cartucho abrindo e voltando a fechar.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5006"></a>
### RS5006 · Fusível seccionador I+N

**Peça** · `5006` · bornes `1`, `N`, `2`, `N`

Um cartucho na fase; a lâmina do neutro não tem elo. Abre e fecha à mão. Fundir não o abre: troca-se o cartucho abrindo e voltando a fechar.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5007"></a>
### RS5007 · Fusível seccionador II

**Peça** · `5007` · bornes `1`, `3`, `2`, `4`

Dois cartuchos, cada um com a corrente do seu polo. Abre e fecha à mão. Fundir não o abre: troca-se o cartucho abrindo e voltando a fechar.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5008"></a>
### RS5008 · Fusível seccionador III

**Peça** · `5008` · bornes `1`, `3`, `5`, `2`, `4`, `6`

Três cartuchos, cada um com a corrente do seu polo. Abre e fecha à mão. Fundir não o abre: troca-se o cartucho abrindo e voltando a fechar.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5009"></a>
### RS5009 · Fusível seccionador III+N

**Peça** · `5009` · bornes `1`, `3`, `5`, `N`, `2`, `4`, `6`, `N`

Três cartuchos nas fases; a lâmina do neutro não tem elo. Abre e fecha à mão. Fundir não o abre: troca-se o cartucho abrindo e voltando a fechar.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS10500"></a>
### RS10500 · Cilindro simples efeito, retorno por mola

**Peça** · `10500` · bornes e vias `Y1+`, `Y1-`, `1`, `3`

Com tensão em Y1, a válvula leva o ar da via 1 à câmara traseira e o cilindro avança. Sem tensão, a câmara sai pela via 3 e a mola recolhe a haste, mesmo sem ar na rede.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 3/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 3/2 Monoestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em repouso | 0 ... 10 MPa | 0.15 |
| Pressão da mola no fim do curso | 0 ... 10 MPa | 0.2 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10501"></a>
### RS10501 · Cilindro simples efeito, avanço por mola

**Peça** · `10501` · bornes e vias `Y1+`, `Y1-`, `1`, `3`

Em repouso está avançado, seguro pela mola. Com tensão em Y1, o ar entra na câmara dianteira e recolhe a haste. A posição inicial conta-se do repouso.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 3/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 3/2 Monoestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em repouso | 0 ... 10 MPa | 0.15 |
| Pressão da mola no fim do curso | 0 ... 10 MPa | 0.2 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Vazamento interno
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10502"></a>
### RS10502 · Cilindro de dupla ação

**Peça** · `10502` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Y1 avança e Y2 recua. A câmara dianteira sai pela via 3 e a traseira pela 5; com uma 4/2, as duas saem pela 3.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Biestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10503"></a>
### RS10503 · Cilindro sem haste

**Peça** · `10503` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Como o de dupla ação, com um carro por fora do corpo. As duas câmaras têm a mesma área: avança e recua com a mesma força e a mesma velocidade.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Biestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10504"></a>
### RS10504 · Cilindro magnético, para sensores reed

**Peça** · `10504` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Como o de dupla ação. O íman do êmbolo aciona os detectores que têm a TAG dos fins de curso da peça, nas pontas e na posição intermediária.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Biestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10505"></a>
### RS10505 · Cilindro de haste passante

**Peça** · `10505` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Como o de dupla ação, com a haste dos dois lados: as áreas são iguais, e a força e a velocidade também.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Biestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10506"></a>
### RS10506 · Garra

**Peça** · `10506` · bornes e vias `Y1+`, `Y1-`, `1`, `3`, `5`

Y1 fecha os mordentes e a mola da válvula abre-os. Uma peça entre eles para-os antes do fim, e a garra aperta-a com a força do êmbolo: a pressão de cada câmara pela área dela. Sem peça, os mordentes tocam-se. Com uma válvula de dois solenoides, o segundo é o da bobina com a TAG de Y2.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Monoestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Diâmetro do êmbolo | 1 ... 1000 mm | 32 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Abertura entre os mordentes | 1 ... 500 mm | 60 |
| Largura da peça a agarrar | 0 ... 500 mm | 0 |
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Vazamento interno
- Fuga na câmara traseira
- Fuga na câmara dianteira
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Fuga traseira | 0 ... 1000 l/(min.bar) | 1 |
| Fuga dianteira | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="RS10507"></a>
### RS10507 · Ventosa com gerador de vácuo

**Peça** · `10507` · bornes e vias `Y1+`, `Y1-`, `1`, `3`

Y1 leva o ar da via 1 ao ejetor, que aspira a ventosa e solta o ar pela via 3. Segura a peça enquanto a força do vácuo chegar para a carga vezes o fator de segurança.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 3/2 Monoestável, 5/2 Biestável | 3/2 Monoestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Vácuo máximo | -0.999 ... 0 bar | -0.85 |
| Pressão de trabalho no vácuo máximo | 0.1 ... 20 bar | 5 |
| Consumo de ar a 600 kPa | 1 ... 1000 l/min | 11.6 |
| Vazão máxima de sucção | 0.1 ... 1000 l/min | 6 |
| Posição | 0 ... 1 | 0 |
| Diâmetro | 1 ... 1000 mm | 20 |
| Carga a elevar | 0.001 ... 1000 kg | 0.1 |
| Fator de segurança | 0.1 ... 100 | 1 |
| Vazamento | 0 ... 1000 l/min | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido

<a id="RS10508"></a>
### RS10508 · Atuador rotativo

**Peça** · `10508` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Gira entre dois batentes: Y1 até ao ângulo máximo e Y2 de volta.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/2 Biestável |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Posição inicial | 0 ... 360 deg | 0 |
| Ângulo máximo de rotação | 1 ... 360 deg | 180 |
| Deslocamento volumétrico | 0.01 ... 1000 l | 0.1 |
| Atrito | 0.01 ... 100 N.m.s/rad | 0.1 |
| Momento de inércia | 0.00001 ... 1 kg.m2 | 0.0001 |
| Torque externo | -1000 ... 1000 N.m | 0 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido
- Vazamento interno

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |

<a id="RS10509"></a>
### RS10509 · Motor reversível

**Peça** · `10509` · bornes e vias `Y1+`, `Y1-`, `Y2+`, `Y2-`, `1`, `3`, `5`

Y1 fá-lo girar no sentido horário e Y2 no contrário. No centro fechado o ar preso trava-o, e fica no ângulo em que parou. O avanço dos reguladores é o sentido horário.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eletroválvula | 4/2 Vias, 5/2 Monoestável, 5/2 Biestável, 5/3 Centro Fechado, 5/3 Centro Exaustão | 5/3 Centro Fechado |
| Vazão nominal da eletroválvula | 0.1 ... 5000 l/min | 40 |
| Tempo de posicionamento | 0.0001 ... 10 s | 0.02 |
| Tempo de retorno | 0.0001 ... 10 s | 0.03 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Regulador de velocidade no avanço | 1 ... 100 % | 50 |
| Regulador de velocidade no recuo | 1 ... 100 % | 50 |
| Torque externo | -1000 ... 1000 N.m | 0 |
| Deslocamento volumétrico | 0.001 ... 5 l | 0.1 |
| Atrito | 0.001 ... 100 N.m.s/rad | 0.5 |
| Momento de inércia | 0.0001 ... 10 kg.m2 | 0.001 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Solenoide Y1 interrompido
- Solenoide Y2 interrompido

## Semicondutores e fonte de corrente

As peças que faltavam ao lado dos díodos, dos LED e dos transístores da coleção. O cálculo é o da [rede por curvas](../decisoes/41-semicondutores-por-curvas.md): cada peça é uma curva entre os bornes, resolvida com o resto do circuito.

<a id="RS1083"></a>
### RS1083 · Fonte de corrente

**Peça** · `1083` · bornes `+`, `−`

Faz passar a corrente pedida, que sai pelo `+`, seja qual for a carga. Se a carga pede mais do que o limite de tensão, a fonte fica nesse limite, a corrente baixa e a peça avisa. Um valor negativo troca o sentido.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente | -10000 ... 10000 mA | 10 |
| Limite de tensão | 0.1 ... 400 V | 24 |
| Ligado | 0 ... 1 | Ativo |

**Falhas para ensaiar**

- Interrupção da corrente
- Corrente incorreta

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente | -10000 ... 10000 mA | 0 |

<a id="RS1084"></a>
### RS1084 · Multímetro

**Peça** · `1084` · bornes `A`, `mA`, `COM`, `V/Ω`

Um aparelho com seletor. As tensões, a resistência, o díodo, a continuidade e a capacidade medem-se entre `V/Ω` e `COM`; as correntes, entre `mA` ou `A` e `COM`, com o circuito aberto e o aparelho em série. As duas entradas de corrente ficam ligadas ao `COM` por uma resistência pequena e um fusível em qualquer posição do seletor, como num aparelho a sério: ligadas a uma fonte, fazem um curto-circuito e queimam o fusível. Nas posições que ensaiam, o aparelho vê primeiro se o circuito tem tensão e, se a tiver, avisa e não mede.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Seletor | Desligado, Tensão contínua, Tensão alternada, Resistência, Diodo, Continuidade, Capacitância, Corrente em mA, Corrente em A | Tensão contínua |
| Resistência de entrada | 0.001 ... 1000 MOhm | 10 |
| Resistência da entrada mA | 1e-3 ... 100 Ohm | 1 |
| Resistência da entrada A | 1e-6 ... 1 Ohm | 0.01 |
| Fusível da entrada mA | 1 ... 10000 mA | 400 |
| Fusível da entrada A | 0.1 ... 100 A | 10 |

**Falhas para ensaiar**

- Fusível mA queimado
- Fusível A queimado

<a id="RS1085"></a>
### RS1085 · Transístor IGBT

**Peça** · `1085` · bornes `C`, `G`, `E`

Conduz do coletor para o emissor quando a tensão entre a porta e o emissor passa o limiar. Com a porta à tensão da ficha e a corrente nominal, a queda é a indicada. A porta não gasta corrente. Em sentido inverso só conduz com o díodo em antiparalelo.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de limiar | 0.5 ... 10 V | 5.5 |
| Queda ligado | 0.5 ... 5 V | 1.8 |
| Corrente nominal | 0.1 ... 1000 A | 20 |
| Tensão da porta, ligado | 5 ... 20 V | 15 |
| Diodo em antiparalelo | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Interrupção da corrente
- Curto-circuito interno

<a id="RS1086"></a>
### RS1086 · Optoacoplador

**Peça** · `1086` · bornes `A`, `K`, `C`, `E`

Um LED e um transístor sem ligação elétrica entre eles. A corrente que o transístor deixa passar é a do LED vezes a relação de transferência, até onde a carga a deixar ir.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de referência | 0.1 ... 100 V | 1.2 |
| Corrente de referência | 1 ... 10000 mA | 10 |
| Relação de transferência | 1 ... 1000 % | 100 |

**Falhas para ensaiar**

- Interrupção da corrente
- Curto-circuito interno

<a id="RS1089"></a>
### RS1089 · LED bicolor de cátodo comum

**Peça** · `1089` · bornes `A1`, `A2`, `K`

Dois LED com o cátodo no mesmo borne: cada um acende com a corrente do ânodo dele, e os dois podem acender ao mesmo tempo.

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Resistência em série | 0.001 ... 1000 Ohm | 9 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de referência | 0.1 ... 100 V | 2 |
| Corrente de referência | 1 ... 10000 mA | 25 |
| Corrente de saturação | 1e-15 ... 100 A | 1e-12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de referência | 0.1 ... 100 V | 2.2 |
| Corrente de referência | 1 ... 10000 mA | 30 |
| Corrente de saturação | 1e-15 ... 100 A | 1e-12 |

**Falhas para ensaiar**

- Interrupção da corrente
- Curto-circuito interno

## Fusíveis de vários polos

Cada polo de fase tem o seu elo, com os mesmos ajustes da [FS281](Fichas.md#FS281): aquece com a corrente que lá passa e funde sozinho. O neutro é uma barra e nunca abre. Fundido, só volta a passar corrente depois de um toque na peça, que troca os elos.

<a id="RS5001"></a>
### RS5001 · Fusível bipolar I+N

**Peça** · `5001` · bornes `1`, `N`, `2`, `N`

Um elo na fase; o neutro é contínuo.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5002"></a>
### RS5002 · Fusível bipolar II

**Peça** · `5002` · bornes `1`, `3`, `2`, `4`

Dois elos, cada um com a corrente do seu polo.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5003"></a>
### RS5003 · Fusível tripolar 3P

**Peça** · `5003` · bornes `1`, `3`, `5`, `2`, `4`, `6`

Três elos. Com um fundido, a carga fica com duas fases.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

<a id="RS5004"></a>
### RS5004 · Fusível tetrapolar IIIN

**Peça** · `5004` · bornes `1`, `3`, `5`, `N`, `2`, `4`, `6`, `N`

Três elos nas fases; o neutro é contínuo.

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Curva de atuação | Personalizada, FF (ultrarrápida), F (rápida), M (média), T (retardada), TT (muito retardada) | M (média) |
| Corrente nominal | 0.01 ... 10000 A | 5 |
| Tempo de atuação a 10 × I nominal | 0.0001 ... 10 s | 0.02 |
| Múltiplo da corrente nominal para atuação em 1 h | 1.21 ... 9.9 | 1.5 |
| Resistência | 0.0001 ... 100 Ohm | 0.01 |

**Falhas para ensaiar**

- Fusível aberto
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 750 |

## Sensores

<a id="RS7577"></a>
### RS7577 · Pressostato eletrónico de ar NA

**Peça** · `7577` · bornes `+`, `-`, `Q`

A parte elétrica de um pressostato de ar: liga a saída quando o pressostato de ar com a mesma TAG fecha, nesta folha ou noutra. A pressão de comutação e a histerese são as dessa peça. Trabalha em corrente contínua, e sem alimentação, ou com os polos trocados, a saída fica solta.

A saída escolhe-se nas propriedades, como nos outros detetores: PNP (do `+` à saída), NPN (da saída ao `-`) ou dois fios (entre `+` e `-`). A verificação do projeto avisa quando não há pressostato de ar com a TAG dele.

Não tem ajustes nem falhas próprios.
