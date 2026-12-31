# Lote E: a revisão dos desenhos e do modelo

30/12/2026. Completa os [critérios do lote](Lote-E-criterios.md), que mandam.

## Os desenhos

O [comparador](revisao-lote-e.html) cobre as 59 fichas, todas na grelha e com os bornes fixos entre estados. Os bornes foram conferidos nas páginas públicas das fichas: 42 têm os bornes certos e 17 são de corrigir (o comparador FS495 tinha sido dado como certo por engano). A espessura do traço e o visor de alguns sensores são acertos à parte. Estão todos aprovados, família a família.

### Sensores (20)

Redesenhados em [revisao-lote-e-sensores.html](revisao-lote-e-sensores.html), aprovados em 30/12/2026 e no programa. Resolve os três pontos de baixo e aproxima as peças dos medidores já aprovados: o mesmo corpo de caudal, o triângulo do ar ou do óleo na via, e as vias do óleo com `1` e `2`. Nas partes elétricas, uma marca cheia mostra onde está cada saída.

- **FS122:** falta a segunda tomada de ar. A peça mede duas pressões, uma por saída. A parte elétrica dela (FS434) já tem as duas saídas.
- **Espessura do traço:** nas partes que medem é mais fina do que no resto. Fica igual em todas.
- **Visor:** `0 bar` e `0 L/min` são texto fixo no desenho. O valor tem de ser escrito pelo programa.

### Blocos de controlo (18)

Os 18 blocos e os 3 controladores estão redesenhados em [revisao-lote-e-controle.html](revisao-lote-e-controle.html), aprovados em 30/12/2026 e no programa.

- **FS356 a FS364, em circuito:** os bornes `24V` e `0V` passam a `A1` e `A2`. A alimentação destes blocos é simétrica (por exemplo, +15 V e −15 V), e o zero é interno. A saída não passa da menor das duas tensões.
- **Símbolos trocados, nas duas vistas:** a histerese era um pulso e passa a laço. O atraso de segunda ordem estava desenhado a oscilar; com o amortecimento de origem não oscila, e só com um amortecimento abaixo de 1 é que passa do valor final. O amplificador diferencial só subtrai, e o ganho é uma linha a direito.
- **FS365 a FS373, em diagrama:** precisam de uma ligação de sinal, que não é um condutor nem um tubo.

### Controladores (3)

- **FS495:** tem uma só entrada. A referência é um ajuste, não um borne: sai o `w`.
- **FS497:** a velocidade e a aceleração calculam-se da medida `x`, não do erro.
- O PID (FS496) e o de estado (FS497) trabalham a 24 V, com os bornes certos.

### Proporcionais (18)

Redesenhadas em [revisao-lote-e-proporcionais.html](revisao-lote-e-proporcionais.html), a partir das páginas públicas das fichas. Aprovadas em 30/12/2026 e no programa. Os corpos são os das peças de óleo e de ar já aprovadas.

- **FS094 e FS232:** têm um só solenoide, com a posição do carretel medida. Sai o segundo.
- **FS095:** ganha o borne da tensão pedida (`w`).
- **FS234:** o centro liga `A`, `B` e `T`, com `P` fechada. Estava todo fechado.
- **FS235:** é uma válvula de duas posições, não um estrangulamento.
- **FS236 e FS237:** `P` em cima e `T` em baixo. A FS237 ganha o dreno do estágio piloto (`Y`).
- **FS239:** tem `P`, `A` e o dreno do piloto. Não tem `T`. No símbolo da ficha o dreno chama-se `X`; aqui é `Y`, como na FS237.
- **FS240:** as vias ficam pela ordem `A`, `T1`, `B` e `P2`, `P1`, `T2`, com a retenção em `P2`.
- **FS241:** alavancas e quatro vias de pilotagem (`X11` a `X22`) em vez de solenoides. Vê-se na fotografia da ficha; o texto não o diz.
- **FS412:** as entradas são `I1`, `I2` e `I3`. Saem os textos do desenho.
- **FS586:** ganha a alimentação e a entrada do pedido, que é uma tensão.
- **FS587 e FS588:** o solenoide faz parte da peça, e saem os bornes de corrente.
- **O curso:** a casa que vale fica inteira debaixo das vias, e uma régua mostra quanto abriu. A meio do deslocamento, a via `A` ficava por cima da coluna da `B`.

## O modelo

- **A medida e a parte elétrica são duas peças** ligadas pela TAG, como nos critérios. Ver a [decisão 53](../decisoes/53-uma-medida-traz-a-qualidade.md).
- **FS420** só representa o curso do solenoide: não comanda nenhuma válvula.
- **FS586, FS587 e FS588** ligam-se à válvula pela TAG; a de dois canais usa duas. A corrente máxima é a da válvula ligada.

