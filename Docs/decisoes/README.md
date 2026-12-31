# Decisões

Uma página curta por decisão: o que se decidiu, porquê, o que ficou de fora e onde se vê no programa.
Uma decisão nova leva o número seguinte. Se mudar uma antiga, corrige-se a página dela e diz-se o que era.

| | Decisão | Em resumo |
|---|---|---|
| 1 | [O que o programa faz, e o que deixou de fazer](01-ambito.md) | Comando e potência, ar e óleo, com lista de peças; digital e GRAFCET voltam numa 0.0.x |
| 2 | [O formato dos projetos é o `.toml`](02-formato-dos-projetos.md) | `.toml` por omissão; o `.cad` só se importa e exporta |
| 3 | [O `.ct` do FluidSIM só se importa](03-ct-so-se-importa.md) | Abre-se, mas não se grava nesse formato |
| 4 | [Todos os bornes na grelha](04-grelha.md) | Módulo de 48 px, bornes em múltiplos de 24 |
| 5 | [A nossa peça é que manda](05-a-nossa-peca-manda.md) | Uma peça de fora com equivalente passa a ser a nossa |
| 6 | [Os símbolos estão em pastas com um `biblioteca.toml`](06-bibliotecas-de-simbolos.md) | IEC, QET e as do utilizador, no mesmo formato |
| 7 | [O nome de um borne vem das propriedades](07-nomes-dos-bornes.md) | Nunca se escreve no desenho de uma peça elétrica |
| 8 | [As vias de ar e de óleo veem-se sempre](08-vias-de-ar-e-oleo.md) | Todas desenhadas, e nada anda sem alimentação |
| 9 | [As válvulas direcionais configuram-se](09-valvulas-configuraveis.md) | Uma válvula com opções, em vez de uma peça por modelo |
| 10 | [Um solenoide liga-se à válvula pela TAG](10-eletricidade-e-fluidos.md) | `1Y1` comanda `1V1`, também noutra folha |
| 11 | [Cada condutor tem a sua cor](11-cores-dos-condutores.md) | L1, L2, L3, N, PE, CC; ligadas de origem |
| 12 | [Uma TAG repetida não dá aviso](12-tags-repetidas.md) | É cuidado de quem desenha |
| 13 | [Os fios, os números e os cabos](13-fios-e-numeros.md) | A 90°, presos aos bornes, numerados por potencial |
| 14 | [Uma só interface, em Slint, com a licença GPL](14-uma-so-interface.md) | Computador, tablet e telemóvel; Windows, Linux, macOS e Android |
| 15 | [As regras no núcleo, as janelas na aplicação](15-nucleo-sem-interface.md) | O núcleo não conhece a interface, e as pastas têm uma ordem |
| 16 | [O ecrã e o papel mostram o mesmo](16-um-so-desenho.md) | As mesmas medidas na folha, no PDF, no SVG e no DXF |
| 17 | [Os relatórios calculam-se, e saem em Excel](17-relatorios.md) | Sempre a partir do esquema; Excel, além do CSV |
| 18 | [O catálogo de artigos fica fora dos projetos](18-catalogo-de-artigos.md) | Serve a todos; o projeto leva uma cópia dos dados |
| 19 | [A legenda da folha é uma tabela](19-legenda-em-tabela.md) | Linhas, colunas e células, com campos entre chavetas |
| 20 | [A interface não fala de outros programas](20-nomes-de-outros-programas.md) | Os nomes só aparecem ao importar e exportar |
| 21 | [Quatro línguas, em todos os textos](21-linguas.md) | pt-BR, pt-PT, espanhol e inglês |
| 22 | [O utilizador é que decide o que envia](22-pedir-uma-peca.md) | O relatório de conversão pode seguir por uma issue |
| 23 | [As regras da casa, e quem as vigia](23-regras-da-casa.md) | Tamanhos, READMEs, retrato e um teste guardião |
| 24 | [Todas as peças entram, provadas](24-todas-as-pecas.md) | As 598 fichas e as peças nossas, desenhadas, simuladas e provadas, por partes |
| 25 | [Os ajustes e as falhas declaram-se uma só vez](25-ajustes-declarados.md) | Uma tabela por peça, de onde saem o painel, a gravação e a simulação |
| 26 | [Uma reguladora não dá ar, e o tempo sai do depósito](26-reguladoras-e-temporizadores.md) | Só a fonte dá ar; os temporizadores demoram o que o depósito demora a encher |
| 27 | [O ar enche volumes, e o estado lê-se da pressão](27-ar-em-volumes.md) | Cada troço tem uma pressão, e os cilindros andam ao ritmo do ar que entra e sai |
| 28 | [O ar traz água, e o tratamento tira-a](28-tratamento-do-ar.md) | Compressores com ciclo, copos que enchem e se purgam, reguladoras que aliviam |
| 29 | [Uma válvula muda quando a força chega](29-forcas-nas-valvulas.md) | Comando, mola e atrito decidem; uma eletroválvula precisa de ar na via 1; cada ficha tem a sua entrada |
| 30 | [As pressões abrem e fecham estas válvulas](30-bloqueio-caudal-e-pressao.md) | Retenções, reguladoras e compensadores decidem em cada instante; pilotos com relação de áreas |
| 31 | [Um bloco faz o que as peças dele fariam](31-vacuo-e-blocos.md) | Ejetores com curva, ventosas com peso, módulos que encostam, e blocos de segurança para ensinar |
| 32 | [Um atuador anda com a força que lhe sobra](32-atuadores-e-medida.md) | Forças em vez de velocidades, amortecimento, músculos, motores com binário e medidores |
| 33 | [Um atuador com eletroválvula é um circuito dentro de uma peça](33-atuadores-com-eletrovalvula.md) | Os 10500 a 10509 com válvula, reguladores e forças; fichas escritas por nós |
| 34 | [O óleo anda na mesma rede do ar](34-oleo-na-mesma-rede.md) | Uma só conta para os dois fluidos; perdas, pilotos com relação de áreas, compensação e acumuladores com o tempo |
| 35 | [A alimentação de óleo segue a ficha de cada peça](35-alimentacao-de-oleo.md) | Bombas, centrais com sensor de carga, direção, acumuladores, temperatura e multiplicador; o que fazem os projetos antigos |
| 36 | [As direcionais de óleo têm o carretel das de ar](36-direcionais-de-oleo.md) | Forças, tempos e perda de pressão nas 25 válvulas; alavancas de entalhes; o que fazem os projetos antigos |
| 37 | [Uma válvula de óleo é um conjunto de passagens que a pressão abre](37-bloqueio-e-pressao-do-oleo.md) | Como abrem e fecham as 43 de bloqueio e pressão; o que muda na conta; o que fazem os projetos antigos |
| 38 | [Um atuador de óleo anda com as forças, e um divisor mede para repartir](38-caudal-atuadores-e-medida-do-oleo.md) | Como regulam, andam e medem as 26 de caudal, atuadores e medida; até onde um divisor acerta; o que fazem os projetos antigos |
| 39 | [A tensão decide se uma carga trabalha](39-rede-com-valores.md) | Como a folha usa a tensão e a corrente de cada ramo; a partir de quando uma lâmpada acende e uma bobina atrai; onde ainda vale a cor dos fios |
| 40 | [Só se segue no tempo a malha que o pede](40-rede-no-tempo.md) | Como se calculam um díodo em alternada, um PWM rápido, uma bobina ou um condensador; que valor decide se uma carga trabalha |
| 41 | [Os semicondutores calculam-se pela curva](41-semicondutores-por-curvas.md) | Fonte de corrente, multímetro, IGBT e optoacoplador entram na 0.0.4; Schottky e TVS são tipos do díodo |
| 42 | [As peças com memória guardam o modo entre passos](42-pecas-com-memoria.md) | Tirístor, TRIAC, DIAC, unijunção, operacional e filamento; o passo parte-se à volta de cada disparo |
| 43 | [O calor conta-se no tempo, e um fusível funde pela curva dele](43-calor-luz-e-fusiveis.md) | A tolerância escolhe-se e não se sorteia; as faixas de cor escrevem o valor; cada polo de um fusível tem o seu elo |
| 44 | [Os aparelhos de medida contam o tempo da simulação](44-aparelhos-de-medida.md) | Uma pausa ou outro ritmo não mudam a energia nem a média; o osciloscópio avisa quando as amostras não chegam |
| 45 | [Um segundo simulado dura um segundo, e as imagens não esperam](45-um-segundo-dura-um-segundo.md) | O atraso do relógio recupera-se; um projeto pesado simula-se noutra thread, com as folhas em paralelo |
| 46 | [O veio entra na mesma conta da corrente](46-veio-na-mesma-conta.md) | A velocidade é um nó da rede; o que segura uma carga parada; motores de contínua, série e universais; por agora na bancada |
| 47 | [As máquinas de alternada calculam-se no tempo, em dois eixos](47-campo-girante-em-dois-eixos.md) | Indução, síncrona e monofásica na conta da rede e do veio; comparada com o Modelica; por agora na bancada |
| 48 | [O comando e a proteção dizem quando vão mudar](48-comando-e-protecao-no-tempo.md) | Bobinas, contactos, temporizadores, curvas de disparo e relé de segurança com instantes certos; por agora na bancada |
| 49 | [O que se manda e o que o motor faz são coisas separadas](49-acionamentos-e-automovel.md) | Variador, arrancador suave, motor de passo, relé de estado sólido, limpa-vidros e sensores; por agora na bancada |
| 50 | [O eixo, o comando, o ar e o óleo andam no mesmo relógio](50-tudo-na-mesma-conta.md) | Conflitos com nome, bomba no eixo, pausa e ritmo, e a tabela das 179 peças do lote D; por agora na bancada |
| 51 | [O veio na folha tem um encaixe próprio](51-o-veio-na-folha.md) | O encaixe não é um borne; a velocidade vem da conta; o motor calcula-se pela placa; o que muda nos projetos antigos |
| 52 | [O que entra na 0.0.4A, e o que fica para a 0.0.x](52-o-que-entra-na-0-0-4a.md) | Ar, óleo, rede elétrica, nove máquinas, sinais analógicos e sete ferramentas da folha; o resto depois |
| 53 | [Uma medida traz a qualidade com ela](53-uma-medida-traz-a-qualidade.md) | A TAG e o âmbito, dois sensores com o mesmo nome, a saída em corrente na rede, o laço aberto e o prazo de uma leitura; por agora na bancada |
| 54 | [Um bloco, em circuito ou em diagrama](54-um-bloco-duas-vistas.md) | O relógio das amostras, a ordem dos blocos, os anéis recusados, a alimentação que limita a saída, o PID e a realimentação de estado; por agora na bancada |
| 55 | [A abertura parcial entra na rede que já existe](55-a-abertura-parcial-entra-na-rede.md) | O carretel como uma lista de arestas, as leis novas ao lado das antigas, e o pedido, a corrente, a posição e o caudal como quatro valores; por agora na bancada |
| 56 | [A malha fechada do cilindro](56-a-malha-fechada-do-cilindro.md) | As duas bancadas, a ordem de cada amostra, os ganhos em ar e em óleo, o módulo do óleo e o fim da escala; por agora na bancada |
| 57 | [O que não muda o resultado da malha, e o que a falha faz](57-o-que-nao-muda-o-resultado.md) | Passos iguais com qualquer ecrã, a pausa, o circuito contra o diagrama, o transmissor sem alimentação e a bomba no eixo; por agora na bancada |
| 58 | [A peça que mede dá o nome ao sensor](58-a-peca-que-mede-da-o-nome.md) | As duas metades na folha, a mudança de nome, a cópia, as saídas sem leitura e os limites de comutação |
| 59 | [Os blocos de controlo na folha](59-os-blocos-na-folha.md) | A linha de sinal, o zero da folha, o relógio de meio milissegundo, a derivada por período e o comparador que atua contactos |
| 60 | [Os proporcionais na folha](60-os-proporcionais-na-folha.md) | A régua em vez do carretel a meio, o amplificador ligado pela TAG, as alavancas e os tempos do carretel |
| 61 | [Uma malha fechada na folha](61-uma-malha-na-folha.md) | O passo partido em 5 ms, o que a válvula obedece, as folhas que não se esperam, os dois projetos de posição e a fluidez com oito malhas |
| 62 | [As ferramentas da folha](62-as-ferramentas-da-folha.md) | A régua que é do cilindro, a seta com a simulação parada, a imagem dentro do projeto, as figuras à frente e a lista de um `.ct` |
| 63 | [Desenhar e calcular só o que muda](63-fazer-so-o-que-muda.md) | O que se refaz entre duas imagens, as voltas a mais do cálculo, e um passo demorado que espera pela imagem dele |

