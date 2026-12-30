# Lote C · Rede elétrica com valores

Proposta de aceitação do RustSimu · 29/12/2026

**Pronto quando** as propriedades reais alimentarem a rede em CC, CA e trifásico, a bancada e os instrumentos reproduzirem as provas aplicáveis, as 71 fichas e as 16 peças próprias tiverem rastreabilidade, FS408–FS411 forem importadas com equivalência elétrica, as 18 folhas e os projetos de referência mantiverem os estados aprovados e a LE01 cumprir o orçamento de desempenho acordado.

## Sequência proposta para o roadmap

- [ ] C1. Ligar propriedades, unidades e bornes ao cálculo de cada ramo. Separar conectividade, valores instantâneos e estados lógicos. Verificar CC e conservação.
- [ ] C2. Resolver armazenamento de energia, condições iniciais, transitórios e CA. Validar filtros, ressonância, neutro e potências.
- [ ] C3. Declarar o modelo e as limitações de cada semicondutor. Cobrir polaridade, regiões de operação, transições e falhas de convergência.
- [ ] C4. Ligar instrumentos e sinalização ao relógio de simulação. Verificar carga, escala, RMS, aquisição e erros de ligação.
- [ ] C5. Reconciliar catálogo e provas por ID. Fechar importação, regressões e fluidez. Guardar as evidências de cada execução.

## Âmbito e inventário

O roteiro indica 23 + 13 + 20 + 15 = 71 fichas, além de 16 próprias. São 87 registos a conferir, sem presumir 87 desenhos. Há 21 desenhos de fontes aprovados e duas ferramentas da folha. O HTML visível confirma o LED unificado e a prévia de medição demonstrativa. A lista dinâmica não ficou acessível. As famílias abaixo são candidatas a conferir, sem declaração de ausência individual. A revisão visual não prova funcionamento.

**Regra de catálogo.** Criar símbolo próprio se mudarem a função elétrica, a identificação gráfica ou os bornes. Usar variantes para cores, valores e perfis. Guardar pontes, divisores, associações, filtros e retificadores como projetos. Uma ponte encapsulada de quatro pinos pode ter símbolo próprio. Manter o arranque estrela–triângulo com eixo, contactores e proteção no Lote D.

**Ficha mínima.** ID estável, origem FS ou própria, desenho e estados, pinos com papéis e polaridades, unidades, parâmetros, modelo, limites, aliases .ct, prova e projeto. Contabilizar separadamente aprovado visualmente, integrado, testado e aprovado em uso. Acrescentar um botão para exportar estes campos do visualizador.

## Como comparar

- **Regime.** CC estacionária para polarização. CA de pequeno sinal linearizada no ponto de operação. Transitório para retificação, disparos, PWM, saturação e carga inicial. Não usar fasores isolados para produzir comutação.
- **Convenção.** Vab = Va − Vb. Corrente de a para b. P absorvida = média de v(t)i(t). S = Vrms·Irms. FP = P/S se S > 0. Em ondas deformadas separar Q fundamental e distorção. Integrar no tempo, ponderando cada intervalo se o passo variar.
- **Tolerâncias propostas.** Comparar erro absoluto ≤ piso + tolerância relativa × módulo da referência. Pisos de 10 µV, 10 nA, 10 µW ou uma unidade do último algarismo indicado para outras grandezas. Usar a expressão sem arredondamento quando disponível. CC linear 0,1%, CA e transitórios 0,5%, semicondutores 1% sob o mesmo modelo. Fase ±1° fora de amplitude nula. Eventos ± um passo máximo, com passo ≤ 1% do menor intervalo relevante. Estados e contagens exatos.
- **Conservação.** Por nó, residual de corrente ≤ 10 nA + 0,001% da soma dos módulos. Por malha aplicar a mesma regra em tensão com piso de 10 µV. Em transitório comparar energia fornecida com dissipação e variação de energia armazenada. Meta de erro ≤ 1% em relação à energia fornecida ou inicial, a maior das duas, com piso de 1 µJ.
- **Aquisição.** Em regime periódico esperar que dois ciclos consecutivos difiram menos de 0,1% em RMS e pico, depois medir dez períodos completos. Limitar o tempo de espera e assinalar instabilidade. Separar o passo do cálculo, a amostragem do instrumento e a atualização gráfica.
- **Referência externa.** Para modelos sem solução fechada guardar netlist, versão do ngspice, parâmetros, temperatura, condições iniciais e passo. Repetir com passo reduzido até estabilizar. Comparar valores, instantes e curvas na mesma grelha. Uma ficha de fabricante com valores típicos não define por si só uma prova exata.
- **Evidência.** Guardar revisão, máquina, ficheiro, parâmetros, esperado, obtido, erro, CSV e diagnóstico por ID. Testes sugeridos em crates/rustsimu-core/tests/simulacao e tests/pecas. Resultados ainda não executados no RustSimu. Limites de desempenho propostos, sujeitos a aprovação.