## Valores das fichas, para juntar às provas

| Ficha | Montagem | Esperado |
|---|---|---|
| FS094 | Pedido de 0, 5 e 10 V | Um extremo, o centro e o outro extremo |
| FS232 | Pedido de −10, 0 e +10 V | Um extremo, o centro e o outro extremo |
| FS236 e FS237 | 0 V e 10 V | Abre na pressão nominal mínima e na máxima |
| FS437 | Os dois sinais, a meio dos 50 mm | A meio de 2 a 10 V e de 4 a 20 mA: 6 V e 12 mA |
| FS438 | Valores de origem | Cada saída tem os dois limites dela, 1 e 8 V, e muda em 1 ms |
| FS495 | Referência mais ou menos meia histerese | Liga em cima e desliga em baixo |

## Os 59 lugares e as fichas

A página dos critérios deixou os lugares por identificar. São estes, pela ordem do comparador.

| Lugar | Ficha | Nome |
|---|---|---|
| S01 | FS117 | Pressão analógica de ar |
| S02 | FS118 | Pressão de ar com indicador |
| S03 | FS121 | Medidor analógico de vazão de ar |
| S04 | FS122 | Pressão de ar · duas saídas digitais |
| S05 | FS123 | Pressão de ar · saída analógica e digital |
| S06 | FS124 | Vazão e volume de ar |
| S07 | FS254 | Pressão analógica de óleo |
| S08 | FS255 | Pressostato eletrônico de óleo |
| S09 | FS258 | Medidor analógico de vazão de óleo |
| S10 | FS428 | Encoder de deslocamento |
| S11 | FS429 | Pressão pneumática · saída analógica |
| S12 | FS430 | Pressão hidráulica · saída analógica |
| S13 | FS431 | Pressostato de óleo · três saídas |
| S14 | FS432 | Vazão de ar · saída analógica |
| S15 | FS433 | Vazão de óleo · saída analógica |
| S16 | FS434 | Pressão de ar · dois limiares |
| S17 | FS435 | Pressão de ar · sinal misto |
| S18 | FS436 | Vazão e volume · três saídas |
| S19 | FS437 | Transmissor de posição |
| S20 | FS438 | Conversor de sinais |
| B01 | FS356 | Somador de três entradas · circuito |
| B02 | FS357 | Derivador · circuito |
| B03 | FS358 | Ganho proporcional · circuito |
| B04 | FS359 | Histerese · circuito |
| B05 | FS360 | Integrador · circuito |
| B06 | FS361 | Atraso de primeira ordem · circuito |
| B07 | FS362 | Atraso de segunda ordem · circuito |
| B08 | FS363 | Amplificador diferencial · circuito |
| B09 | FS364 | Limitador · circuito |
| B10 | FS365 | Somador de três entradas · diagrama |
| B11 | FS366 | Derivador · diagrama |
| B12 | FS367 | Ganho proporcional · diagrama |
| B13 | FS368 | Histerese · diagrama |
| B14 | FS369 | Integrador · diagrama |
| B15 | FS370 | Atraso de primeira ordem · diagrama |
| B16 | FS371 | Atraso de segunda ordem · diagrama |
| B17 | FS372 | Amplificador diferencial · diagrama |
| B18 | FS373 | Limitador · diagrama |
| C01 | FS495 | Comparador com histerese |
| C02 | FS496 | Controlador PID |
| C03 | FS497 | Controlador de estado |
| P01 | FS094 | Direcional proporcional 5/3 |
| P02 | FS095 | Regulador proporcional de pressão de ar |
| P03 | FS130 | Bomba de deslocamento proporcional |
| P04 | FS232 | Válvula de controle 4/3 |
| P05 | FS233 | Direcional proporcional 4/3 |
| P06 | FS234 | Direcional 4/3 · sobreposição independente |
| P07 | FS235 | Estranguladora proporcional |
| P08 | FS236 | Válvula de alívio proporcional |
| P09 | FS237 | Alívio proporcional pilotado |
| P10 | FS238 | Redutora proporcional de três vias |
| P11 | FS239 | Redutora proporcional pilotada |
| P12 | FS240 | Direcional proporcional 6/3 de alavanca |
| P13 | FS241 | Bloco de controle com sinal de carga LS |
| P14 | FS412 | Cartão de valores de referência |
| P15 | FS420 | Unidade de ajuste proporcional |
| P16 | FS586 | Solenoide com controle de posição |
| P17 | FS587 | Amplificador proporcional · um canal |
| P18 | FS588 | Amplificador proporcional · dois canais |
