# Lote D · Máquinas, comando e proteção

RustSimu · Proposta de aceitação · 29/12/2026

**Pronto quando** a corrente e o binário calculados na rede do Lote C determinarem a velocidade e o tempo de arranque sob carga, e o movimento do eixo alterar a corrente absorvida. A proteção deve permitir o arranque previsto, interromper o bloqueio dentro da curva aplicável e respeitar o estado térmico e o rearme. Exigir também a sequência correta dos contactos e comandos, uma prova por cada uma das 179 entradas, regressões dos lotes anteriores e desempenho medido na LE01 e na bancada do Lote D.

## Sequência proposta para o roadmap

- [ ] D1. Resolver o eixo e o acoplamento bidirecional. Provar a bancada, a travagem, as perdas e o motor CC. D01–D20.
- [ ] D2. Integrar máquinas CA, partida direta e estrela–triângulo. Comparar correntes, binário e velocidade em função do tempo. D21–D30.
- [ ] D3. Ligar bobinas e contactos à tensão real. Validar atrasos, retenção, falhas, curvas de proteção e retorno monitorizado. D31–D50.
- [ ] D4. Parametrizar acionamentos próprios e circuitos automóveis. D51–D70.
- [ ] D5. Executar cenários completos, reconciliar 24 + 65 + 13 + 77 entradas, medir desempenho e rever diferenças face aos projetos existentes. D71–D80.

O visualizador confirma 102 fichas e 77 peças próprias. A lista dinâmica não ficou acessível. Os 25 grupos são propostas de conferência. Os códigos D identificam provas e os G identificam grupos locais. Atribuir os IDs reais do projeto separadamente. As 80 provas são cenários reutilizáveis. Quando uma variante tiver outro comportamento, acrescentar uma prova específica.

## Perfis de referência e equações

**Eixo.** dθ/dt = ω. J dω/dt = Tmotor − Tcarga − bω − Tatrito. P = Tω. Energia cinética = Jω²/2. Usar radianos, segundos e unidades SI internamente. Distinguir torque aplicado de reação. Para um conjunto rígido resolver a restrição de velocidade e somar inércias referidas ao mesmo eixo. Em ligações ideais a soma das potências dos portos é zero.

**M24.** Motor CC ideal de ímanes permanentes a 24 V, R = 2 Ω, L = 0 salvo indicação, J = 0,01 kg·m², Kt = 0,1 N·m/A, Ke = 0,1 V·s/rad. Sem atrito. V = RI + L dI/dt + Keω e T = Kt I. Com L nula e carga constante, τ = JR/(Kt Ke), ω∞ = (V − R Tcarga/Kt)/Ke e ω(t) = ω∞ + (ω0 − ω∞) exp(−t/τ). A fonte aceita retorno de energia nos ensaios regenerativos.

**A400.** Referência sintética para testar o encadeamento de cálculos, com seis bornes, 400 V entre linhas, 50 Hz, quatro polos, J = 0,2 kg·m² e atrito viscoso nulo. De 0 a 120 rad/s definir um patamar de 30 N·m em Δ e 10 N·m em Y. Em rotor bloqueado, 60 A de linha em Δ. Não extrapolar o patamar para o regime nominal. Para validar uma máquina física, complementar D23–D26 com o caso de indução descrito abaixo.

**H24.** Relé CC de 24 V, 240 Ω, sem indutância neste perfil. Atrai a partir de 18 V mantidos por 15 ms e larga até 6 V mantidos por 8 ms. Cancelar o temporizador se a condição desaparecer. Entre os limiares conserva o estado.

**T300.** Modelo térmico didático, independente de uma marca. x = I eficaz/Ir. Estado normalizado θ térmico, distinto do ângulo do eixo. Atualizar por θ(t+Δt) = x² + (θ(t) − x²) exp(−Δt/300 s) para corrente constante no intervalo. Disparar em θ ≥ 1. Para x > 1 e θ0 < 1, t = 300 ln[(x² − θ0)/(x² − 1)] s. Em corrente variável integrar o histórico, sem reiniciar o tempo a cada amostra. A proteção de D71 abre idealmente no disparo.

**S2.** Perfil lógico didático com dois canais, saída desativada 20 ms após a abertura de qualquer canal, discrepância persistente de 100 ms memorizada, retorno de dois contactores e rearme por novo flanco ascendente após condições válidas. A marcha é independente. Os tempos e a lógica são hipóteses para simulação. Não constituem validação de segurança, PL ou SIL de uma máquina real.

## Critérios de comparação e evidência

**Prova principal.** Criar o projeto «Arranque livre e rotor bloqueado.toml». Executar D71 em duas folhas com os mesmos M24 e T300 a frio. Registar I, tensão, binário, velocidade, θ térmico, contacto e causa de paragem. Confirmar também D12 e D41–D44. Os perfis de bancada não substituem a curva específica de cada peça comercial.