## Pesquisa documental

| Referência | Comportamento documentado | Aplicação proposta |
|---|---|---|
| [ngspice · documentação](https://ngspice.sourceforge.io/docs.html) | Modelos de dispositivos e análises SPICE. | Usar como referência externa com modelos e condições idênticos. |
| [LTspice · .step](https://www.analog.com/en/resources/technical-articles/ltspice-using-the-step-command-to-perform-repeated-analysis.html) | Repetição da análise ao variar um parâmetro. | Varrer R, temperatura ou ganho e sobrepor as curvas. |
| [Multisim · multímetro](https://www.ni.com/docs/en-US/bundle/multisim/page/topics/multimeter.html) | Autoescala e parâmetros internos configuráveis. | Fazer o instrumento participar na solução da rede. |
| [Falstad / CircuitJS](https://falstad.com/circuit/) | Circuitos editáveis em execução e indicação local de estado. | Mostrar V, I e P ao apontar para um ramo. Manter as cores atuais. |
| [FluidSIM](https://www.festo.com/pt/pt/e/formacao-tecnica/aprendizagem-digital/simulacao-e-modelacao-virtuais/fluidsim-id_1663056) | Formação com esquemas elétricos, pneumáticos e hidráulicos. | Testar uma ordem elétrica que muda uma válvula e confirmar o estado do atuador. |
| [PLECS · perdas](https://www.plexim.com/products/plecs/thermal) | Comutação ideal com perdas calculadas a partir de dados separados. | Reservar o detalhe térmico para peças parametrizadas. Medir o custo na LE01. |
| [Qucs-S · análise analógica](https://qucs-s-help.readthedocs.io/en/latest/overview/simulation-types/analog.html) | Análise temporal com excitação e condições de simulação configuráveis. | Separar ponto de operação, varrimento CC, pequeno sinal CA e transitório. |

## Catálogo para conferência

| Grupo | Família | Critério |
|---|---|---|
| Fontes e ligações | Referência de potencial, terra de proteção, neutro, borne, junção e cruzamento | Distinguir referência matemática, PE e N. Mostrar ponto de união. FS414/415 continuam ferramentas da folha. |
| Fontes e ligações | Fonte de tensão e de corrente CC/CA, bateria e gerador de funções | Amplitude de pico ou eficaz explícita, fase, offset, frequência, impedância interna, limites, seno, quadrada, pulso, triangular e rampa. Prever PWL por tabela. |
| Fontes e ligações | Fonte trifásica de três ou quatro fios | Tensão entre linhas ou fase–neutro, ordem de fases, frequência, impedância por fase e neutro acessível. |
| Fontes e ligações | Fontes dependentes VCVS, VCCS, CCVS, CCCS | Extensão. Dois portos com polaridade, ganho em V/V, A/V, V/A ou A/A. Úteis para modelos equivalentes. |
| Passivos | Resistência, reóstato e potenciómetro | 2/2/3 bornes. Bandas como editor da resistência. Tolerância, potência nominal, coeficiente térmico, posição e lei do cursor. |
| Passivos | Condensador polarizado e não polarizado, variável | Capacidade, tensão inicial, ESR, fuga e tensão nominal. Alertar para inversão. Nunca inverter os bornes automaticamente. |
| Passivos | Bobina, indutâncias acopladas e transformador | L, resistência do enrolamento, corrente inicial, pontos e relação. Extensão para tomada central e acoplamento k. |
| Passivos | NTC, PTC, LDR e varístor | Definir curva, unidade e domínio de temperatura, iluminância ou tensão. Não substituir por resistência constante sem indicar simplificação. |
| Passivos | Extensómetro e resistência ajustável de precisão | Extensão para Wheatstone. ΔR/R = fator de gauge × deformação. Modelar a ponte com quatro braços. |
| Semicondutores | Díodo PN, Schottky, Zener e TVS | A/K, sentido, fuga, resistência série, rutura e potência. TVS bidirecional como variante identificada. Capacitância e recuperação ficam para perfil avançado. |
| Semicondutores | LED e fotodíodo | Conservar o LED unificado do HTML. Distinguir antiparalelo, cátodo comum e eventual ânodo comum. Expor corrente por canal. Fotodíodo com corrente ótica e corrente de escuro. |
| Semicondutores | BJT NPN e PNP, Darlington e fototransístor | B/C/E, setas e regiões de operação. Darlington e deteção ótica como extensões. Mostrar Ib, Ic, Vce, potência e saturação. |
| Semicondutores | MOSFET N/P, JFET N/P e IGBT | G/D/S ou G/C/E. Distinguir enriquecimento e depleção. Mostrar díodo de corpo quando aplicável. IGBT com díodo antiparalelo opcional. |
| Semicondutores | SCR, TRIAC e DIAC | A/K/G, MT1/MT2/G e dois terminais. Disparo, engate, manutenção, polaridade e estado. DIAC com tensão de disparo e retorno. |
| Semicondutores | Operacional e comparador | Entradas +/−, saída e alimentações explícitas ou documentadas. Limites, corrente máxima, histerese. Extensões para slew rate, largura de banda e coletor aberto. |
| Semicondutores | Optoacoplador e regulador linear | Extensões. Manter isolamento ótico, CTR e saturação. No regulador, entrada, comum, saída, margem de regulação e limite de corrente. |
| Medida | Multímetro digital | COM, V/Ω, mA e A. Seletor, escala, autoescala, sinal, OL, retenção, fusível virtual e parâmetros do instrumento. Não duplicar o motor dos medidores individuais. |
| Medida | Voltímetro, amperímetro e ohmímetro | Conservar instrumentos dedicados. Perfis ideal e com carga. Corrente de teste e tensão de conformidade configuráveis. |
| Medida | Osciloscópio, sonda diferencial e sonda de corrente | Dois canais mínimos, referência explícita, AC/DC/GND, V/div, s/div, ×1/×10, cursores, trigger, pausa, captura única, exportação CSV. XY e FFT como extensões. |
| Medida | Wattímetro, analisador trifásico e contador de energia | Bornes de tensão e corrente separados, sentido de potência, P, S, FP, Wh, frequência e sequência. Q fundamental identificado quando houver distorção. |
| Medida | Frequencímetro, medidor LCR e traçador I–V | Extensões. Distinguir medição em circuito de ensaio independente. Declarar frequência, amplitude e modelo série/paralelo do LCR. |
| Medida | Lâmpada, sinalizador, buzzer e cronómetro | Estado por potência ou limiar com histerese. Brilho graduado, filamento aberto e tempo simulado. Evitar som contínuo durante pausa. |
| Peças próprias | 16 entradas a reconciliar | Registar ID local, nome, bornes ordenados, modelo, variante, prova e equivalente FS quando existir. Não atribuir números FS por dedução. |

## Rede CC e leis de circuito

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C01 | Ohm e potência | 12 V em 1 kΩ. Inverter a fonte. | +12 e −12 mA. A resistência dissipa 144 mW nos dois casos. |
| C02 | Kirchhoff nos ramos | 12 V → 1 kΩ → nó A → (2 kΩ ∥ 2 kΩ) → 0. | A = 6 V. Entram 6 mA e saem 3 + 3 mA. Cada malha dá 12 − 6 − 6 = 0 V. |
| C03 | Série e paralelo | 100 Ω e 300 Ω sob 12 V. Ensaiar as duas montagens. | Série 400 Ω, 30 mA, quedas 3 e 9 V. Paralelo 75 Ω, 160 mA. |
| C04 | Wheatstone | Dois divisores de 1 kΩ + 1 kΩ a 10 V. Medir esquerda menos direita. Mudar só o resistor inferior direito para 1,1 kΩ. | 0 V → −238,095 mV. Ao trocar pontas, inverter o sinal. |
| C05 | Thévenin e Norton | Divisor 12 V com 2 kΩ em cima e 1 kΩ em baixo. Ligar carga de 1 kΩ. | Em vazio 4 V. Rth = 666,667 Ω. In = 6 mA. Com carga 2,4 V nos dois equivalentes. |
| C06 | Fonte real | Fonte de 12 V e resistência interna de 2 Ω, carga de 4 Ω. | 2 A, bornes a 8 V, 16 W na carga e 8 W internos. |
| C07 | Fonte de corrente | 2 mA sobre 2 kΩ e depois 10 kΩ, limite de tensão de 5 V com pinçamento ideal. | 4 V e depois 5 V, com 0,5 mA na segunda carga e indicação de limite. |
| C08 | Potenciómetro | 10 kΩ linear a 10 V, cursor a 25% a partir da massa, carga de 2,5 kΩ à massa. | 2,5 V em vazio e 1,42857 V em carga. Nos extremos não criar divisão por zero. |
| C09 | Código de cores | Editar valor e faixas nos dois sentidos. Testar 4, 5 e 6 bandas. | Amarelo/violeta/vermelho/dourado = 4,7 kΩ ±5%. Castanho/preto/preto/vermelho/castanho = 10 kΩ ±1%. Sexta castanha = 100 ppm/K. Rejeitar combinações inválidas. |
| C10 | Tolerância | 4,7 kΩ ±5% a 10 V. Testar extremos sem sorteio. | 4465 a 4935 Ω. Corrente entre 2,026 e 2,240 mA. A tolerância não deve variar a cada passo. |

## Energia, tempo e frequência

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C11 | Condensadores | 10 e 20 µF, inicialmente descarregados. Carregar a 12 V por resistência finita até estabilizar. | Série 6,6667 µF, 80 µC em cada, 8 e 4 V. Paralelo 30 µF, 360 µC no total. |
| C12 | RC de carga | Degrau 0 → 10 V, 1 kΩ, 100 µF descarregado. | τ = 100 ms. Vc(τ) = 6,32121 V e Vc(5τ) = 9,93262 V. Energia final 5 mJ. |
| C13 | RC de descarga | 100 µF inicialmente a 10 V, descarregar por 1 kΩ. | 3,67879 V aos 100 ms. Corrente de carga inicial −10 mA. Sem salto de tensão. |
| C14 | RL | 10 V em 100 Ω e 100 mH em série, corrente inicial zero. | τ = 1 ms. 63,212 mA a 1 ms e 100 mA no limite. Energia final 0,5 mJ. |
| C15 | Bobinas sem acoplamento | 10 e 20 mH em série e em paralelo, corrente inicial zero. | 30 mH e 6,6667 mH. Comparar a inclinação inicial de corrente sob 1 V com 1/L. |
| C16 | Filtro RC | 1 kΩ e 1 µF em série, seno de 1 V eficaz a 159,155 Hz. Referência na entrada. | No C, 0,7071 V a −45°. No R, 0,7071 V a +45°. Ganhos de −3,0103 dB. |
| C17 | RLC série | R = 10 Ω, L = 100 mH, C = 10 µF. Seno de 1 V eficaz, varrer 100 a 250 Hz. | Ressonância a 159,155 Hz. I = 100 mA, fase 0°, Q = 10. VL e VC de 10 V em oposição. |
| C18 | RLC paralelo | Mesmos L e C em paralelo com 1 kΩ, fonte de 1 V eficaz a 159,155 Hz. | IL e IC de 10 mA cancelam-se. A fonte fornece 1 mA. |
| C19 | Amortecimento | Degrau em RLC série com L e C anteriores. Observar Vc para R de 20, 200 e 400 Ω. | Subamortecido com oscilação, crítico e sobreamortecido. R crítico = 2√(L/C) = 200 Ω. |
| C20 | Transformador ideal | Relação Np/Ns = 10, 120 V eficazes, secundário em 12 Ω. | 12 V, 1 A no secundário e 0,1 A no primário. Trocar pontos inverte a fase em 180°. |

## Semicondutores e eletrónica analógica

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C21 | Díodo linear por troços | Fonte de ±5 V, resistência de 1 kΩ, modelo de queda fixa de 0,7 V e fuga zero. | 4,3 mA em direta e 0 A em inversa. O valor fixo aplica-se apenas a este perfil. |
| C22 | Curva exponencial | Impor 0,5 e 0,6 V. Is = 1 pA, n = 1, VT = 25,85 mV, Rs = 0. | I = Is·(exp(V/nVT) − 1). Aproximadamente 0,251 e 12,032 mA. Verificar monotonia. |
| C23 | Zener | 12 V por 680 Ω, Zener ideal inverso de 5,1 V em paralelo com 1 kΩ. | Iz = 5,047 mA, Pz = 25,74 mW. Com carga de 100 Ω deixa de regular e a saída cai para 1,538 V. |
| C24 | LED | 5 V, 330 Ω e LED de queda fixa de 2 V. Inverter e depois testar dois canais com resistências próprias. | 9,091 mA em direta. Apagado em inversa abaixo da rutura. Brilho por corrente de canal. IR e UV com indicador didático separado. |
| C25 | Meia onda | Seno de 10 V de pico, 50 Hz, díodo ideal, carga de 1 kΩ. | Média de 3,1831 V, eficaz total de 5 V, repetição a 50 Hz. |
| C26 | Ponte completa | Mesmo seno, ponte de quatro díodos ideais, sem condensador. | Média de 6,3662 V, eficaz total de 7,0711 V e 100 Hz. Com 0,7 V por díodo o pico passa a 8,6 V. |
| C27 | Filtragem | Ponte ideal anterior com 1 Ω de fonte, 1 kΩ e 100 µF. Repetir com 220 µF após estabilização. | Medir máximo menos mínimo por período. A ondulação diminui e mantém 100 Hz. Comparar com referência transitória. I/(2fC) é estimativa. |
| C28 | BJT em região ativa | NPN com emissor à massa, β = 100, base a 20 µA, coletor ligado a 10 V por 1 kΩ. Sem efeito Early. | Ic = 2 mA, Ie = 2,02 mA, Vce = 8 V. Espelhar polaridades no PNP. |
| C29 | BJT em comutação | Mesmo circuito, Ib de 0 e 200 µA. Vce(sat) = 0,2 V e fuga nula. | Corte com Vce = 10 V. Saturação com Ic = 9,8 mA. Não extrapolar β na saturação. |
| C30 | MOSFET | NMOS simplificado, fonte à massa, 12 V por 10 Ω ao dreno. R ligado = 0,1 Ω a Vgs = 10 V. | A 0 V bloqueia. A 10 V conduz 1,18812 A, Vds = 118,812 mV. Inverter para testar díodo de corpo e repetir espelhado em PMOS. |
| C31 | Tirístor SCR | Modelo IL = 20 mA, IH = 10 mA. Aplicar pulso de gate suficiente com corrente principal de 30 mA e retirar o pulso. | Continua ligado a 15 mA, desliga a 5 mA. Novo pulso a apenas 15 mA não mantém condução após retirada. |
| C32 | TRIAC | Carga resistiva, seno de 10 V eficazes, disparo simétrico a 90° em cada semiciclo, modelo ideal. | 7,0711 V eficazes na carga, média zero. Bloqueia na passagem da corrente por zero até novo disparo. |
| C33 | Operacional inversor | ±12 V, entrada por 10 kΩ, realimentação de 100 kΩ, entrada + à massa. Limites de saída ±11 V. | 0,2 V → −2 V. 2 V → −11 V. Ao reduzir a entrada, recuperar o regime linear. |
| C34 | Seguidor e comparador | Seguidor ideal a 2 V sobre 1 kΩ. Depois comparador com limiares 1 e 2 V, saída inicial baixa. | Seguidor fornece 2 mA. Percurso 0 → 2,1 → 1,5 → 0,9 V produz baixo, alto, alto, baixo. |
| C35 | Roda livre | RL de 100 mH e 100 Ω a 100 mA, abrir a alimentação mantendo díodo ideal em paralelo com o conjunto RL. | Corrente contínua no instante da abertura e 36,788 mA após 1 ms. Não inventar caminho quando o díodo é retirado. |

## Instrumentos e sinalização

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C36 | Carga do voltímetro | 10 V sobre dois resistores de 10 MΩ em série. Medir o inferior em modo ideal e com entrada de 10 MΩ. | 5 V e 3,33333 V. A leitura da bancada também muda quando o instrumento físico entra na rede. |
| C37 | Amperímetro | 1 V em 1 Ω, inserir em série shunt de 0,1 Ω. | 1 A ideal e 0,90909 A com shunt. Queda de 90,909 mV no instrumento. Em paralelo com fonte ideal, sinalizar sobrecorrente ou conflito conforme modelo. |
| C38 | Ohmímetro | Circuito sem alimentação, corrente de teste de 1 mA com limite de 3 V, dois resistores de 1 kΩ em paralelo. | 500 mV → 500 Ω. Aberto → OL. Com tensão externa ou carga residual acima do limite, suspender injeção e avisar. |
| C39 | Continuidade e díodo | Perfil com sinal abaixo de 30 Ω e libertação acima de 40 Ω. Testar 20 → 35 → 50 Ω. Depois díodo a 1 mA com limite de 3 V. | Som ligado, ligado, desligado. Com queda fixa de 0,7 V, indicar 0,700 V em direta e OL em inversa. |
| C40 | Eficaz verdadeiro | Onda retangular de 0 a 10 V, 25% de ciclo ativo, 100 Hz, 10 ciclos completos. | DC = 2,5 V. RMS total = 5 V. AC sem média = 4,33013 V. Identificar o modo no visor. |
| C41 | Capacímetro | 10 µF descarregado, corrente constante de 100 µA. Cronometrar de 1 a 2 V. | 100 ms. C = IΔt/ΔV = 10 µF. Indicar se medição em circuito tem caminhos paralelos. |
| C42 | Osciloscópio | Seno de 1 kHz, 2 V de pico e offset +1 V. 0,2 ms/div, 1 V/div, dez divisões horizontais. | 2 períodos, 4 Vpp, máximo 3 V, mínimo −1 V, RMS total 1,73205 V. Em AC ideal sem média, traço centrado em 0. |
| C43 | Disparo e memória | Mesmo seno. Normal em +1 V ascendente, depois +4 V. Single com 25% de pré-disparo. | Primeiro traço estável. Segundo aguarda disparo sem fabricar amostras. Single congela uma captura com um quarto anterior ao evento. |
| C44 | Dois canais | A = sen(2π·1000t) V, B atrasado de 250 µs. Medir A−B e cursores. | B a −90°. A−B tem pico de √2 V. Em modo de massa comum sinalizar referências incompatíveis. Em diferencial medir entre os pontos. |
| C45 | Sonda e aquisição | Sonda ideal ×10 em sinal de 10 V de pico. Amostrar seno de 900 Hz a 1 kS/s sem filtro, depois a 20 kS/s. | Entrada de 1 V, visor compensado de 10 V. Primeiro registo aparenta 100 Hz e deve avisar de subamostragem quando detetável. Segundo recupera 900 Hz. |
| C46 | Wattímetro | 100 V e 2 A eficazes senoidais, corrente atrasada de 60°. Inverter só a bobina de corrente. | P = 100 W, S = 200 VA, Q = +173,205 var, FP = 0,5. Após inversão, P = −100 W. |
| C47 | Energia e cronómetro | Carga de 60 W durante 120 s simulados, com pausa de 5 s reais. | 7200 J = 2 Wh. Cronómetro em 120 s. Mudar velocidade de reprodução não altera a energia. |
| C48 | Lâmpada e falha | Modelo resistivo de 24 V e 6 W, depois 12 V e depois filamento aberto. | 96 Ω, 6 W e 1,5 W. Brilho decrescente. Avaria aberta dá corrente nula mesmo com tensão presente. |

## Trifásico e distribuição

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C49 | Estrela equilibrada | 400 V eficazes entre linhas, 50 Hz, 3 × 40 Ω em Y. | 230,940 V por ramo, 5,7735 A por linha, 4 kW no total e corrente de neutro nula. |
| C50 | Triângulo equilibrado | Repetir com as mesmas resistências em Δ. | 400 V e 10 A por ramo, 17,3205 A por linha e 12 kW. Razão de potências Δ/Y = 3. |
| C51 | Equivalência Y–Δ | Comparar estrela de 40 Ω por braço sem neutro com triângulo de 120 Ω por lado. | Entre quaisquer dois terminais, terceiro livre, 80 Ω em ambos. Com rede de 400 V, ambos consomem 4 kW. |
| C52 | Neutro interrompido | Fases de 230 V a 0°, −120°, +120°. Estrela de 23, 46 e 46 Ω. Abrir o neutro. | Antes, 5 A no neutro em módulo. Depois, ponto estrela a +57,5 V relativos ao neutro da fonte. Tensões de ramo 172,5 e duas de 263,498 V. |
| C53 | Sequência de fases | Trocar L2 e L3 numa carga Y equilibrada. Examinar os cruzamentos ascendentes a 50 Hz. | ABC → ACB. Intervalo de 6,6667 ms entre fases sucessivas. Potência resistiva inalterada. |
| C54 | Dois wattímetros | Rede de três fios equilibrada a 400 V, 10 A de linha, FP = 1. Comum de tensão em L2, correntes em L1 e L3. | 3464,10 W em cada, soma de 6928,20 W. Repetir com FP indutivo de 0,4 e confirmar uma leitura negativa. |
| C55 | Ponte trifásica | Seis díodos ideais, 400 V entre linhas, 50 Hz, carga resistiva sem filtro nem sobreposição. | Tensão média 3√2·400/π = 540,19 V. Seis pulsos por período, ondulação a 300 Hz. |

## Integração e robustez

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| C56 | Referência flutuante | Duas ilhas independentes com uma fonte e uma resistência cada. Ligar uma sonda ideal entre ilhas. | Cada malha resolve localmente. Diferença entre ilhas indeterminada. Nenhuma ligação física criada pela referência numérica. |
| C57 | Conflito elétrico | Fontes ideais de 5 e 12 V em paralelo. Retirar a segunda sem fechar o projeto. | Diagnóstico com os dois identificadores e nós. Sem NaN no visor, sem congelar. Solução de 5 V após correção. |
| C58 | Convergência temporal | Repetir RC, ponte filtrada e SCR com passo máximo h, h/2 e h/4. Guardar os eventos. | Os dois últimos resultados respeitam o limite de erro e a sequência de comutações coincide. Falha de convergência fica explícita. |
| C59 | Propriedades reais | Editar 1 kΩ para 2 kΩ sob 12 V na folha, guardar, reabrir e iniciar pela bancada. | 12 → 6 mA em todos os leitores. Nenhuma impedância de teste manual. Conservar unidade, perfil e orientação. |
| C60 | Importação .ct | Quatro amostras mínimas, uma por FS408–FS411. Fixar antes a correspondência aprovada de símbolos, propriedades e pinos. | 4/4 com equivalência elétrica após importar e reabrir. Registar pol1, pol2 e Generator separadamente. Não inferir o quarto mapeamento pelos nomes. |
| C61 | Compatibilidade | Gravar a versão base e repetir as 18 folhas de fontes, incluindo lâmpadas nas duas primeiras e X1 na terceira. Repetir nos projetos existentes. | Comparar estados, cores, verificações, sequência e tempos por roteiro. Exigir zero diferenças sem aprovação explícita. |
| C62 | LE01 | Mesma máquina, versão release e folha completa. Aquecer 10 s e medir 3 × 60 s com F5, zoom, comando e osciloscópio. | Proposta por execução a 1× em ecrã de 60 Hz. p95 de quadro ≤ 20 ms, p99 ≤ 33,4 ms, p95 comando→imagem ≤ 100 ms e ≥ 0,98 s simulados/s real. |

## Referências técnicas complementares

- [Tektronix · aquisição](https://www.tek.com/en/documents/poster/oscilloscope-fundamentals-capturing-your-signal)
- [Tektronix · referências](https://www.tek.com/en/documents/technical-brief/floating-oscilloscope-measurements-and-operator-protection)
- [Fluke · True RMS](https://www.fluke.com/pt-pt/saber-mais/blog/aplicacoes-eletricas/o-que-e-true-rms)
- [Hioki · multímetro](https://www.hioki.com/download/38163#page=24)
- [DigiKey · bandas](https://www.digikey.com/en/resources/conversion-calculators/simple-page)
- [NI · Wheatstone](https://www.ni.com/en/shop/data-acquisition/sensor-fundamentals/measuring-strain-with-strain-gages.html)
- [OpenStax · Kirchhoff](https://openstax.org/books/college-physics-2e/pages/21-3-kirchhoffs-rules)
- [OpenStax · RC](https://openstax.org/books/college-physics/pages/21-section-summary)
- [OpenStax · RLC](https://openstax.org/books/college-physics-ap-courses/pages/23-12-rlc-series-ac-circuits)
- [AAC · estrela e triângulo](https://www.allaboutcircuits.com/textbook/alternating-current/chpt-10/three-phase-y-delta-configurations/)
- [AAC · retificação](https://www.allaboutcircuits.com/textbook/semiconductors/chpt-3/rectifier-circuits/)
- [ST · engate](https://www.st.com/resource/en/application_note/cd00003854-thyristors-and-triacs-latching-current-stmicroelectronics.pdf#page=1)
- [TI · comando de gate](https://www.ti.com/document-viewer/lit/html/SLUA944A/GUID-3AA5FC51-E07A-447D-BF5C-FCA0C9C08D65)
- [ngspice · díodos](https://ngspice.sourceforge.io/docs/ngspice-41-manual.pdf#page=134)