# Os projetos de exemplo

São os que aparecem no menu Projetos e em Arquivo › Exemplos, e vão nos pacotes. Quase todos estão nos quatro formatos,
`*.toml`, `*.json`, `*.qet` e `*.cad`, para se poder experimentar cada um.

| Projeto | O que mostra |
|---|---|
| Partida Direta | Arrancar e parar um motor, com autorretenção e relé térmico |
| Inversão de rotação motor trifásico | O motor nos dois sentidos, com um contactor para cada um |
| Estrela triângulo sem inversão de rotação | Arranque em estrela e, ao fim de 5 s, passagem a triângulo |
| Estrela triângulo com inversão de rotação | O mesmo, nos dois sentidos |
| Estrela triângulo com inversão de rotação automático | O ciclo inteiro sozinho: um sentido, uma pausa e o outro |
| Ligação três motores | Três motores que arrancam em estrela-triângulo, um a seguir ao outro |
| Partida de Motores Escalonada | Três motores com 7 s entre eles e um sinal no fim |
| Exemplo Desconexão | Um segundo motor que fica ligado 30 s depois de se parar o primeiro |
| EnchimentodeTanqueFluido | Encher um tanque até ao nível, esperar e esvaziar |
| Fonte de 24 V com Filtro | Transformador, ponte e condensador a alimentar um relé e duas lâmpadas. Feche F1, carregue em S1 e abra o osciloscópio para ver a ondulação. Ao abrir F1, o condensador segura o relé mais um bocado; com outra capacidade, segura mais ou menos |
| Arranque Livre e Rotor Bloqueado | O mesmo motor de contínua duas vezes, com um fusível de 2 A. Feche F1: arranca livre e o fusível aguenta. Feche F2: com o rotor travado passam quase 17 A, e o fusível funde |
| Ciclo Eletropneumático | Um cilindro que avança e recua sozinho, com eletroválvula e fins de curso |
| Ciclo Pneumático | O mesmo ciclo só com ar, sem nada elétrico: válvula de impulso pilotada, roletes, botão para um ciclo e alavanca para contínuo |
| Central de Ar Comprimido | Do compressor ao cilindro: arrefecer, guardar, filtrar, secar, regular, lubrificar e distribuir. O ar só chega à máquina ao ligar a válvula de arranque |
| Encher e Esvaziar um Depósito | Uma reguladora segura a rede a 4 bar com um bocal a soprar, e um depósito enche devagar e esvazia depressa pela reguladora de caudal |
| Pegar e Largar com Vácuo | Quatro módulos de passo encostados: o cilindro desce, a ventosa agarra, o cilindro sobe e larga. Só segue com o vácuo feito; afaste a peça da ventosa e o ciclo espera |
| Medir um Cilindro e um Motor | Um cilindro com um caudalímetro na alimentação e um manómetro diferencial entre as duas câmaras: vê-se quanto o empurra a andar e parado. Dê-lhe uma fuga, e o caudal já não volta a zero. Ao lado, um motor de ar e o que ele gasta |
| Agarrar e Virar uma Peça | Uma garra e um atuador rotativo com a eletroválvula embutida: a garra fecha-se, e só com a peça agarrada é que se vira. Ao desligar, larga primeiro e volta depois. Ponha a largura da peça a zero, e já não vira |
| Central de Óleo com Acumulador | Uma bomba pequena leva mais de seis segundos a avançar o cilindro. Ligue o acumulador na alavanca do bloco, deixe-o encher, e o mesmo avanço demora meio segundo |
| Fixar e Prensar em Sequência | Uma alavanca de três posições e dois apalpadores, sem nada elétrico: o primeiro cilindro fixa, e só no fim do curso dele o segundo prensa. A voltar é ao contrário. No centro os cilindros ficam onde estão e a bomba descarrega |
| Fixar com Pressão Reduzida | Uma redutora segura a peça a 20 bar enquanto a linha sobe para prensar, e uma válvula de sequência só deixa prensar depois de fixar. Os dois manómetros mostram a diferença; durante a simulação, regule a redutora com o cursor |
| Dois Cilindros a Par | Um divisor de caudal reparte o óleo por dois cilindros com cargas diferentes. Comece por puxar a 0V1 com a 0V3 aberta: o de menos carga vai à frente, e só depois anda o outro. Feche a 0V3 e repita: avançam a par |
| Posição pneumática com carga | Um cilindro em pé segura 10 kg a 50 mm. Ligue S1 e ele sobe para 100 mm: um cartão pede a posição, um transmissor mede-a, e um PID abre a válvula proporcional até as duas serem iguais. Abra o osciloscópio para ver o pedido e a medida. Pare, mude a massa do cilindro ou os ganhos do PID, e veja o que muda |
| Posição hidráulica com carga | O mesmo com óleo: chega mais depressa ao sítio e quase não dá pela carga |
| Régua com Três Sensores | Um cilindro vai e vem sozinho entre dois sensores marcados numa régua. Parado, o 1S1 aparece já atuado, com uma seta. Ligue S1: o triângulo da régua acompanha o cilindro, e a lâmpada acende só entre os 80 e os 130 mm. Mude o início ou o fim de uma marca nas propriedades da régua, e veja o que muda |
| Prensa Eletro-hidráulica | A central de óleo e o cilindro numa folha, a potência e o comando noutra |

O que cada um tem de fazer, botão a botão, está em `crates/rustsimu-core/tests/simulacao/roteiros.rs`, em `tests/fluidos/exemplos.rs` e, na fonte de 24 V, no rotor bloqueado e nas duas posições com carga, em `tests/pecas/rede_propria.rs`, `folha_das_maquinas.rs`, `posicao.rs` e, na régua, `folha_da_regua.rs`. Um exemplo não pode
ter TAGs repetidas nem avisos na verificação do projeto. Um projeto só de ensaio vai para
[`tests/fixtures/`](../crates/rustsimu-core/tests/fixtures/README.md).