**Referência independente.** Para indução comparar com IMC_DOL e IMC_YD da biblioteca Modelica. Fixar versão, parâmetros das resistências e indutâncias, pares de polos, J total, frequência, fase inicial da fonte, carga, instantes de comando e condições iniciais. Guardar CSV de referência antes de comparar. Medir corrente eficaz de linha do primeiro ciclo, pico instantâneo, binário médio por ciclo, tempo até 90% da rotação final e rotação em regime. Se a carga impedir o arranque, registar a falha em vez de um tempo fictício.

**Metas propostas.** Perfis analíticos até 0,5% de erro, mais piso absoluto de 1 mA, 1 mV, 0,001 N·m, 0,01 rad/s, 0,01 W ou 0,01 J conforme a grandeza. Eventos até um passo máximo de erro com passo ≤ 1% do menor intervalo relevante. Estados, ordem e contagem de flancos exatos. Energia residual ≤ 1% da maior entre energia inicial e fornecida, com piso de 0,01 J. Modelos dinâmicos equivalentes até 2% nas métricas médias, rotação e tempo, 5% no pico com fase e resolução iguais. Para curvas comerciais prevalece a banda documentada, sem ampliar os limites com estes percentuais.

**Regras de execução.** Ensaios independentes começam em repouso, a frio e sem falhas, salvo indicação. Usar tempo simulado e guardar eventos entre quadros gráficos. Testar inversão de sentido, arranque sob carga, travamento e recuperação. Para cada peça registar ID, revisão, bornes, modelo, perfil, parâmetros, ligações, esperado, obtido, erro e evidência. Justificar qualquer caso não aplicável. Nenhuma prova foi executada no RustSimu nesta revisão.

**Projetos de demonstração sugeridos.** Arranque livre e rotor bloqueado · Estrela–triângulo com carga · Inversão interbloqueada · Falha de retorno do contactor · Variador e bomba hidráulica · Limpa-vidros com retorno ao parque. Guardar testes em crates/rustsimu-core/tests/simulacao e tests/pecas conforme a organização do projeto.

## Pesquisa documental

