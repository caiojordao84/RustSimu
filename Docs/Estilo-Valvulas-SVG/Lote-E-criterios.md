# Lote E · Sinais analógicos, controlo e proporcionais

RustSimu · Critérios de aceitação propostos · 29/12/2026

**Pronto quando** um cilindro pneumático e um hidráulico seguirem a posição pedida e recuperarem de uma alteração de carga mantida, dentro dos limites de erro e tempo aprovados. A medida tem de vir do sensor físico pela TAG e pela sua saída elétrica. A resposta deve resultar das passagens parciais do carretel, das pressões e da carga. Exigir também equivalência entre circuito e diagrama, diagnóstico de falhas, uma prova por cada uma das 59 fichas, regressões dos lotes A a D e fluidez medida.

## Sequência proposta para o roadmap

- [ ] E1. Resolver as duas partes do sensor por TAG, unidade e âmbito. Ligar a saída ao cálculo elétrico do lote C. Provar escala, orientação, carga e falha. E01–E20.
- [ ] E2. Usar o mesmo cálculo de bloco em circuito e diagrama. Definir o relógio de aquisição, a ordem de atualização, o estado inicial e os limites de cada controlador. E21–E40.
- [ ] E3. Modelar separadamente pedido, corrente da bobina, posição do carretel, área de cada passagem e caudal da rede A ou B. E41–E60.
- [ ] E4. Comparar primeiro a bancada B50 de referência e depois dois circuitos completos. Guardar os projetos «Posição pneumática com carga.toml» e «Posição hidráulica com carga.toml». E61–E70.
- [ ] E5. Testar falhas, integração, estabilidade numérica, gravação e custo em tempo real. E71–E80.

**Inventário.** O visualizador declara 59 fichas em quatro famílias e identifica as leituras como exemplos visuais. A lista dinâmica não ficou acessível. Os índices locais não substituem os IDs das fichas. Contar o par sensor/transmissor como uma ficha quando assim definido pelo catálogo. Para os 18 blocos, registar pelo menos 36 execuções de representação. Não duplicar a contagem de peças.

## Bancada de referência B50 • modelo reduzido

**Finalidade.** Isolar erros do controlador com um degrau de 50 mm reproduzível. Os parâmetros são sintéticos. O modelo de pressão diferencial linearizado aproxima um funcionamento em torno de um ponto de trabalho. Não inclui orifícios não lineares, atrito seco, batentes, cavitação ou saturação da alimentação. Para fechar o lote é obrigatório executar E70 na rede física.

**Ensaio.** Usar unidades SI internamente. Cilindro simétrico de curso 200 mm, A = 0,001 m² por face, massa 10 kg, atrito viscoso b = 400 N·s/m, volume total de referência V = 0,0004 m³. Inicialmente x = 0,05 m, v = 0, Δp = 0 e carretel s = 0. Pedido r de 50 para 100 mm aos 0,5 s. Força resistente F de 0 para 100 N aos 4 s, mantida até 8 s. O movimento positivo aumenta x.

**Planta.** dx/dt = v. dv/dt = (AΔp − bv − F)/m. ds/dt = (u − s)/0,02. Q = 0,0002s − CΔp em m³/s, com s a posição normalizada e Δp = pA − pB em Pa. dΔp/dt = (4β/V)(Q − Av). Óleo com β efetivo de 100 MPa e C = 2×10⁻¹⁰ m³/(s·Pa). Ar com β efetivo de 0,5 MPa e C = 5×10⁻¹⁰ m³/(s·Pa). Estes coeficientes representam o conjunto do ensaio. Não são propriedades universais dos fluidos.

**PID paralelo discreto.** Ts = 0,002 s. Kp = 50 m⁻¹, Ki = 60 m⁻¹s⁻¹, Kd = 1 s/m e Tf = 0,02 s. I e derivada filtrada d iniciam a zero. x anterior = x inicial. A cada amostra aplicar eventos, ler x, calcular e = r − x e d = (Tf d anterior + x − x anterior)/(Tf + Ts). Calcular w = Kp e + I − Kd d e limitar u a [−1,+1]. Guardar amostra antes de atualizar I. Somar Ki Ts e apenas se (w − u)e ≤ 0. Manter u e F constantes até à próxima amostra. Integrar a planta por Runge–Kutta de quarta ordem com quatro subpassos de 0,5 ms.

**Verificação independente.** Em equilíbrio sob 100 N, Δp = F/A = 1 bar e Q = 0. Logo s = CΔp/0,0002, igual a 0,10 no óleo e 0,25 no ar. Sem integral o erro é s/Kp, ou 2 e 5 mm. Com integral, o comando pode manter esta compensação com erro estacionário nulo. No modelo completo uma válvula de centro fechado ideal pode sustentar carga com s = 0.