## As quinze de novembro

Antes destas páginas, as decisões estavam numeradas de D1 a D15 na [avaliação técnica](../historico/Avaliacao-Tecnica-Completa-RustSimu.md). Alguns comentários do código e documentos antigos ainda usam esses números.

| Antiga | Assunto | Hoje |
|---|---|---|
| D1 | O `.cad` deixa de ser formato de gravação | [2](02-formato-dos-projetos.md) |
| D2 | Nomes codificados dos símbolos | Substituída pela [6](06-bibliotecas-de-simbolos.md) |
| D3 | Símbolos sem bornes não entram na simulação | Em vigor: `is_wireable`, em `symbols/canonical.rs` |
| D4 | PDF vetorial, com o tipo de letra incluído | [16](16-um-so-desenho.md) |
| D5 | Grelha de 48 px | [4](04-grelha.md) |
| D6 | Todos os bornes com nome | [7](07-nomes-dos-bornes.md) |
| D7 | Referências cruzadas e réguas de bornes | Em vigor: [Referencias-e-reguas.md](../normas/Referencias-e-reguas.md) |
| D8 | Grupos e seleção de várias peças | Em vigor: `editing/selection.rs` e `editing/transform.rs` |
| D9 a D15 | Barras, painéis, menus e janelas | Eram da interface antiga; a de hoje está na [14](14-uma-so-interface.md) |
