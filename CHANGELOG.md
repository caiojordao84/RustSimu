# Notas das versões

O que mudou para quem usa o RustSimu. Os pacotes estão na [página de versões](https://github.com/caiojordao84/RustSimu/releases).

## 0.0.4A

**No navegador**

- **O RustSimu abre-se também numa página, sem instalar nada:** <https://caiojordao84.github.io/RustSimu/>. Tem as mesmas peças, a mesma simulação e os mesmos exemplos.
- Os projetos, as preferências e as bibliotecas ficam guardados no navegador, nesse aparelho, e não são enviados. Para ter um ficheiro, use «Guardar uma cópia».

**Rede elétrica**

- **A simulação calcula a tensão e a corrente de cada lâmpada, bobina e resistência**, e o painel mostra-as com a potência. Uma lâmpada com tensão a menos não acende, e uma bobina não atrai.
- A resistência tem o seu valor em ohms e duas avarias: resistência alterada e interrupção. Já não faz de fio entre os dois polos.
- Duas baterias em série somam as tensões. Duas fontes com tensões diferentes no mesmo ponto são assinaladas, cada uma com a TAG da outra.
- A fonte CA/CC e o conversor CC/CC mostram também o que consomem.
- Os díodos retificam em alternada: meia onda, ponte de quatro e ponte de seis. As leituras mostram o valor eficaz.
- Um gerador de 10 Hz ou mais já não fica sempre ligado: as cargas trabalham com o valor eficaz dele.
- **Três peças novas: condensador, condensador polarizado e bobina.** Carregam e descarregam no tempo certo: um relé pode cair mais tarde, uma ponte pode ter filtro. O polarizado avisa se estiver ao contrário.
- **Treze peças novas de eletrónica:** LED de várias cores, LED bicolor e de cátodo comum, díodo Zener, transístores NPN, PNP, JFET, MOSFET e IGBT, optoacoplador e fonte de corrente. Cada uma segue a curva dela, com os valores da folha de características, e pode ter uma interrupção ou um curto-circuito.
- **Oito peças que se lembram do que se passou, ou que trabalham com luz e com sinais pequenos:** tirístor, TRIAC, DIAC, transístor unijunção, fotodíodo, fotodíodo com lâmpada, e amplificador operacional com e sem bornes de alimentação. Um tirístor fica ligado até a corrente falhar, e um TRIAC com um DIAC faz um regulador de luz.
- **Sete resistências novas:** termístores NTC e PTC que aquecem com a corrente, varístor, LDR com e sem lâmpada, potenciómetro e potenciómetro duplo. A temperatura, a luz e o cursor mudam-se com a simulação a correr.
- **A resistência tem código de cores,** com 4, 5 ou 6 faixas: escolhe-se uma cor e o valor muda, ou o contrário. Tem também tolerância, coeficiente de temperatura e potência máxima, com aviso.
- **Os fusíveis fundem pela curva deles:** FF, F, M, T, TT ou uma à medida, com a corrente nominal. Uma sobrecarga pequena demora, um curto-circuito funde logo, e só abre o polo que levou corrente a mais. Com uma corrente nominal pequena demais, um fusível de um projeto antigo pode agora fundir.
- **Nove aparelhos de medida:** voltímetro, amperímetro, ohmímetro, multímetro, osciloscópio de dois canais, medidor de fator de potência, wattímetro, wattímetro trifásico e cronómetro. Com a simulação a correr, carregue num deles: abre-se uma janela com as leituras, o gráfico ou o ecrã, e com os botões e o seletor. As medições guardam-se em CSV.
- **O osciloscópio tem disparo, cursores e medidas automáticas,** e avisa quando o sinal é depressa demais para as amostras.
- Um aparelho mal ligado engana-se como um verdadeiro: um ohmímetro num circuito com tensão avisa, e um amperímetro em paralelo faz um curto-circuito.
- **Quatro peças novas de sensores e sinalização:** sensor de força, sensor Hall com roda dentada, lâmpada com terra e lâmpada de dois filamentos. Uma lâmpada com fuga para a terra faz disparar o diferencial.
- As lâmpadas e os sinais sonoros têm tensão e potência nominais, e duas avarias: interrupção e curto-circuito.
- Os LED brilham conforme a corrente, com a cor escolhida.
- O díodo tem tensão de rutura e pode ser normal, Schottky ou TVS. As tensões depois de um díodo podem mudar umas décimas em projetos antigos.
- **O transformador monofásico dá a tensão que diz.** Com «230/24V», o secundário tem 24 V, e não 230 V como até aqui; também se podem escrever as espiras. Se um projeto contava com os 230 V, mude o valor do transformador.
- **A ponte retificadora dá a tensão que sai dela,** e não 24 V fixos: com 230 V à entrada são cerca de 207 V de valor médio. Tem queda, resistência, tensão de rutura e avarias.
- **O transformador trifásico tem espiras e quatro ligações** (Yy0, Dd0, Dy11 e Yd11), e o secundário fica isolado do primário. Com «400/230V» dá 230 V entre fases.
- **A fonte trifásica** dá a tensão escrita nela, gasta conforme o rendimento, e só trabalha com as três fases e a tensão mínima.
- **As alimentações com vários condutores** (L+N, F+N+PE, 3F+PE e 3F+N+PE) têm tensão e frequência, e pode interromper-se um condutor, até o neutro ou a terra.
- **Os seccionadores fusíveis fundem pela curva do cartucho,** só no polo que levou corrente a mais, que aparece a vermelho com o elo partido. O seccionador continua fechado: abra-o e feche-o para trocar o cartucho.
- Um gerador ou uma alimentação com dois polos vindos de um `.ct` entram agora como as peças certas, com a onda, a amplitude e a frequência.
- Novo exemplo: Fonte de 24 V com Filtro.
- **Os motores de contínua arrancam, abrandam e travam como os verdadeiros:** a rotação, o binário e a corrente saem da placa do motor, da tensão e da carga. O painel mostra-os com o rendimento. Num projeto antigo com o motor a 24 V, este roda agora devagar: a placa inicial é de 220 V, e muda-se nas propriedades.
- **Seis peças novas de máquinas:** motor universal, motor universal com campo separado e termóstato, motor de contínua série e em derivação, bancada de ensaio e ligação mecânica de eixos.
- A bancada encosta-se ao eixo do motor e trava-o, empurra-o ou segura-lhe a velocidade. Dois eixos também se unem com uma ligação mecânica.
- Novo exemplo: Arranque Livre e Rotor Bloqueado.
- Os fios das baterias, das fontes contínuas, do alternador e das fases à parte têm a cor da linha deles.

**Ar comprimido**

- **Quinze peças novas de alimentação e tratamento:** compressores, depósitos, filtros e separadores de água com purga manual ou automática, lubrificador, arrefecedor, secador, distribuidor de 8 saídas, válvula de arranque e unidade de conservação simplificada.
- O ar traz água: os filtros juntam-na no copo, e a purga despeja-a. Um filtro pode ficar entupido.
- **Quinze válvulas direcionais novas**, entre elas de 2, 4, 6 e 8 vias, de rolete escamoteável, de êmbolo, magnética, de alavanca, normalmente abertas, 5/3 pilotada, de terminal de válvulas e o amplificador de baixa pressão.
- As válvulas de ar têm forças, molas, áreas, tempos de mudança, vazão nominal e tensão mínima da bobina, e três avarias: carretel preso, fuga e centro pressurizado. A mola tem de vencer o atrito, e o piloto tem de vencer a mola.
- Todos os escapes têm borne: pode ligar-lhes um silenciador ou uma reguladora de caudal.
- Uma eletroválvula também muda com o comando manual, carregando nela.
- **Vinte e quatro peças novas de bloqueio, caudal e pressão:** retenções simples, com mola e pilotadas, bocal, estranguladora, orifícios, reguladora de caudal dupla, contador, temporizadores em segundos, sensor de anel, reguladoras de pressão de 2 e 3 vias, com manómetro, compensadores e vacuostato.
- **Doze peças novas de vácuo e de comando:** geradores de vácuo de alta vazão e com sopro, válvula economizadora, válvulas de sequência e de comutação por vácuo, módulos de passo A e B, sequenciador de 12 passos, comando bimanual e dois blocos de segurança redundantes.
- **Quinze atuadores novos:** um cilindro configurável, cilindros de haste passante, de hastes gémeas, de várias posições e sem haste, motor de ar com escape central, atuadores rotativos com e sem carga, e músculos pneumáticos com e sem cilindros.
- **Quatro medidores novos:** o manómetro diferencial, o indicador de pressão e dois caudalímetros, que mostram l/min ou os litros já passados.
- Os cilindros têm diâmetros, massa, ângulo de montagem, força externa, atrito, amortecimento no fim do curso e fugas. Uma carga pesada trava-os, e uma força maior do que a do ar leva-os para trás.
- Os motores de ar têm binário, inércia e consumo, e param se a carga for maior do que podem.
- Um motor de ar pode dar impulsos a um contacto com a TAG dele.
- Novo exemplo: Medir um Cilindro e um Motor.
- **Os dez atuadores com eletroválvula** passam a trabalhar com forças e com o ar que recebem: têm vazão, reguladores de velocidade, tempos e tensão mínima da válvula, diâmetros, massa e avarias. A velocidade dos projetos antigos passa a ser a abertura do regulador, com o mesmo ritmo.
- A garra pode ter uma peça entre os mordentes, e mostra com que força a aperta. A ventosa com gerador mostra o vácuo em kPa, e larga o que for pesado demais.
- A verificação do projeto já reconhece os contactos acionados pelo curso de um atuador.
- Novo exemplo: Agarrar e Virar uma Peça.
- Os geradores de vácuo têm a curva deles, e uma ventosa só segura o que a força dela aguenta. Carregue na ventosa para lhe tirar ou dar a peça.
- Os manómetros e os reservatórios de ar mostram também o vácuo, com sinal menos.
- Os módulos de passo encostam uns aos outros, via com via, sem tubos.
- Os detectores de posição de um bloco de segurança são contactos com a TAG `1B1A` e `1B1B`, para o bloco `1V1`. Estes blocos servem para ensinar o princípio, e não para certificar uma máquina.
- O pressostato, o vacuostato e o conversor têm histerese, e as reguladoras seguram a pressão com o consumo a mudar.
- As reguladoras de caudal e de pressão mudam-se com a simulação a correr, na janela que os variadores já tinham.
- O escape rápido tem a via 3, e a reguladora de pressão também: por ela sai a pressão a mais.
- Uma reguladora de caudal pode encravar aberta ou fechada.
- Novo exemplo: Encher e Esvaziar um Depósito.
- Novo exemplo: Pegar e Largar com Vácuo, com quatro módulos de passo.
- Novo exemplo: Ciclo Pneumático, um ciclo automático sem nada elétrico.
- Um compressor para à pressão escolhida e volta a arrancar quando ela cai.
- Novo exemplo: Central de Ar Comprimido.
- As reguladoras de pressão e a unidade de conservação regulam o ar que recebem, em vez de o darem. Na reguladora, o ar entra por baixo (via 1) e sai por cima (via 2), como a seta mostra.
- O tempo dos temporizadores de ar sai da abertura, da vazão nominal e do volume do depósito, que se mudam nas propriedades. Antes era sempre meio segundo.
- Os cilindros têm curso e posição inicial, em milímetros, e a haste já se desenha nessa posição com a simulação parada.
- Uma reguladora de caudal pode ficar fechada (0 %).
- O ar enche e esvazia os tubos e as câmaras: a pressão sobe e desce com o tempo, e os cilindros andam ao ritmo do ar que entra e que sai.
- Um estrangulador no escape de uma válvula já trava o cilindro.

**Óleo**

- O óleo perde pressão ao passar pelas peças, cede um pouco sob pressão, e os acumuladores enchem e esvaziam com o tempo.
- **Vinte peças novas de alimentação e armazenamento:** unidade hidráulica completa e simples, bombas de caudal variável, de palhetas e movida a ar, bomba-motor reversível, duas centrais com sensor de carga, duas unidades de direção, mangueira de engate rápido, acumulador com bloco de segurança, filtro, arrefecedor, aquecedor, multiplicador de pressão e distribuidores.
- A bomba tem rotação, cilindrada, pressão máxima e fuga. O acumulador tem volume, pré-carga e expoente do gás. Os projetos antigos continuam com o que tinham.
- O caudal da bomba variável e da bomba-motor, e a força no volante de uma direção, mudam-se com a simulação a correr.
- Com um arrefecedor ou um aquecedor na folha, a leitura mostra a temperatura do óleo.
- Um filtro de óleo pode ficar entupido.
- **Vinte válvulas direcionais novas de óleo:** 2/2 de apalpador, 3/2 e 4/2 de alavanca, 4/3 de alavanca e de solenoide com os três centros (fechado, flutuante e em circulação) e as posições nos dois sentidos, e as configuráveis de 2, 3, 5, 6 e 8 vias.
- As direcionais de óleo passam a ter forças, molas, tempos de mudança, perda de pressão e tensão mínima da bobina, e duas avarias: carretel preso e todas as vias unidas. Os projetos antigos continuam quase sem perda de pressão.
- Uma alavanca com entalhes muda uma posição a cada toque, e fica onde a deixar. Vale também para as válvulas de ar.
- A haste de um cilindro pode carregar num apalpador de óleo.
- Uma eletroválvula de óleo também muda à mão, carregando nela.
- **Quarenta peças novas de bloqueio e pressão de óleo:** válvula de bloqueio manual, retenções com mola, pilotadas e duplas, alternância e duas pressões, limitadoras com retenção, compensadas, nos dois sentidos e pilotadas, antichoque, contrabalanço, sequência, prioridade, redutoras de 2 e 3 vias, compensadores, cartuchos e o comando manual de 2 canais.
- A pressão de uma limitadora, de uma redutora ou de uma sequência regula-se com o cursor, com a simulação a correr, e a leitura mostra a pressão em cada via.
- Uma limitadora de óleo abre aos poucos e perde pressão, e uma acabada de colocar começa a abrir a 30 bar. Os projetos antigos continuam com o que tinham.
- A pressão do óleo já não passa, nem por um instante, a máxima da bomba.
- **Vinte peças novas de caudal, atuadores e medida de óleo:** bocal, orifícios, reguladoras de caudal compensadas de 2 e 3 vias, divisores e somadores de caudal, válvula de lavagem, cilindros configurável, com amortecimento e de haste passante, simuladores de carga, atuador rotativo, manómetro diferencial, indicador de pressão e dois medidores de caudal.
- Os cilindros e o motor de óleo têm diâmetros ou cilindrada, massa, atritos, carga em cada sentido, amortecimento, mola e fugas. Uma carga maior do que a pressão vence trava-os. Os projetos antigos continuam com as medidas e a carga que tinham.
- Um cilindro de óleo acabado de colocar tem 16 mm de êmbolo, 10 de haste e nenhuma carga. Eram 40 e 25, com 30 bar de carga.
- As câmaras dos cilindros de óleo mostram qual delas tem pressão.
- Um medidor de caudal com motor dá impulsos a um contacto com a TAG dele, e mostra a rotação e a tensão do tacómetro.
- Novos exemplos: Central de Óleo com Acumulador, Fixar e Prensar em Sequência, Fixar com Pressão Reduzida, e Dois Cilindros a Par.

**Sinais e controlo**

- **Vinte peças novas de sensores de medida:** pressão e vazão, de ar e de óleo, posição do cilindro e conversor de sinais. A parte que mede e a parte elétrica juntam-se pela TAG, e a saída é uma tensão, uma corrente ou um contacto com limites e histerese.
- **Nove blocos de controlo, em circuito e em diagrama:** somador, derivador, ganho, histerese, integrador, atrasos de primeira e de segunda ordem, amplificador diferencial e limitador.
- **Comparador, controlador PID e controlador de estado.** O comparador atua também os contactos com a TAG dele.
- **Dezoito peças proporcionais novas:** válvula 5/3 e reguladora de pressão de ar, válvulas 4/3, estranguladora, limitadoras, redutoras e bomba de óleo, duas válvulas de alavanca, um cartão de valores pedidos, dois solenoides e dois amplificadores. O amplificador comanda a válvula com a TAG dele, e uma régua mostra onde está o carretel.
- As duas válvulas de alavanca puxam-se com a simulação a correr, e ficam a meio do curso.
- **Linha de sinal,** violeta, para ligar os blocos em diagrama. Não é um fio: não leva número nem entra nas listas de cabos.
- Um cilindro com transmissor de posição, PID e válvula proporcional pára onde se lhe pede e volta lá quando a carga muda, da mesma maneira com a simulação devagar ou depressa.
- Novos exemplos: Posição pneumática com carga e Posição hidráulica com carga.
- Os projetos pesados já não andam mais devagar do que o relógio quando um passo demora a calcular.
- **Pressostato eletrónico de ar,** de três fios: comuta com o pressostato de ar da mesma TAG.
- A verificação do projeto já não avisa mal de um detetor ligado em NPN ou a dois fios.
- A verificação do projeto avisa de um sensor sem peça que medir, de uma malha de blocos sem nenhum atraso e de blocos sem um zero na folha.

**Folha**

- **Régua de distâncias:** largue-a perto de um cilindro e ela encaixa nele, recebe a TAG e anda com ele. Cada marca tem o nome do sensor, um início e um fim em milímetros, e atua os contactos e as válvulas de rolete com esse nome. Na simulação, um triângulo mostra onde vai o cilindro.
- **Com a simulação parada, um fim de curso ou uma válvula que o cilindro já deixa atuados aparecem atuados,** com uma seta.
- **A imagem fica dentro do projeto** e já não depende do ficheiro. Roda, espelha-se, mantém a proporção ao esticar, e sai em PDF, SVG, PNG e `.qet`. Num DXF sai só o contorno com o nome.
- Uma imagem, um retângulo ou uma elipse podem ficar à frente do esquema. O texto alinha-se à esquerda, ao centro ou à direita.
- A lista de peças pode ter uma linha por aparelho, e ordena-se pela TAG, pela descrição ou pela quantidade.
- O preenchimento de um retângulo ou de uma elipse já não se perde num `.qet`.
- Novo exemplo: Régua com Três Sensores.

**Abrir circuitos do FluidSIM (`.ct`)**

- Vêm a régua de distâncias, encaixada no cilindro dela, a lista de peças e o pressostato eletrónico de ar.
- Vêm também a abertura das reguladoras de caudal, a pressão das reguladoras, o tempo e a contagem dos relés, o curso e a posição inicial dos cilindros.
- Os sensores magnéticos, indutivos, capacitivos e óticos e o contacto comutador funcionam, ligados ao cilindro ou à bobina deles.
- Vêm as válvulas de 2 e de 4 vias, a 3/2 de apalpador e mais dois cilindros.
- Vêm a válvula de sequência, os módulos de passo e o sequenciador, já a funcionar.
- Vêm a estranguladora, a retenção pilotada, o temporizador e o contador de ar, já a funcionar, e o caudal nominal das reguladoras.
- Os cilindros vêm com os diâmetros, a massa, o ângulo e o amortecimento que tinham, e cada construção com o desenho dela.
- O relatório de conversão diz «Apenas desenho» quando uma peça ainda não simula.

**A saber ao atualizar**

- **Um segundo de simulação dura um segundo,** mesmo com projetos grandes: antes, a simulação atrasava-se um pouco. As imagens já não esperam por ela, e os botões da lista de comandos respondem logo ao rato.
- O transformador trifásico tem o secundário isolado. Se um projeto contava com as fases da rede do outro lado, ligue as cargas entre as fases do secundário.
- A unidade de conservação começa em 0,4 MPa nas peças novas, e uma reguladora com pressão a mais na saída deita-a fora.
- Um circuito em que o ar vinha só de uma reguladora ou de uma unidade de conservação, sem fonte, precisa agora de uma fonte de ar comprimido. A verificação do projeto (`F8`) avisa.
- Numa reguladora de pressão já colocada, as vias ficam no mesmo sítio, mas os números 1 e 2 trocaram. Se o ar entrava por cima, vire a peça ou troque os tubos.
- Os cilindros de ar já não andam sempre à mesma velocidade: o avanço é mais rápido do que o recuo, e um cilindro de mola recua mais devagar.
- Uma eletroválvula de ar só muda com ar na via 1 (ou no piloto externo, nas configuráveis que o têm).
- Uma 5/2 de impulso precisa das duas bobinas: com uma só, já não volta sozinha. A verificação do projeto avisa.
- As válvulas de rolete seguem o cilindro que tiver a TAG delas, tal como os fins de curso.
- As válvulas mudam em 20 a 30 ms, e o cilindro inverte logo que o fim de curso fecha, a 95 % do curso.
- O pressostato e o conversor novos começam em 0,3 MPa, e a reguladora de caudal nova começa toda aberta. As que já tinha ficam como estavam.
- A etiqueta de uma peça de ar ou de óleo ao alto já não fica por cima do tubo.
- Um cilindro de ar novo tem 20 mm de diâmetro e haste de 8 mm. Os que já tinha guardam 32 e 12 mm.
- O cilindro de duplo efeito passou a ter amortecimento regulável, e o desenho mostra-o. Nos que já tinha está todo aberto e não trava.
- O motor de ar anda mais devagar do que antes: 30 rpm a 6 bar, a gastar 21 l/min. A cilindrada e o atrito mudam-se nas propriedades.
- Um gerador de vácuo só aspira com alguma coisa ligada à via 2, e ganhou o borne 3, o do escape.
- A caixa tracejada à volta de uma peça já não se enche de cor quando ela atua.
- Um temporizador de ar já colocado passa a demorar cerca de 0,1 s: acerte a abertura.

## 0.0.3

**Desenhar**

- Uma peça largada sobre os fios corta-os e fica em série. Os bornes alinhados ligam-se sozinhos, e ao apagar um contacto ou uma proteção o fio volta a fechar.
- As três fases traçam-se de uma vez, com ou sem neutro.
- **Blocos prontos:** sete circuitos completos para pôr na folha, e os que guardar da sua seleção.
- **Copiar um aparelho faz outro aparelho:** ao colar, duplicar ou arrastar com `Ctrl` uma bobina com os contactos dela, ficam todos com a mesma TAG nova. Antes, os contactos colados continuavam a obedecer à bobina original. Um contacto copiado sozinho continua na dele.
- **Fios numerados** por potencial, com secção e comprimento, e **cabos** com condutores marcados por número ou cor.
- **Bibliotecas de símbolos** próprias, a partir de `.svg`, e um **editor de símbolos** com guia ilustrado em PDF.
- Os símbolos elétricos foram redesenhados, e os fios encostam às peças também nas folhas exportadas.

**Projeto**

- **Vários projetos abertos** ao mesmo tempo, cada um no seu separador.
- **Árvore de folhas**, por local e função.
- **Legenda da folha** com modelos e um editor próprio.
- **Verificação do projeto** (`F8`): o que ficou por ligar ou por acabar, na parte elétrica, no ar e no óleo.
- A folha no ecrã tem agora a medida do papel.

**Listas e relatórios**

- **Relatórios do projeto:** capa, índice, peças por aparelho, réguas de bornes, ligações e cabos, em PDF, Excel e CSV.
- **Tabela de peças** dentro da folha, sempre atualizada.
- **Catálogo de artigos** com preços, fotografias e fichas técnicas, e importação da tabela de preços do fornecedor.

**Abrir circuitos do FluidSIM (`.ct`)**

- Os tubos chegam a direito aos bornes e as ligações são exatamente as do ficheiro. Muitos saíam na diagonal, cortados ao meio ou nem apareciam.
- As válvulas trazem os comandos do original (piloto de ar, solenoide, rolete, botão, alavanca, mola), com a pilotagem ligada.
- As reguladoras de caudal e as válvulas de simultaneidade vêm de pé, como no original, e ligadas ao circuito.
- O rolete e os sensores ficam ligados ao cilindro que os aciona, pela régua de deslocamento do ficheiro.
- O gerador de sinal, o voltímetro e os controladores têm desenho próprio, com os bornes na grelha e com nome. Ainda não simulam.
- A legenda da folha traz o nome e a data do ficheiro, e a folha é maior do que A4 quando o desenho não cabe.

**Corrigido**

- O PDF com mais de uma folha saía em branco.
- Os fios de potência perdiam a cor da fase em arranques estrela-triângulo e com inversão de sentido.
- Os números dos fios não saíam nas folhas exportadas.
- As letras da folha saíam das caixas ao afastar o zoom.
- A lista de ligações de um borne mudava de ordem de cada vez que se abria.
- Uma válvula de duas posições só com comando manual, sem mola, volta à posição de repouso ao segundo toque.
- Ao abrir um projeto antigo com peças que mudaram de tamanho, os fios religam-se em ângulo reto.
- No Android, o botão Voltar fecha a janela aberta, larga a ferramenta ou para a simulação. Antes saía logo do programa.
- No Android, os botões do fundo das janelas já não ficam por baixo dos botões do sistema.
- Num tablet ao alto ou numa janela estreita, a lista dos relatórios já não fica por cima dos botões.
- A legenda de um `.cad` do CADe_SIMU vinha com campos trocados: a data no subtítulo e o nome do ficheiro na revisão. Ao gravar em `.cad` acontecia o mesmo.
- Os exemplos têm agora o título e a data certos na legenda.

**A saber ao atualizar**

- Os projetos da 0.0.2 abrem como antes.
- Nos `.ct`, as peças digitais, os sinais analógicos e o GRAFCET ainda não vêm. O relatório de conversão diz o que ficou de fora.
- Um projeto já guardado a partir de um `.cad` fica com a legenda que tinha: acerta-se nas propriedades da folha, ou abrindo o `.cad` outra vez.
- O `.cad` não tem lugar para o subtítulo nem para a revisão: não vão ao exportar.
- A interface antiga, feita em Iced, deixou de fazer parte do código.

## 0.0.2

- A aplicação passou a ser uma só para computador, tablet e telemóvel, feita em Slint, em todos os pacotes.
- Primeiro APK para Android.
- Peças de ar e de óleo redesenhadas, com todas as vias à vista.