## Protocolo de aprovação

**Métricas.** Avaliar o movimento em [0,5 s, 4 s) e a carga em [4 s, 8 s]. Sobre-elevação é o excesso positivo máximo acima de 100 mm na primeira janela. Desvio de carga é o máximo de abs(x − 100 mm) na segunda. Acomodação e recuperação contam desde cada evento até à primeira amostra após a última saída da banda de ±1 mm. Exigir permanência até ao fim da janela e pelo menos 0,5 s observados dentro da banda. Erro final é o máximo absoluto entre 7,5 e 8 s. Um ensaio que nunca estabiliza recebe indicação explícita.

**E70 • contrato físico proposto.** Usar os mesmos eventos, massa, atrito, curso e área da bancada. Cilindro de haste dupla, volumes mortos de 100 cm³ por lado, posição inicial 50 mm, câmara A de 150 cm³ e B de 250 cm³. Em óleo, alimentação de 50 bar relativos e retorno a 0 bar relativos. Em ar, alimentação de 6 bar relativos, ambiente de 1 bar absoluto e 20 °C. Começar com pressões iguais de 25 bar relativos no óleo e 4 bar absolutos no ar. Sem atrito seco no ensaio inicial. Garantir pré-equilíbrio antes do degrau.

**Cadeia E70.** Usar uma 4/3 hidráulica e uma 5/3 pneumática de centro fechado, quatro arestas ativas por pares e carretel de primeira ordem de 20 ms. Para o primeiro perfil ideal adotar área máxima de 4 mm² por aresta, Cd de 0,65, sem sobreposição ou fuga. Óleo de 850 kg/m³ e módulo efetivo de 100 MPa. Ar ideal isotérmico, R = 287 J/(kg·K) e bocal isentrópico com γ = 1,4. Ligar LT01 de 0–200 mm a 4–20 mA, fonte de 24 V, entrada de 250 Ω, conversão inversa x = 0,05(Vmed − 1) m. Comando 5 + 5u em volts. Registar o sentido das vias. Para peças de catálogo substituir parâmetros pelos das fichas e versionar o novo cenário.

**Limites iniciais E70 a validar.** Por fluido, fixar os ganhos antes da execução e publicar os valores. Permitir afinação diferente entre ar e óleo. Meta de sobre-elevação ≤ 5 mm, acomodação ≤ 2,5 s, desvio sob carga ≤ 20 mm, recuperação ≤ 2 s e erro final ≤ 0,5 mm. Exigir ausência de batente, falha ou oscilação persistente. Registar ainda a resposta sem I. Não impor a esta válvula o erro estacionário do modelo reduzido. Se os limites falharem, conservar a curva e diagnosticar a causa antes de rever a meta.

**Evidência.** Guardar versão, perfil, condição inicial, parâmetros, ficheiro e CSV com tempo simulado, pedido, medida, qualidade, posição real, velocidade, erro, P/I/D, saída bruta e limitada, corrente, carretel, áreas, pressões, caudais e força. Nos ensaios analíticos aplicar erro ≤ 0,5% da referência mais piso de 0,01 mm, 1 mV, 1 µA, 10 Pa ou 0,001 L/min, conforme aplicável. Eventos digitais exatos na amostra prevista. Para eventos contínuos admitir um passo máximo, limitado a 1% do menor intervalo relevante. Nos balanços de massa por câmara comparar variação armazenada com integral do fluxo líquido, com resíduo ≤ 0,1% da massa inicial mais a massa total admitida multiplicada por 0,001.

**Estado da validação.** A bancada reduzida foi calculada separadamente com 4, 8 e 16 subpassos. Os circuitos completos, o desempenho e a biblioteca do RustSimu ainda não foram ensaiados. Os limites são propostas de engenharia para revisão.

## Pesquisa documental