| Referência | Comportamento documentado | Aplicação proposta |
|---|---|---|
| [Modelica · indução](https://build.openmodelica.org/Documentation/Modelica.Electrical.Machines.Examples.InductionMachines.html) | Ensaios IMC_DOL, IMC_YD e travagem CC. | Reproduzir a mesma experiência de referência e comparar curvas. |
| [Multisim · carga mecânica](https://www.ni.com/docs/en-US/bundle/multisim/page/topics/arbitrary-load.html) | Cargas de potência constante ou definidas em função da velocidade. | Permitir tabelas de carga na bancada e limitar o binário perto de zero. |
| [PLECS · máquina de indução](https://www.plexim.com/sites/default/files/plecsmanual-5-0.pdf#page=767) | Modelo de indução com rotor em gaiola. | Comparar correntes e binário com parâmetros equivalentes. |
| [Simscape · monofásico](https://www.mathworks.com/help/sps/ref/inductionmachinesinglephase.html) | Máquina de indução monofásica parametrizável. | Separar os enrolamentos e as variantes de arranque. |
| [Simscape · motor de passo](https://www.mathworks.com/help/simscape-electrical/ref/steppermotor.html) | Passo inteiro, meio passo e micropasso. | Comparar posição solicitada com posição física. |
| [Simulink · V/f](https://www.mathworks.com/help/simscape-electrical/ref/inductionmachinescalarcontrol.html) | Controlo escalar por tensão e frequência. | Distinguir a velocidade do campo da rotação real. |
| [Simscape · motor universal](https://ch.mathworks.com/help/simscape-electrical/ref/universalmotor.html) | Modelo elétrico e mecânico de motor série. | Verificar polaridade e ondulação de binário. |

## Catálogo para conferência

| Grupo | Família | Critério |
|---|---|---|
| Eixo e bancada | Eixo, união rígida e ligação mecânica | Portos mecânicos, orientação, posição acumulada, binário de reação e validação de restrições. D01–D02, D78. |
| Eixo e bancada | Volante, travão e carga programável | Inércia, atrito, potência limitada e curva de carga por velocidade. D03–D06. |
| Eixo e bancada | Redutor e transmissão | Relação com sinal, perdas nos dois sentidos e inércia refletida. D07–D09. |
| Eixo e bancada | Dinamómetro, tacómetro e encoder | Medição de rotação, posição e potência. Diferenciar velocidade imposta e medida. D10, D75. |
| Máquinas | Motor CC de ímanes permanentes | R, L, constantes de binário e fcem, estado do eixo e potência reversível. D11–D17. |
| Máquinas | CC em derivação, série e universal | Campo separado quando acessível, polaridade de cada enrolamento, saturação opcional. D18–D20. |
| Máquinas | Indução trifásica | Seis pontas quando aplicável, placa Δ/Y, pares de polos e escorregamento. D21–D26, D30. |
| Máquinas | Motor de condensador | Enrolamentos principal e auxiliar, interruptor centrífugo, condensadores de arranque e permanente. D27–D28. |
| Máquinas | Máquina síncrona | Excitação, ângulo elétrico, método de entrada em sincronismo e limite de binário. D21, D29. |
| Comando | Bobina e contactos associados | ID da bobina, NA/NF, comutador, limiares e tempos independentes. D31–D34. |
| Comando | Botões, contactores e interbloqueios | Contacto auxiliar, retenção, estados de falha e precedência de comandos. D35–D36. |
| Comando | Temporizadores e relé de impulso | TON, TOF, memória, política de reinício e flanco ativo. D37–D39. |
| Comando | Reed e sensor magnético | Orientação, campo e histerese ou posição de fecho especificada. D40, D73. |
| Proteção | Relé térmico e disjuntor-motor | Ajuste, curva, classe, memória, rearme, sinalização de causa e contactos auxiliares. D41–D45. |
| Proteção | Fusível | Pré-arco, corte, estado fundido e substituição. D46. |
| Proteção | Supervisor de rede | Fases monitorizadas, limiares, ordem, atraso e retorno. D47, D72. Criar variante de sequência se aplicável. |
| Proteção | Relé de segurança | Canais, discrepância, retorno, reset monitorizado e falhas injetáveis. D48–D50. |
| Acionamentos | Limitador e arrancador suave | Resistências de arranque, comando de tensão, limite de corrente e bypass. D51–D53. |
| Acionamentos | Variador de frequência | Referência, rampas, V/f, limites, estado e falha. D54–D55. |
| Acionamentos | Motor de passo e controlador | STEP, DIR, ENABLE, fases, corrente, micropassos e posição efetiva. D56–D58. |
| Acionamentos | Relé de estado sólido | Distinguir CA por tirístores, CC por transístor e modo de disparo. D59–D60. |
| Automóvel | Chave, bateria e arranque | Tabela de contactos, resistência interna, solenoide e roda livre. D61–D63. |
| Automóvel | Comutador de luzes e intermitência | Matriz de posições, cadência, consumo e sinalização. D64–D65. |
| Automóvel | Motor e comando de limpa-vidros | Baixa/alta velocidade, posição de parque, alimentação de retorno e intervalo. D66–D67. |
| Automóvel | Termocontacto, NTC e sensor de cambota | Curva do sensor, falhas de cablagem, dentes em falta, variante Hall ou indutiva. D68–D70. |

## Eixo, carga e transmissão

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D01 | Aceleração constante | Do repouso, J = 0,2 kg·m², motor a 6 N·m e oposição de 2 N·m durante 3 s. | α = 20 rad/s², ω = 60 rad/s, θ = 90 rad. Trabalho líquido = 360 J. |
| D02 | Inércias solidárias | Acoplar rigidamente 0,02 e 0,08 kg·m² inicialmente parados. Aplicar 1 N·m durante 2 s. | Mesma velocidade de 20 rad/s nos dois eixos. Energia total de 20 J. |
| D03 | Atrito viscoso | J = 0,2 kg·m², b = 0,1 N·m·s/rad. Largar a 100 rad/s sem binário externo. | Constante de tempo de 2 s. Aos 2 s restam 36,788 rad/s. Não inverter o movimento. |
| D04 | Atrito estático | Limites estático e cinético de 3 e 2 N·m. Aplicar 2,9 e depois 4 N·m a J = 0,5 kg·m² em repouso. | Primeiro permanece imóvel. Depois acelera a 4 rad/s². Ao parar sem comando não oscila em torno de zero. |
| D05 | Carga quadrática | Ventilador com T resistente em módulo de 0,002ω². Impor +50 e −100 rad/s. | Binário da carga −5 e +20 N·m. Potências absorvidas de 250 e 2000 W. |
| D06 | Carga de potência constante | P = 500 W, limite de 10 N·m. Testar a 100, 25 e 0 rad/s. | Módulos de 5 e 10 N·m nos dois primeiros pontos. No repouso aplicar regra de atrito estático declarada, P mecânica nula e sem divisão por zero. |
| D07 | Redutor ideal | Relação de velocidades entrada/saída +4. Entrada de 1200 rpm e 2 N·m, regime estacionário. | 300 rpm e 8 N·m. Potência de 251,327 W em ambos os lados. |
| D08 | Inércia refletida | Redutor 4:1, J motor = 0,01 e J carga = 0,32 kg·m². Aplicar 3 N·m sem perdas. | J equivalente no motor = 0,03 kg·m². Acelerações de 100 e 25 rad/s². Não contar a carga duas vezes. |
| D09 | Transmissão com perdas | Redutor 4:1, rendimento direto 90%, entrada de 100 rad/s e 10 N·m. | 25 rad/s e 36 N·m à saída. 100 W de perdas. No fluxo inverso, perdas continuam não negativas. |
| D10 | Bancada dinamométrica | Manter 1500 rpm contra 10 N·m e medir 2 kW elétricos absorvidos. | Potência útil 1570,80 W. Rendimento 78,54%. A velocidade zero, binário finito e potência útil nula. |

## Máquinas CC, série e universais

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D11 | Rotor bloqueado CC | Perfil M24 com eixo imobilizado. Aplicar 24 V. | 12 A, 1,2 N·m, 288 W de perdas no cobre e potência mecânica zero. |
| D12 | Arranque CC | M24 livre, do repouso, sem carga. | I(0+) = 12 A. Aos 2 s, ω = 151,709 rad/s e I = 4,41455 A. Atinge 90% de 240 rad/s em 4,60517 s. |
| D13 | Degrau de carga | M24 estabilizado a 240 rad/s. Aplicar oposição constante de 0,4 N·m. | Sem salto de velocidade. Aos 2 s, 189,430 rad/s. Regime de 160 rad/s, 4 A e 64 W úteis. |
| D14 | Inércia duplicada | M24 livre com J total de 0,02 kg·m². | A corrente inicial continua em 12 A. Tempo até 90% passa a 9,21034 s. |
| D15 | Indutância de armadura | M24 bloqueado, agora L = 20 mH e I inicial zero. | τ elétrica = 10 ms. I(0+) = 0 A e I(10 ms) = 7,58545 A. Distinguir do perfil sem L. |
| D16 | Regeneração | Impor 300 rad/s ao M24 ligado à fonte bidirecional de 24 V. | Força contraeletromotriz de 30 V, corrente −3 A e binário −0,3 N·m. Dos 90 W mecânicos, 72 W voltam à fonte e 18 W aquecem o cobre. |
| D17 | Travagem dinâmica | M24 a 200 rad/s. Desligar a fonte e fechar a armadura sobre 2 Ω externos. | I inicial −5 A, T = −0,5 N·m. τ = 4 s. Dos 200 J iniciais, 100 J dissipam-se em cada resistência até parar. |
| D18 | Excitação em derivação | Campo de 120 Ω em paralelo com armadura de 2 Ω a 24 V. Fcem imposta de 20 V. | Campo de 0,2 A, armadura de 2 A e fonte de 2,2 A. Ao abrir o campo sinalizar perda de excitação e recalcular o fluxo. |
| D19 | Motor série | Sem saturação, T = 0,04 I² no sentido inicial. Impor 2 e 4 A. | 0,16 e 0,64 N·m. Inverter apenas o campo inverte o binário. Inverter campo e armadura juntos conserva o sentido. |
| D20 | Universal em CA | Mesmo perfil série ideal, fluxo instantâneo proporcional à corrente. Seno de 3 A eficazes a 50 Hz. | Binário médio de 0,36 N·m, pico de 0,72 N·m e ondulação de 100 Hz. Comparar média com 3 A CC. |

## Máquinas CA e arranque industrial

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D21 | Velocidade síncrona | Quatro polos a 50 e 60 Hz. Depois seis polos a 50 Hz. | 1500, 1800 e 1000 rpm. Usar número de polos em ns = 120f/p. |
| D22 | Escorregamento | Indução a 50 Hz e quatro polos. Impor 0, 1440, 1500 e 1530 rpm. | s = 1, 0,04, 0 e −0,02. A 1440 rpm a frequência rotórica é 2 Hz. Acima do sincronismo o binário eletromagnético opõe-se à rotação. |
| D23 | Arranque direto trifásico | Perfil de bancada A400 em Δ, rotor inicialmente parado, carga de 10 N·m. | 60 A eficazes de linha no arranque. α = 100 rad/s². Atingir 120 rad/s em 1,2 s. Registar fim da janela de binário constante. |
| D24 | Estrela contra triângulo | A400 parado. Comparar as duas ligações à mesma tensão de linha, com a mesma impedância por enrolamento. | Em Y, 230,94 V por enrolamento, 20 A de linha e 10 N·m. Em Δ, 400 V, 60 A e 30 N·m. Relações apenas neste ponto. |
| D25 | Falha de arranque em Y | A400 ligado em estrela, carga com atrito estático máximo de 12 N·m. | Em Y permanece parado. Em Δ supera a resistência ao arranque. Impedir avanço fictício por temporização da animação. |
| D26 | Transição aberta Y–Δ | A400 sem carga, binário em Y de 10 N·m por 1 s. Abrir Y por 50 ms antes de fechar Δ, com correntes de estator desprezadas no intervalo. | 50 rad/s antes e depois do intervalo. Sem sobreposição Y/Δ. Aos 1,25 s atingir 80 rad/s. Medir pico elétrico apenas no modelo transitório. |
| D27 | Motor monofásico | Enrolamento auxiliar com condensador de arranque. Interruptor abre a 1125 rpm e volta a fechar abaixo de 900 rpm. Impor 0 → 1200 → 950 → 850 rpm. | Ramo de arranque ligado, desligado, desligado, ligado. Na variante permanente o condensador de marcha mantém-se ligado. |
| D28 | Condensador de marcha | Impor 100 V eficazes a 50 Hz diretamente sobre 20 µF ideais. Depois abrir o ramo auxiliar. | 0,62832 A adiantados 90°. Com o ramo aberto I = 0. No motor simétrico monofásico ideal sem auxiliar, binário médio de arranque nulo. |
| D29 | Síncrono em carga | Perfil já sincronizado a 1500 rpm, T = 20 sen δ N·m. Aumentar carga de 10 para 22 N·m. | No primeiro regime, δ elétrico = 30° no ramo estável. No segundo não existe equilíbrio síncrono. Assinalar perda de sincronismo se persistir. |
| D30 | Inversão de fases | Motor de indução em repouso. Repetir o arranque com L2 e L3 trocadas. Depois comutar em andamento no modelo dinâmico. | Em repouso, mesmo módulo e sinal inicial oposto do binário. Em movimento, a velocidade passa por zero sem salto instantâneo se a inversão se completar. |

## Comando, contactos e temporização

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D31 | Atração e queda | Relé H24. Impor patamares de 0, 17, 19, 12, 7 e 5 V durante 100 ms cada. | Após cada patamar, desligado, desligado, ligado, ligado, ligado, desligado. |
| D32 | Atrasos da bobina | H24 recebe 24 V em t = 0 e 0 V aos 100 ms. | Fecha NA aos 15 ms e reabre aos 108 ms. Um pulso isolado de 10 ms a partir do repouso não atrai. |
| D33 | Carga da bobina | H24 de 240 Ω em série com 120 Ω sob 24 V CC. Depois retirar a resistência série. | Primeiro 16 V na bobina e sem atração a partir do repouso. Depois 24 V, 100 mA e 2,4 W com atração. |
| D34 | Contacto inversor | Comum inicialmente em NF. Perfil com intervalo aberto de 2 ms depois de abrir NF. | NF abre antes de NA fechar. Ambos abertos por 2 ms. Nenhuma amostra ou evento com ambos fechados. |
| D35 | Autoalimentação | Marcha NA em paralelo com auxiliar NA, paragem NF em série. Pulsos de 50 ms. Cortar e repor alimentação por 1 s. | Mantém marcha ao largar o botão. Para ao abrir NF. Não retoma sem nova ordem após perda de retenção. |
| D36 | Inversores interbloqueados | K1 e K2 com interbloqueio elétrico e mecânico, política de rejeitar pedidos simultâneos. Repetir trocando ordem de criação. | Ambos inativos perante pedidos simultâneos em repouso, com diagnóstico. Enquanto K1 estiver fechado K2 não fecha. |
| D37 | Temporizador TON | PT = 2 s. Sinal alto de 0 a 1,9 s e de 3 a 6 s. | Sem saída no primeiro pulso. Q liga aos 5 s e cai aos 6 s. Tempo anterior não acumula. |
| D38 | Temporizador TOF | PT = 1 s. Entrada sobe a 0, cai a 2, regressa a 2,5 e cai a 4 s. | Q ativa até 5 s. A primeira queda pendente é cancelada. |
| D39 | Relé de impulso | Biestável por flanco ascendente, inicialmente desligado. Dois pulsos de 1 s separados por 100 ms. | Liga no primeiro flanco e desliga no segundo. Manter a entrada alta não gera novos comandos. |
| D40 | Contacto reed | Campo axial em módulo de 0 → 12 → 8 → 4 mT. Fecho a 10 mT e abertura abaixo de 5 mT. | NA aberto, fechado, fechado, aberto. Repetir com íman de cilindro do lote A e registar posições dos flancos. |

## Proteção, supervisão e segurança funcional simulada

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D41 | Curva térmica a frio | Perfil T300, θ inicial zero. Ensaios separados a 1,2, 1,5, 2, 3 e 7,2 vezes Ir. | Disparos em 355,687, 176,336, 86,305, 35,335 e 5,844 s. Exigir todos os pontos e monotonia. |
| D42 | Memória térmica | T300 com θ inicial 0,75. Aplicar 2 Ir. Comparar com o mesmo ensaio a frio. | Dispara em 24,013 s em vez de 86,305 s. Cortar e voltar a ligar a alimentação não apaga o calor acumulado. |
| D43 | Arrefecimento e rearme | T300 disparado com θ = 1. Corrente nula. Rearme manual permitido para θ ≤ 0,5. | Bloqueado aos 200 s. Permitido a partir de 207,944 s. Sem comando permanece disparado mesmo depois de arrefecer. |
| D44 | Curva comercial | Selecionar referência, revisão, ajuste, polos alimentados, ambiente e estado inicial. Digitalizar a banda do fabricante em pelo menos cinco correntes, incluindo 7,2 Ir quando publicado. | Cada ponto dentro da banda e cada zona de não disparo respeitada. Na referência Schneider classe 10A citada, verificar a janela de 2 a 10 s a 7,2 Ir nas condições indicadas. Um ponto não valida a curva. |
| D45 | Disparo magnético | Modelo didático com limiar de 8 In inclusivo e atraso de 5 ms, via térmica desativada neste ensaio. Aplicar 7,9 In por 20 ms, depois 8,1 In por 4 e 10 ms separados por repouso. | Apenas o último pulso dispara, 5 ms após o início. Registar separadamente a ordem e a abertura dos contactos. |
| D46 | Fusível adiabático | Limiar de pré-arco 100 A²s sem arrefecimento. Corrente de 10 A por 0,5 s, logo depois 20 A. | Acumula 50 A²s no primeiro trecho. Pré-arco aos 0,625 s totais. Num modelo de corte instantâneo fica aberto até substituição. |
| D47 | Relé de falta de fase | Supervisor de três fases com atraso de 200 ms e limiar de 80% da tensão nominal por fase. Anular uma fase durante 150 ms, recuperar e repetir por 300 ms. | Primeiro evento não dispara. No segundo, saída de permissão cai aos 200 ms. Não declarar falta de tensão apenas por corrente de carga nula. |
| D48 | Emergência de dois canais | Perfil S2 em marcha. Abrir um canal e manter o outro fechado durante 200 ms. Restabelecer os dois. | Permissão cai em 20 ms. Falha de discrepância aos 100 ms. Fechar os canais não arranca a máquina. O eixo pode continuar em movimento. |
| D49 | Rearme monitorizado | S2 com entradas restabelecidas e retorno válido. Manter reset alto desde antes da recuperação. Depois largar e gerar novo pulso. | Nível antigo não rearma. Novo flanco válido limpa a falha e autoriza a marcha. É necessária uma ordem de marcha distinta. |
| D50 | Contactor colado e retorno | S2 com contacto de potência de K1 soldado. Retirar comando, simular retorno NF de K1 aberto e tentar rearmar. | K1 físico continua fechado, segundo contactor abre, retorno impede rearme. Mostrar estados de bobina e contacto separadamente. Repetir após reparar. |

## Variadores, arrancadores e peças próprias

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D51 | Limitador de arranque CC | M24 bloqueado. Inserir 4 Ω externos e depois reduzir para 2 Ω e 0 Ω em ensaios breves. | 4, 6 e 12 A. Na primeira etapa o resistor externo dissipa 64 W. Em movimento recalcular com a fcem. |
| D52 | Arrancador suave | A400 parado. Modelo fundamental a 50%, 75% e 100% da tensão, frequência fixa e impedância constante. | Correntes de linha de 30, 45 e 60 A. Binários de 7,5, 16,875 e 30 N·m. Sem extrapolar para harmónicas de tirístores. |
| D53 | Rampa e bypass | Rampa linear de 40 a 100% em 3 s. Bypass só com fim de rampa, autorização e sem falha. | 70% em 1,5 s. Nunca fechar antes dos 3 s. Falha aos 2,9 s inibe o bypass. Confirmar que saída não fica alimentada por via paralela. |
| D54 | Variador V/f | 400 V entre linhas a 50 Hz, sem reforço, tensão limitada a 400 V. Pedir 25, 50 e 60 Hz. | 200, 400 e 400 V eficazes da fundamental. Para quatro polos, campos a 750, 1500 e 1800 rpm. Eixo calculado separadamente. |
| D55 | Aceleração e desaceleração | Referência 0 → 50 Hz a 10 Hz/s. Aos 5 s pedir 0 a 20 Hz/s. | 20 Hz aos 2 s, 50 aos 5 s, 25 aos 6,25 s e zero aos 7,5 s. Verificar velocidade real e energia de travagem separadamente. |
| D56 | Passo inteiro e sentido | Motor de 1,8° sem perda de passo, 200 pulsos positivos e depois 50 negativos com assentamento. | Posição acumulada de 360° e depois 270°. Um pulso corresponde a um flanco ativo. |
| D57 | Microstepping | Motor de 200 passos/volta a 1/16, 1600 pulsos/s durante 2 s em regime de seguimento ideal. | 3200 micropassos, uma volta, 30 rpm de referência. Separar posição comandada e posição do rotor. |
| D58 | Perda de passos | Travar o eixo mecanicamente. Enviar 100 passos inteiros de 1,8° no modelo dinâmico. | Comando avança 180°, eixo permanece imóvel. Erro de seguimento visível na bancada. Sem sensor não inventar diagnóstico interno do controlador. |
| D59 | SSR com passagem por zero | Perfil CA ideal de tirístores. Seno a 50 Hz com zero ascendente em t = 0. Comando de 3 a 13 ms sobre resistência. | Condução dos 10 aos 20 ms. Com carga indutiva o corte aguarda o zero de corrente. Comparar com SSR aleatório que pode ligar aos 3 ms. |
| D60 | Fuga em SSR | SSR desligado modelado por 1 MΩ em série com carga de 100 kΩ sob 110 V eficazes. | 100 µA e 10 V na carga. Um voltímetro ideal revela a tensão residual. Com SSR ideal aberto a tensão na carga é zero. |

## Automóvel

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D61 | Comutador de ignição | Perfil de ensaio OFF, ACC, RUN, START. Saídas A, I, S. Largar a chave após START. | Vetores 000, 100, 110, 011 e retorno a 110. Conferir a tabela própria de cada variante. |
| D62 | Bateria e motor de arranque | Fonte de 12,6 V com 20 mΩ internos. Motor bloqueado de 40 mΩ, sem L e cabos ideais. | 210 A, 8,4 V nos bornes e 882 W de perdas internas. Verificar impacto nos restantes consumidores. |
| D63 | Arranque com rotação | Mesmo modelo com fcem de 6 V, depois largar START e abrir circuito de potência. | 110 A e 10,4 V nos bornes antes da abertura. Corrente nula depois. Roda livre mecânica impede que o motor térmico arraste o de arranque no perfil previsto. |
| D64 | Luzes | Perfil OFF, presença, médios, máximos exclusivos com presença mantida. Duas lâmpadas resistivas de 55 W a 12 V nos médios. | Estados 000, 100, 110, 101 na ordem presença/médios/máximos. Só o par de médios consome 9,167 A a 12 V. |
| D65 | Intermitência | Comando por impulsos ideal de 1,5 Hz, ciclo ativo de 50%, fase inicial ligada. Observar 10 s. | 15 períodos completos e 5 s ligados. Ao selecionar emergência ativar ambos os lados em fase no perfil comum. |
| D66 | Limpa-vidros com parque | Eixo da manivela a 60 rpm e θ = 90°. Pedir OFF. Parque em 0° com paragem ideal. | Mantém alimentação por mais 0,75 s e para em 360°. Corte total da bateria durante o percurso impede o regresso motorizado. |
| D67 | Limpa-vidros intermitente | Uma volta por varrimento a 60 rpm. Pausa de 3 s contada a partir do parque. | Arranques em 0, 4 e 8 s. Retornos em 1, 5 e 9 s. Não reiniciar a pausa a cada passo de simulação. |
| D68 | Interruptor térmico | Perfil de ventilador liga a 95 °C e desliga a 88 °C. Impor 80 → 96 → 92 → 87 °C. | Desligado, ligado, ligado e desligado. Manter estado na banda de histerese. |
| D69 | Sensor de cambota | Roda 60−2, 1200 rpm constantes, um flanco contado por dente existente. Comparar Hall digital e indutivo passivo. | 50 ms por volta, 58 flancos por volta, 1160 por segundo. Espaçamento normal 0,83333 ms e lacuna de 2,5 ms. Em repouso o indutivo não produz tensão por movimento. |
| D70 | Temperatura do motor | NTC à massa com 2,5 kΩ a 25 °C e 250 Ω a quente no perfil tabulado. Pull-up de 2,5 kΩ a 5 V. | 2,5 V a 25 °C e 0,45455 V a quente. Circuito aberto dá 5 V e curto dá 0 V. Diagnóstico distingue falha de medição válida. |

## Integração, regressões e desempenho

| ID | Prova | Montagem | Resultado esperado |
|---|---|---|---|
| D71 | Arranque e proteção coordenados | M24 com T300 a frio, Ir = 2 A. Ensaio livre e ensaio com eixo bloqueado. Medir a corrente real da armadura. | Livre, I = 12 exp(−t/2) A e θ nunca excede 0,12. Bloqueado, 6 Ir constantes, disparo a 300 ln(36/35) = 8,451 s. Confirmar abertura da alimentação. |
| D72 | Queda da rede de comando | H24 ligado a barramento de 24 V com 1 Ω de fonte. Acrescentar carga de corrente que absorve 19 A durante 50 ms. | Tensão de aproximadamente 4,98 V. Relé cai após 8 ms. Remover a carga permite nova atração se o comando ainda existir. Conferir a leitura no lote C. |
| D73 | Pneumática e comando | Cilindro do lote A com reed ligado a H24 por fonte ideal. Campo acima do limiar de fecho durante 100 ms e depois abaixo da queda. | Uma atração aos 15 ms e uma queda aos 108 ms após início do pulso. O contacto muda a ordem da eletroválvula no mesmo relógio de simulação. |
| D74 | Motor e bomba hidráulica | Bomba ideal do lote B com 10 cm³/volta a 1500 rpm contra 60 bar de diferença. Repetir a 30 bar. | 15 L/min, 1500 W e 9,5493 N·m a 60 bar. A 30 bar, binário e potência caem para metade à mesma velocidade. A carga regressa ao eixo do motor. |
| D75 | Balanço energético | M24 livre durante 2 s a partir do repouso. Integrar potência da fonte, perdas no cobre e energia cinética. | Fonte = 576(1−e⁻¹) J. Cobre = 288(1−e⁻²) J. Energia no eixo = 288(1−e⁻¹)² J. Resíduo dentro do limite. |
| D76 | Passo e repetibilidade | Repetir D12, D26, D41, D48 e D59 com passos máximos h, h/2 e h/4. Alterar a ordem de criação. | As duas últimas execuções respeitam limites face à referência. Mesma sequência de decisões. Sem eventos perdidos nem dupla comutação. |
| D77 | Pausa e retoma | Pausar T300 a 2 Ir após 20 s simulados, esperar 10 s reais e retomar. Repetir a 0,5× e 2×. | Disparo aos 86,305 s simulados em todos os casos. Guardar projeto conserva parâmetros. Se houver instantâneo, conservar também θ, eixo, temporizadores e falhas. |
| D78 | Conflito mecânico | Impor 100 e 120 rad/s ao mesmo eixo rígido por duas fontes ideais. Remover a segunda. | Identificar os dois componentes e suspender apenas o conjunto inválido. Sem NaN ou bloqueio da interface. Recuperar 100 rad/s. |
| D79 | Rastreabilidade e regressão | Executar ao menos uma prova parametrizada para cada uma das 102 fichas e 77 próprias. Guardar, reabrir e repetir projetos aprovados dos lotes A a C. | 179 IDs distintos reconciliados com o catálogo, zero peças sem prova e zero alterações de comportamento sem aprovação. Repetir os casos de importação quando existir mapeamento. |
| D80 | Desempenho em carga | Mesma máquina e compilação release. LE01 original e bancada separada com 10 M24, 10 H24, 10 T300 e 4 traços. Aquecer 10 s e medir 3 × 60 s por cenário a 1×. | Metas propostas por execução a 60 Hz. Quadro p95 ≤ 20 ms e p99 ≤ 33,4 ms. Comando até imagem p95 ≤ 100 ms. Avanço entre 0,98 e 1,02 s simulados/s real. Sem perda de eventos. |

## Referências técnicas complementares

- [Universidade do Michigan · CC](https://ctms.engin.umich.edu/CTMS/index.php?example=MotorSpeed&section=SimulinkModeling)
- [Schneider · Y–Δ](https://productinfo.se.com/tesysgigainstallationguide/tesys-giga-series-giga-contactors-and-giga-thermal-overload-relays-installation-guide/English/TeSys%E2%84%A2%20Giga%20Series%20Giga%20Contactors%20and%20Giga%20Thermal%20Overload%20Relays%20Installation%20Guide_0000447511.xml/%24/PanGu_3ContactorStar-Delta_0000449442)
- [Schneider · classe 10A](https://ckm-content.se.com/ckmContent/sfc/servlet.shepherd/document/download/0691H00000GeorNQAR#page=1)
- [Pilz · retorno](https://www.pilz.com/mam/pilz/content/editors_mm/safety_compendium_en_2017_12_low.pdf#page=144)
- [Omron · relés](https://www.ia.omron.com/data_pdf/guide/36/generalrelay_tg_e_10_3.pdf#page=13)
- [Omron · SSR](https://www.ia.omron.com/data_pdf/guide/18/ssr_tg_e_9_10.pdf#page=21)
- [Omron · fuga](https://www.ia.omron.com/support/glossary/meaning/4454.html)
- [Bosch · cambota](https://www.bosch-mobility.com/en/solutions/sensors/crankshaft-speed-sensor/)
- [Modelica · síncronas](https://build.openmodelica.org/Documentation/Modelica.Electrical.Machines.Examples.SynchronousMachines.html)
- [ABB · arrancadores suaves](https://library.e.abb.com/public/6b4e1a3530814df0c12579bb0030e58b/1SFC132060M0201.pdf)