| Referência | Comportamento documentado | Aplicação proposta |
|---|---|---|
| [Simscape · posição hidráulica](https://www.mathworks.com/help/simscape/ug/hydraulic-actuator-with-analog-position-controller-il.html) | Posicionamento de carga mecânica por válvula hidráulica e referência elétrica. | Validar a cadeia completa em E70. |
| [Simscape · válvula direcional](https://www.mathworks.com/help/hydro/ref/4way2positiondirectionalvalveil.html) | Abertura e passagem de líquido associadas à posição da válvula. | Separar o mapa de cada aresta do estado visual. |
| [Simscape · ar em regime crítico](https://www.mathworks.com/help/simscape/ug/choked-flow-in-gas-orifice.html) | Limitação de caudal em orifício de gás. | Ensaiar a razão de pressões absolutas. |
| [Simulink · anti-windup](https://www.mathworks.com/help/simulink/slref/anti-windup-control-using-a-pid-controller.html) | Limitação condicional e realimentação para evitar acumulação integral. | Comparar com e sem bloqueio da integral. |
| [Modelica · LimPID](https://build.openmodelica.org/Documentation/Modelica%40master.Blocks.Continuous.LimPID.html) | Controlador com limites de saída e anti-windup. | Documentar limites, parâmetros e inicialização por variante. |
| [Siemens · PID_Compact](https://support.industry.siemens.com/cs/attachments/108210036/s71500_pid_control_function_manual_en-US_en-US.pdf?download=true#page=119) | Execução cíclica e transição manual para automático sem salto. | Separar relógio do controlador e apresentação. |
| [python-control · resposta ao degrau](https://python-control.readthedocs.io/en/stable/generated/control.step_info.html) | Métricas de resposta ao degrau e banda de acomodação configurável. | Medir a acomodação sobre a amplitude do degrau com alvo conhecido. |

## Catálogo para conferência

| Grupo | Família | Critério |
|---|---|---|
| Sensores | Pressão absoluta, relativa e diferencial | Expor referência, intervalo e unidade. Distinguir vácuo e pressão negativa relativa. E01–E05, E11–E13. |
| Sensores | Caudal mássico e volumétrico | Sentido, densidade, condições locais e de referência, com unidades explícitas. E14–E15. |
| Sensores | Posição e deslocamento | Origem do curso, orientação, escala, batentes e referência ao cilindro. E16, E70. |
| Sensores | Transmissor e recetor | TAG, alimentação, 0–10 V, ±10 V ou 4–20 mA, impedância, qualidade e falha. E01–E10, E17–E20. |
| Blocos | Somador, subtrator, ganho e desvio | Entradas ordenadas, unidades, sinais e alimentação. E21–E22. |
| Blocos | Produto e divisão | Dimensões de saída e diagnóstico de divisão inválida. E23. |
| Blocos | Limitador, zona morta e histerese | Indicar limites inclusivos, estado inicial e eventual memória. E24–E25, E31. |
| Blocos | Rampa e gerador de referência | Limites de subida e descida em unidades por segundo. E26, E51. |
| Blocos | Integrador, derivador e filtro | Ganho, condição inicial, reset, constante de tempo e saturação. E19, E27–E28. |
| Blocos | Atraso, amostragem e retenção | Base de tempo, fase, fila e comportamento em pausa. E29–E30, E73. |
| Controladores | Comparador | Limiar superior e inferior, polaridade, nível de saída e estado inicial. E31. |
| Controladores | PID | Forma dos ganhos, Ts, filtro D, anti-windup, limites, modo manual, transferência e falha de medição. E32–E37, E61–E70. |
| Controladores | Realimentação de estado | Vetor de estados e unidades, matriz de ganhos, pré-filtro e origem de estados medidos ou estimados. E38–E40. |
| Proporcionais | Direcionais pneumáticas | Via de alimentação, escapes, centro, área por aresta e passagem crítica. E41, E43, E48–E50. |
| Proporcionais | Direcionais hidráulicas | P, T, A, B, curva por aresta, sobreposição, fuga e centro. E42, E44–E47. |
| Proporcionais | Reguladores de pressão e caudal | Margem de compensação, alívio, saturação e limites de alimentação. E56–E57. |
| Proporcionais | Bomba proporcional | Cilindrada, sentido, rendimento e binário de reação. E58, E77. |
| Proporcionais | Solenoides | R, L, força por corrente, curso e mola. E54–E55. |
| Proporcionais | Amplificador e controlo do carretel | Corrente, tensão disponível, medida de posição e erro persistente. E53, E60. |
| Proporcionais | Cartão de valor pedido | Seleção, intervalo, neutro, rampas e resposta à perda de alimentação. E51–E52, E59. |

## TAG e cadeia de medição

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E01 | Ligação física e elétrica | Sensor PT01 de 0–10 bar ligado pela TAG ao transmissor de 4–20 mA. Aplicar 6 bar. | 13,6 mA e 3,4 V em 250 Ω. Alterar pressão sem tocar na parte elétrica e observar a atualização. |
| E02 | Isolamento de canais | PT01 a 2 bar e PT02 a 8 bar, ambos de 0–10 bar. Trocar as TAG dos recetores em edição atómica. | 7,2 e 16,8 mA antes, 16,8 e 7,2 mA depois. Nenhum cruzamento residual. |
| E03 | Origem em falta | Remover o corpo físico com a parte elétrica ainda presente. | Qualidade inválida com TAG e origem em falta. Não apresentar zero como leitura válida. Aplicar política de falha selecionada. |
| E04 | Origem ambígua | Dois produtores PT01 no mesmo âmbito. Inverter ordem de criação. | Recusar associação ambígua e indicar as duas origens. Nenhum vencedor por ordem de inserção. |
| E05 | Tipo incompatível | Vincular um corpo de caudal a uma saída calibrada para pressão. | Recusar grandezas incompatíveis antes de simular. Converter Pa em bar quando ambas forem pressão. |
| E06 | Escopo e cópia | Duplicar subcircuito com par LT01 e editar apenas a cópia. | Cada par possui identidade própria no seu âmbito. Referência externa deve ser explícita. A cópia não altera o original. |
| E07 | Renomeação | Renomear PT01 para PT10 pelo editor da ligação. Guardar, reabrir e desfazer numa sessão de edição. | Uma única associação, nomes consistentes nas duas metades, escala e orientação preservadas. Sem ligações órfãs. |
| E08 | Distribuição do sinal | Consultar a mesma posição em dois blocos ideais e alimentar separadamente duas cargas elétricas em paralelo. | Ambos os blocos leem a mesma amostra. A carga física equivalente é calculada pela rede C e não cria uma segunda origem de sinal. |
| E09 | Simultaneidade | Degrau físico em 100 ms, aquisição de 10 ms alinhada a zero. Política de eventos antes da amostragem. | Leitura nova em 100 ms nas duas vistas. Degrau em 101 ms só aparece aos 110 ms. Um único avanço por período. |
| E10 | Perda de atualização | Produtor com última amostra válida aos 40 ms, validade de 30 ms, expiração inclusiva. | Qualidade expirada aos 70 ms. Identificar última leitura e instante. Não a usar como nova medição para integrar o erro. |

## Pressão, caudal e posição

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E11 | Pressão relativa e absoluta | Câmara a 3 bar absolutos, ambiente de 1 bar absoluto. Sensores 0–10 bar, 0–10 V. | 3 V no absoluto, 2 V no relativo. Ao mudar o ambiente para 0,9 bar mantendo a câmara, só o relativo muda para 2,1 V. |
| E12 | Pressão diferencial | Escala de −2 a +2 bar para 4–20 mA. Usar entradas a 5 e 4 bar e depois inverter. | 16 e 8 mA. Pressões iguais dão 12 mA. Identificar entrada de referência. |
| E13 | Vácuo | Sensor de −1 a 0 bar relativos para 0–10 V com ambiente a 1 bar absoluto. Câmara a 0,25 bar absoluto. | −0,75 bar relativos e 2,5 V. Não introduzir pressão absoluta negativa. |
| E14 | Caudal com sentido | −50 a +50 L/min para ±10 V. Impor −25, 0 e +40 L/min. | −5, 0 e +8 V. Ao inverter a orientação, inverter o sinal uma única vez. |
| E15 | Ar em condições de referência | Gás ideal a 3 bar absolutos, 10 L/min locais. Mesma temperatura na referência de 1 bar absoluto. | 30 L/min referidos. Indicar pressão e temperatura de referência e conservar o caudal mássico. |
| E16 | Posição linear | Curso de 200 mm, escala de 4–20 mA. Impor 0, 50, 100, 150 e 200 mm. | 4, 8, 12, 16 e 20 mA. Escala invertida produz a lista inversa. |
| E17 | Limite elétrico do transmissor | Dois fios, alimentação 24 V, mínimo interno 12 V. Pedir 20 mA em 250, 600 e 750 Ω. Modelo com limitação ideal. | 20, 20 e 16 mA. No último caso assinalar tensão insuficiente. Não interpretar 16 mA como valor físico correto sem aviso. |
| E18 | Rutura do laço | Sensor alimentado de 4–20 mA a zero de escala, depois abrir o condutor. | Primeiro 4 mA válidos, depois 0 mA com diagnóstico de laço aberto no recetor configurado. Evitar confusão com zero físico. |
| E19 | Dinâmica do sensor | Filtro de primeira ordem com τ = 40 ms, degrau de 0 para 10 V a partir do repouso. | 6,32121 V em 40 ms e 9,93262 V em 200 ms. O sinal físico de origem não é filtrado duas vezes. |
| E20 | Conversão e erro | ADC de 12 bits, 0–10 V, arredondamento ao inteiro mais próximo com empate para cima. Injetar 5 V e depois 10,2 V. | 2048 e 4095. Marcar sobre-escala no segundo caso. Em gama, erro máximo de meia contagem, aproximadamente 1,221 mV. |

## Blocos de controlo em circuito e diagrama

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E21 | Soma ponderada | Entradas 4 V e 1,5 V. Coeficientes +2 e −3. Executar nas duas vistas. | 3,5 V em cada vista com entrada ideal. Confirmar sinais e ordem dos bornes. |
| E22 | Ganho e desvio | Bloco de escala y = 2,5x − 5. Aplicar 0, 2 e 4 V. | −5, 0 e +5 V. Se a implementação usar alimentação real, declarar limites de saída. |
| E23 | Produto e quociente | 6 × 0,5 e 6/2. Em seguida dividir por zero. | Ambos os resultados válidos são 3. Divisão nula produz diagnóstico localizado, sem NaN em cascata. |
| E24 | Limitador | Limites −3 e +5 V. Entradas −10, −3, 1, 5 e 8 V. | −3, −3, 1, 5 e 5 V. Sinalizar corte apenas quando o valor solicitado exceder os limites. |
| E25 | Zona morta | Largura de ±0,1. Fora da zona subtrair o módulo do limiar preservando o sinal. Testar −0,4, −0,1, 0, +0,1 e +0,4. | −0,3, 0, 0, 0 e +0,3. Diferenciar de histerese com memória. |
| E26 | Rampa assimétrica | Início em 0 V, alvo 8 V, subida 2 V/s. Aos 3 s pedir 0 com descida de 4 V/s. | 6 V aos 3 s e 0 V aos 4,5 s. Não saltar para o alvo durante a inversão. |
| E27 | Integrador | Saída inicial de 1 V, entrada constante de 2 V, ganho 0,5/s durante 3 s. Aplicar reset para a condição inicial. | 4 V antes e 1 V depois do reset. Confirmar retenção enquanto o reset estiver ativo. |
| E28 | Derivada filtrada | H(s) = s/(1+0,05s), estado inicial nulo. Aplicar degrau unitário. | 20 s⁻¹ imediatamente após o degrau e 7,35759 s⁻¹ aos 50 ms. Sem infinito no primeiro passo. |
| E29 | Atraso puro | Atraso de 25 ms com amostragem de 5 ms, repouso inicial. Pulso alto em [10,30) ms. | Pulso em [35,55) ms. Largura conservada. A fila deve congelar durante a pausa. |
| E30 | Amostragem e retenção | Entrada de 1 V/s desde zero, Ts = 20 ms, primeira amostra em zero. | 0,02 V aos 39 ms, 0,04 V aos 40 ms. Não substituir retenção por interpolação gráfica. |

## Comparador, PID e realimentação de estado

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E31 | Comparador com memória | Saída inicial baixa, liga em x ≥ 6 e desliga em x ≤ 4. Aplicar 5, 6, 5, 4 e 5 V. | Baixa, alta, alta, baixa e baixa. Repetir com passo menor sem comutações adicionais. |
| E32 | Ação proporcional | e = pedido − medida, Kp = 2, Ki = Kd = 0, limite ±10. Pedidos 5 e 1 com medida 3. | +4 e −4. Com ação inversa os sinais trocam. Verificar realimentação negativa no conjunto. |
| E33 | Ação integral discreta | Ki = 3/s, Ts = 10 ms, erro de 2, I inicial zero, retângulo à esquerda sem saturação. | Primeira saída integral zero. Após 50 atualizações I = 3. Erro nulo conserva o valor. |
| E34 | Derivada na medição | Kd = 1, Tf = 20 ms e Ts = 2 ms. Mudar apenas o pedido, depois aumentar a medição de 0,01 m. | Sem impulso derivativo pelo pedido. Primeira contribuição sobre a medida = −0,454545, segundo a recorrência da bancada. |
| E35 | Saturação e anti-windup | Kp = 2, Ki = 1/s, limites ±1, I inicial zero. Erro +1 durante 5 s e depois −0,1. Usar bloqueio condicional. | Durante o corte I permanece zero. Primeira saída invertida −0,2. Sem bloqueio I chega a 5 e a saída continua em +1 inicialmente. |
| E36 | Manual para automático | Saída manual 0,4. Na transição P = 0,15 e contribuição D = −0,05, sem antecipação. Integrador ajustável. | Pré-carregar I = 0,30 para obter 0,40 na primeira amostra automática. Não criar degrau de comando. |
| E37 | Perda de medição | Perfil de bancada com política explícita de congelar I, invalidar D e pedir comando neutro na falha. Repor sinal mediante confirmação. | Nenhuma integração durante a falha. Recomeçar a derivada com a medida atual. Sem pico artificial na retoma. A política física depende do circuito. |
| E38 | Estado com referência | u = N r − Kx, x = [0,08 m, 0,02 m/s], K = [4, 0,5], N = 4 e r = 0,1 m. | u = 0,07. Rejeitar dimensão incompatível. Identificar posição e velocidade por nome e unidade. |
| E39 | Polos em malha fechada | Duplo integrador normalizado, A = [[0,1],[0,0]], B = [0,1]ᵀ, K = [6,5], N = 6. Degrau unitário do repouso, sem corte. | Polos −2 e −3. Posição 1 − 3 exp(−2t) + 2 exp(−3t). Aos 1 s, 0,69357. Valor final 1. |
| E40 | Perturbação no controlo de estado | Mesmo sistema com perturbação aditiva constante de −0,6 na entrada e r = 1. | Posição final 0,9. Não presumir erro nulo sem integrador ou compensação da perturbação. |

## Carretel e passagens no óleo e no ar

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E41 | Posição contínua | Perfil linear, área máxima de 8 mm², sem sobreposição. Aplicar carretel normalizado 0, 0,25, 0,5, 0,75 e 1. | Áreas abertas de 0, 2, 4, 6 e 8 mm² por aresta ativa. Não reduzir a passagem a um estado booleano. |
| E42 | Direcional 4/3 | Centro fechado ideal. Impor s = +0,5, depois zero, depois −0,5. | Primeiro P→A e B→T a meia área. No centro tudo fechado. Depois P→B e A→T a meia área. Confirmar por caudal e não apenas por desenho. |
| E43 | Direcional 5/3 | Perfil pneumático de centro fechado, alimentação 1, trabalho 2 e 4, escapes 3 e 5. Convencionar positivo como avanço por 4. | Positivo abre 1→4 e 2→3. Negativo abre 1→2 e 4→5. No centro, massas retidas sem fuga. Respeitar o mapa específico de cada ficha. |
| E44 | Sobreposição positiva | Abertura relativa max(0,(abs(s)−0,1)/0,9) limitada a 1. Impor s = 0,05, 0,55 e 1. | 0%, 50% e 100%. Repetir no sentido inverso. A zona sem passagem não elimina o movimento do carretel. |
| E45 | Abertura residual | Perfil com quatro arestas simétricas abertas a 2% no neutro. Imobilizar cilindro simétrico a meio curso. Alimentação e retorno distintos. | Em equilíbrio pode haver consumo com velocidade zero. Pressões iguais nas câmaras e caudais líquidos nulos em cada câmara. Não confundir com centro estanque. |
| E46 | Óleo por orifício | Cd = 0,65, ρ = 850 kg/m³, área de 2 mm², Δp de 10 bar e depois 40 bar. Regime turbulento ideal. | Q = Cd A √(2Δp/ρ). Aproximadamente 3,784 e 7,567 L/min. Quadruplicar Δp duplica Q. |
| E47 | Sentido e pressão nula | Mesma passagem de óleo bidirecional. Impor Δp de +10, 0 e −10 bar. | Caudais opostos de igual módulo e zero no equilíbrio. Dissipação Δp·Q não negativa. Sem raiz de número negativo. |
| E48 | Ar em regime crítico | Bocal ideal, γ = 1,4, montante a 6 bar absolutos. Temperatura e área fixas. Jusante a 4, 3 e 2 bar absolutos. | Razão crítica ≈ 0,52828. A 4 bar fluxo subsónico. A 3 e 2 bar mesmo caudal mássico estrangulado. Usar a lei específica se a peça declarar outro modelo. |
| E49 | Dinâmica do carretel | Primeira ordem, τ = 20 ms. Degrau de 0 para 1, sem limitação de velocidade adicional. | s = 0,63212 após 20 ms e 0,99326 após 100 ms. Em inversão, atravessa zero sem salto. |
| E50 | Conservação nas câmaras | Cilindro simétrico de 10 cm² a 0,1 m/s, óleo incompressível sem fuga. No ar fechar ambas as câmaras e impor deslocamento isotérmico. | Óleo desloca 6 L/min por câmara em sentidos opostos. No ar a massa de cada câmara mantém-se e p absoluto × V permanece constante. |

## Proporcionais, amplificadores e valor pedido

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E51 | Cartão de referência | Curso de 200 mm representado por 0–10 V. Selecionar pedidos de 25%, 50% e 75%. | 2,5, 5 e 7,5 V equivalem a 50, 100 e 150 mm. Não confundir o zero de posição com o neutro da válvula. |
| E52 | Comando bipolar | Perfil centrado de 0–10 V e variante 4–20 mA. Aplicar mínimo, ponto médio e máximo. | s pedido = −1, 0 e +1. Os centros são 5 V e 12 mA. A falta de alimentação deve ser tratada separadamente de um pedido válido de 0 V. |
| E53 | Amplificador de corrente | Transcondutância 0,2 A/V, limites ±1,6 A. Aplicar −10, −4, 0 e +10 V. | −1,6, −0,8, 0 e +1,6 A com indicação de corte nos extremos. Confirmar também a tensão disponível na carga. |
| E54 | Solenoide RL | Bobina de 12 Ω e 120 mH. Degrau de 12 V sem movimento nem força contraeletromotriz. | τ = 10 ms. I aos 10 ms = 0,63212 A e em regime 1 A. Perda final 12 W. Verificar no amperímetro do lote C. |
| E55 | Solenoides opostos | Modelo linear de 20 N/A por bobina, mola de 10 N/mm, sem atrito. Aplicar 0,8 A e 0,3 A. | Força resultante 10 N e deslocamento 1 mm. Correntes iguais anulam a força líquida mas ainda dissipam energia. |
| E56 | Regulador de pressão | Perfil redutor ideal com alívio, escala 0–10 V para 0–8 bar relativos. Pedir 7,5 V com entrada de 9 e depois 4 bar relativos. | Em equilíbrio sem consumo, 6 e 4 bar. Assinalar pedido inalcançável. Repetir com perfil sem alívio e volume inicialmente pressurizado isolado. |
| E57 | Regulação de caudal | Ajustar 5 L/min numa válvula compensada, com margem mínima de 5 bar. Ensaiar a 10, 20 e 2 bar de queda disponível. | Nos dois primeiros casos, 5 L/min no perfil ideal. A 2 bar sinalizar perda de compensação e resolver pela abertura disponível. |
| E58 | Bomba proporcional | Cilindrada máxima de 20 cm³/volta, 1500 rpm, eficiência volumétrica constante de 90%, comando de 50%. | 13,5 L/min. Contra 100 bar produz 2,25 kW hidráulicos. Em versão reversível repetir com −50% e verificar o sentido. |
| E59 | Rampa de comando | Cartão de pedido com subida de 2 V/s para 10 V e corte de alimentação aos 3 s. Perfil desenergizado com retorno por mola. | Antes do corte 6 V. Depois a corrente decai segundo o circuito elétrico e o carretel regressa ao centro segundo a mecânica. A posição do cilindro não é reposta. |
| E60 | Realimentação do carretel | Pedido de 0,6, posição medida presa em 0,2. Alarme didático se o erro exceder 0,1 durante 100 ms. | Erro 0,4 e falha aos 100 ms. Não mostrar a posição pedida como posição efetiva. Um desvio isolado de 50 ms não dispara. |

## Cilindro em malha fechada

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E61 | Seguimento em óleo | Executar bancada B50 no perfil óleo, PID nominal. Pedido de 50 para 100 mm aos 0,5 s. | Sobre-elevação ≤ 3 mm e acomodação em ±1 mm até 1,5 s após pedido. Referência aproximada 2,124 mm e 1,374 s. |
| E62 | Seguimento em ar | Repetir E61 com o perfil ar sem alterar ganhos. | Sobre-elevação ≤ 5 mm e acomodação em ±1 mm até 1,2 s. Referência aproximada 3,831 mm e 0,806 s. |
| E63 | Mudança de carga em óleo | Em E61 manter 100 mm e aplicar força resistente de 100 N aos 4 s até ao fim. | Desvio máximo ≤ 2 mm, recuperação em ±1 mm até 1 s e erro máximo final ≤ 0,05 mm. Referência 1,616 mm e 0,734 s. |
| E64 | Mudança de carga em ar | Mesmo ensaio de E63 em E62. | Desvio máximo ≤ 16 mm, recuperação em ±1 mm até 1,1 s e erro máximo final ≤ 0,05 mm. Referência 15,202 mm e 0,818 s. |
| E65 | Controlo sem integral | Repetir E63 e E64 com Ki = 0, mantendo P e D. | Posição final 98 mm no óleo e 95 mm no ar. O erro desaparece praticamente com Ki = 60. Não declarar recuperação dentro de ±1 mm no ensaio sem I. |
| E66 | Equilíbrio sob carga | Ler pressão diferencial, velocidade e comando no fim de E63 e E64. | Δp ≈ 1 bar, velocidade próxima de zero, comando ≈ 0,10 no óleo e 0,25 no ar. Aceitar ±0,005 bar, ±0,1 mm/s e ±0,002 de comando. |
| E67 | Sinal da realimentação | Começar a 50 mm com pedido de 100 mm. Inverter sentido de medição por configuração numa cópia com limites físicos. | Sinal correto inicia avanço. Sinal errado deve expor erro crescente ou saturação, sem o simulador corrigir a polaridade por conta própria. Limitar pelo batente físico. |
| E68 | Pedido fora do curso | No cilindro completo de 200 mm pedir 250 mm por 2 s e depois 100 mm. Habilitar limitador de referência e anti-windup. | Pedido original permanece visível, interno limitado a 200 mm. Não atravessar o batente. Comando deve iniciar retorno após pedido válido, sem integral presa no limite. |
| E69 | Ciclo de ida e volta | Sem carga, modelo simétrico B50. Comparar trajetórias de 50 para 100 e de 150 para 100 mm, com condições iniciais espelhadas. | A soma das posições é 200 mm em cada instante. Velocidade, pressão diferencial e comando têm sinais opostos. No cilindro de haste simples considerar áreas distintas. |
| E70 | Rejeição no circuito completo | Repetir o degrau e a mudança de carga com válvula de vias, pressões de câmara, sensor por TAG, transmissor e controlador reais do programa, no ar e no óleo. | Cumprir o contrato físico descrito no protocolo. Registar as duas respostas e repetir sem integral. E61–E66 isoladamente não aprovam este caso. |

## Integração, diagnóstico e desempenho

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| E71 | Circuito contra diagrama | Ligar os mesmos blocos e parâmetros de E63 em circuito ideal e em diagrama. Usar o mesmo relógio e estados iniciais. | Mesma sequência de amostras e eventos. Diferença de posição ≤ 0,01 mm e de comando ≤ 0,001. Se houver carga elétrica real, validar o seu efeito à parte. |
| E72 | Laço algébrico | Configurar y = 0,5(2 − y). Depois tentar y = 1 + y. | Primeiro caso y = 2/3 no modo com resolução algébrica. No segundo indicar inconsistência. Se não houver resolução, rejeitar ambos explicitamente sem criar atraso oculto. |
| E73 | Amostragem independente | Repetir E63 e E64 com visualização a 30, 60 e 120 Hz e PID a 500 Hz. | 4000 intervalos e 4001 leituras incluindo os extremos de 0 a 8 s. Mesmos resultados independentemente do desenho dos quadros. |
| E74 | Convergência | Repetir B50 com 4, 8 e 16 subpassos por amostra, mantendo Ts constante. | Comparar 8 e 16. Diferença máxima de posição ≤ 0,01 mm e de tempos de acomodação ≤ 2 ms. Não confundir Ts com passo do fluido. |
| E75 | Pausa e restauração | Pausar aos 4,1 s durante a perturbação e retomar. Se houver instantâneos, reabrir com I, filtro, carretel, pressões, filas e relógio. | A pausa real não altera tempos simulados. A continuação coincide com a execução contínua. Um projeto comum restaura a configuração e as condições iniciais declaradas. |
| E76 | Falha elétrica integrada | Desligar alimentação do transmissor de posição aos 4 s, mantendo o circuito de potência. Aplicar política de E37. | A falha propaga-se pelo laço elétrico e pelo estado da medição. O comando vai ao valor configurado. Registar movimento residual e pressões sem forçar imobilização fictícia. |
| E77 | Carga proveniente do lote D | Bomba ideal de 10 cm³/volta a 1500 rpm, Δp de 50 para 100 bar por aumento da carga hidráulica. Medir a reação no eixo. | 15 L/min, potência de 1,25 para 2,5 kW e binário de 7,958 para 15,915 N·m. Sem velocidade imposta, recalcular também a rotação do motor. |
| E78 | Rastreabilidade | Executar ao menos uma prova parametrizada por ficha e registar variantes, bornes, vias, estados, TAG, curva e unidade. Conferir os dois modos dos blocos. | 20 sensores com as duas partes, 18 blocos nas duas representações, 3 controladores e 18 proporcionais. 59 IDs reais distintos com evidência. Registar variantes não cobertas. |
| E79 | Regressão | Reabrir os projetos aprovados dos lotes A a D e repetir os roteiros com as novas peças desativadas. Depois incluir a ligação de E70. | Sem diferenças não aprovadas nos estados, tempos, pressões e correntes anteriores. Confirmar gravação das TAG e parâmetros do PID após reabertura. |
| E80 | Fluidez | LE01 isolada e cenário adicional com 4 malhas de ar e 4 de óleo, 8 traços ativos, compilação release. Aquecer 10 s e medir 3 × 60 s a 1× por cenário. | Metas propostas a 60 Hz por execução. Quadro p95 ≤ 20 ms, p99 ≤ 33,4 ms, comando até imagem p95 ≤ 100 ms. Relógio de 0,98 a 1,02 s simulados/s real. Zero amostras de controlo perdidas. |

## Referências técnicas complementares

- [Festo · MPYE](https://ftp.festo.com/public/pneumatic/SOFTWARE_SERVICE/Documentation/2020/US/MPYE_ENUS.PDF#page=7)
- [Bosch Rexroth · 4WRKE](https://www.boschrexroth.com/ics/Materialnumber/JumpToDatasheet.cfm?materialnumber=R900249554&pi=97A158B7-FA60-C317-39DDE2E9230AE10D_ICS_8801&scenario=commerce)
- [NI · laço 4–20 mA](https://www.ni.com/en/shop/data-acquisition/fundamentals--system-design--and-setup-for-the-4-to-20-ma-curren.html)
- [MathWorks · realimentação de estado](https://www.mathworks.com/help/pdf_doc/control/control_ref.pdf#page=1754)
- [NASA Glenn · caudal mássico](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/mass-flow-rate-equations/)