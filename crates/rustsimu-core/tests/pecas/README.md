# A prova das peças

O que faz uma peça contar como pronta: o que ela faz, o que todas cumprem, e se a [`Matriz.csv`](../../../../Docs/Component-Library-RustSimu/Matriz.csv) diz a verdade.

```bash
cargo test -p rustsimu-core --test pecas
```

| Ficheiro | O que tem |
|---|---|
| `aparelhos.rs` | A prova do voltímetro, do amperímetro, do ohmímetro, dos wattímetros, do fator de potência e do cronómetro (FS308, FS310 a FS312, FS421, FS422 e FS439) |
| `ar.rs` | Reguladoras, temporizadores e cilindros de ar: o que já se corrigiu e tem de continuar certo |
| `armazenamento.rs` | A prova do reservatório, da mangueira, dos acumuladores, do filtro, dos permutadores, do multiplicador, dos distribuidores e dos tubos de óleo (FS137 a FS151) |
| `atuadores.rs` e [`atuadores/`](atuadores/README.md) | A prova dos cilindros de ar (FS096 a FS106) |
| `atuadores_oleo.rs` e [`atuadores_oleo/`](atuadores_oleo/README.md) | A prova dos cilindros de óleo (FS242 a FS246) |
| `bloqueio.rs` | A prova do bloqueio, do caudal, do contador, dos temporizadores e do sensor de anel (FS048 a FS066) |
| `bloqueio_oleo.rs` e [`bloqueio_oleo/`](bloqueio_oleo/README.md) | A prova do bloqueio do óleo: retenções, alternância, duas pressões e cartuchos (FS177 a FS188, FS217 e FS218) |
| `blocos.rs` | A prova das válvulas comutadas, dos temporizadores com reservatório, dos módulos de passo, do sequenciador, do comando bimanual e dos blocos de segurança (FS084 a FS093) |
| `bombas.rs` | A prova das unidades hidráulicas e das bombas de óleo (FS125 a FS132) |
| `cargas_oleo.rs` | A prova dos simuladores de carga, do motor e do atuador rotativo de óleo (FS247 a FS250) |
| `caudal_oleo.rs` | A prova das reguladoras de caudal, dos divisores e da válvula de lavagem (FS220 a FS231) |
| `celula_oleo.rs` | Uma célula de uma folha de prova de óleo: a peça, o nome e o que se liga a cada via |
| `centrais.rs` | A prova das centrais com sensor de carga e das direções (FS133 a FS136) |
| `controle.rs` | A prova dos blocos de controlo, do comparador e das duas placas (FS356 a FS373 e FS495 a FS497) |
| `circuito_oleo.rs` | Montar uma peça de óleo entre bombas, mangueiras e reservatórios, e as contas à parte |
| `cobertura.rs` | Uma coluna dada como feita na matriz ou na paleta tem de ser verdade; e o ensaio do próprio teste, que estraga a primeira peça de várias formas |
| `comandos.rs` | A prova dos botões e interruptores de comando |
| `comuns.rs` | O que todas cumprem: 8 orientações, guardar e reabrir, exportar, quatro línguas, e nada sem alimentação |
| `cursores_oleo.rs` | O cursor, as alavancas e a leitura das válvulas de pressão do óleo, com a simulação a correr |
| `direcionais.rs` | A prova das válvulas direcionais de ar (FS021 a FS047) |
| `direcionais/` | `circuito.rs` monta cada uma com a alimentação, os reservatórios e quem a comanda; `ensaios.rs` tem o que se prova em todas: caminhos, forças, tempos, caudal e avarias |
| `direcionais_oleo.rs` | A prova das válvulas direcionais de óleo (FS152 a FS176) |
| `direcionais_oleo/` | `circuito.rs` monta cada uma e faz a conta à parte das pressões; `ensaios.rs` tem o que se prova em todas; `outros.rs`, os comandos que só as configuráveis têm; `folha.rs`, a folha de prova |
| `embutidos.rs` e [`embutidos/`](embutidos/README.md) | A prova dos atuadores com a eletroválvula embutida (RS10500 a RS10509) |
| `ensaio.rs` | Montar uma peça entre fontes e reservatórios, e medir quanto demora e onde para |
| `excecoes.rs` | Onde uma peça se afasta da ficha, de propósito, e porquê |
| `fichas.rs` | Ler a matriz, a paleta e as fichas |
| `folha_da_rede_propria.rs` | A folha de prova das alimentações de vários condutores, da ponte, do transformador e da fonte trifásicos e dos seccionadores fusíveis |
| `folha_da_rede.rs` | A folha de prova da rede com valores: em cada página, o que se deve ler com a simulação a correr |
| `folha_das_maquinas.rs` | A folha de prova dos motores de contínua e universais, e o exemplo do rotor bloqueado |
| `folha_das_ondas.rs` | A folha de prova das ondas: geradores rápidos, díodos em alternada, duas frequências e cargas trifásicas |
| `folha_de_controle.rs` | A folha de prova dos blocos de controlo, do comparador e das duas placas |
| `folha_dos_aparelhos.rs` | A folha de prova dos aparelhos de medida, das lâmpadas e dos sensores de força e Hall |
| `folha_dos_passivos.rs` | A folha de prova dos condensadores, das bobinas e do transformador |
| `folha_dos_proporcionais.rs` | A folha de prova dos proporcionais |
| `folha_dos_semicondutores.rs` | A folha de prova dos semicondutores |
| `folha_dos_sensores.rs` | A folha de prova dos sensores de medida |
| `folha_das_resistencias.rs` | A folha de prova das resistências, dos potenciómetros e dos fusíveis |
| `folha_do_disparo.rs` | A folha de prova dos tirístores, do unijunção, dos fotodíodos e dos operacionais |
| `folha_de_atuadores.rs` | A folha de prova dos atuadores e dos medidores de ar |
| `folha_de_atuadores_oleo.rs` | A folha de prova do caudal, dos atuadores e dos medidores de óleo |
| `folha_de_blocos.rs` | A folha de prova do vácuo e dos blocos de válvulas |
| `folha_de_oleo.rs` | A folha de prova da alimentação e do armazenamento de óleo |
| `folha_de_prova.rs` | Montar uma folha de prova, e a do bloqueio, do caudal e da pressão, para experimentar no programa |
| `janela.rs` | O que a janela de um aparelho mostra: as leituras, o gráfico, o ecrã do osciloscópio, os cursores e a tabela que se guarda |
| `lampadas.rs` | A prova do sinaleiro, das lâmpadas, dos zumbadores e dos sensores de força e Hall (FS313, FS317 e FS423 a FS427) |
| `ligacao_controle.rs` | À volta das peças de controlo: a linha de sinal, a verificação do projeto, o que se lê e o que vem de um `.ct` |
| `ligacao_proporcionais.rs` | À volta dos proporcionais: a ligação pela TAG entre o amplificador e a válvula, a verificação do projeto, o que se lê, as alavancas e o que vem de um `.ct` |
| `ligacao_sensores.rs` | A ligação pela TAG entre as duas partes de um sensor: sem par, com dois, com o errado, copiada, com outro nome, entre folhas e vinda de um `.ct` |
| `main.rs` | A prova das peças |
| `fontes_do_ct.rs` | As fontes que vêm de um `.ct`: a peça nossa que cada uma é, medida ao importar e depois de reabrir |
| `fontes.rs` | Fontes e ligações elétricas, geradores e a folha de prova |
| `maquinas.rs` | A prova dos motores de contínua e universais, da bancada de ensaio e da ligação de eixos (FS344 a FS350, FS417 e FS584) |
| `medicoes.rs` | O que a bancada mede, contra contas feitas à mão |
| `medida.rs` | A prova dos manómetros, do indicador de pressão e dos medidores de vazão (FS114 a FS120) |
| `medida_oleo.rs` | A prova dos manómetros, do indicador de pressão e dos medidores de caudal de óleo (FS251 a FS253, FS256 e FS257) |
| `movimento.rs` | A conta à parte de um êmbolo, com a massa, os atritos e o amortecimento |
| `multimetro.rs` | A prova do multímetro (RS1084), em cada posição do seletor |
| `musculos.rs` | A prova dos músculos pneumáticos (FS111 a FS113) |
| `osciloscopio.rs` | A prova do osciloscópio (FS309): escalas, disparo, dois canais, sonda e amostras |
| `pressao.rs` | A prova das reguladoras de pressão, dos compensadores e dos pressostatos de ar (FS067 a FS078) |
| `pressostato_eletronico.rs` | A prova do pressostato eletrónico de ar (RS7577), e a folha de prova dele |
| `pressao_oleo.rs` | A prova das limitadoras, do contrabalanço, da sequência, da prioridade, da antichoque e do pressostato de óleo (FS189 a FS200, FS212 e FS219) |
| `proporcionais.rs` | A prova do cartão de valores pedidos, do solenoide com indicador de curso e dos amplificadores (FS412, FS420 e FS586 a FS588) |
| `proporcionais_ar.rs` | A prova da 5/3 proporcional e da reguladora comandada por tensão (FS094 e FS095) |
| `proporcionais_oleo.rs` | A prova das válvulas proporcionais de óleo, das duas de alavanca e da bomba (FS130 e FS232 a FS241) |
| `passivos.rs` | A prova do condensador, do condensador polarizado, da bobina e do transformador (FS284 a FS287) |
| `posicao.rs` | Os dois exemplos de posição em malha fechada, em ar e em óleo, com a carga a mudar, e oito malhas juntas |
| `rede.rs` | As peças da rede com valores: o que cada fonte e a resistência dão e pedem na folha (FS259 a FS261, FS265, FS271, FS273 e FS275) |
| `resistencias.rs` | A prova da resistência, dos termístores, do varístor, do LDR e dos potenciómetros (FS275 a FS280, FS282 e FS283) |
| `fusiveis.rs` | A prova dos fusíveis (FS281 e RS5001 a RS5004) |
| `rede_propria.rs` | A prova das alimentações com vários condutores, da ponte retificadora, do transformador trifásico e da fonte trifásica, que não têm ficha (RS3003 a RS3018) |
| `reguladas_oleo.rs` | A prova das redutoras, dos compensadores e do comando manual de óleo (FS201 a FS211 e FS213 a FS216) |
| `rotacao.rs` | A prova dos motores de ar e dos atuadores rotativos (FS107 a FS110) |
| `semicondutores.rs` | A prova dos díodos e dos LED (FS288 a FS293 e RS1089) |
| `sensores.rs` | A prova dos sensores de medida (FS117, FS118, FS121 a FS124, FS254, FS255, FS258 e FS428 a FS438) |
| `disparo.rs` | A prova do unijunção, do tirístor, do DIAC e do TRIAC (FS300 a FS303) |
| `luz_e_operacionais.rs` | A prova dos fotodíodos e dos operacionais (FS304 a FS307) |
| `transistores.rs` | A prova dos transístores, do optoacoplador e da fonte de corrente (FS294 a FS299, RS1083, RS1085 e RS1086) |
| `contas.rs` | As contas à parte: a bissecção, a junção, o transístor bipolar, o de efeito de campo e o termístor |
| `tratamento.rs` | A prova da alimentação e do tratamento do ar (FS001 a FS020) |
| `vacuo.rs` | A prova dos geradores de vácuo, da ventosa e da economizadora (FS079 a FS083) |
| `regua.rs` | A prova da régua de distâncias (FS590): o que cada marca atua, o encaixe no cilindro e a importação |
| `folha_da_regua.rs` | O exemplo da régua: um cilindro que vai e vem sozinho entre dois sensores |
| `indicador.rs` | A prova do indicador de estado (FS591) |
| `ferramentas.rs` | A prova do texto, da lista de peças, do retângulo, da elipse e da imagem (FS593 e FS596 a FS599) |
| `folha_das_ferramentas.rs` | A folha de prova das sete ferramentas |

## Provar uma peça

1. **Declarar** os ajustes e as falhas em [`src/symbols/params/`](../../src/symbols/params/README.md), com a faixa e o valor inicial da ficha. O painel, a gravação e o `.qet` ficam feitos.
2. **Simular** o que cada um muda, em `src/sim`.
3. **Escrever a prova** no ficheiro da família, com o nome da ficha (uma peça só nossa tem a dela em `Fichas-Proprias.md`): o valor esperado vem de uma tabela ou de uma conta escrita no teste, para cada ajuste no mínimo, no inicial e no máximo, para cada falha, com o estímulo a entrar e a sair, em `.toml`, `.json` e `.qet`, e a três velocidades. `comandos::botao_na` serve de modelo.
4. **Marcar** a linha na `Matriz.csv`, com `ficheiro::teste` na coluna Teste, e correr o `lista.py`. A Aprovação é do utilizador.
5. **Pedir a aprovação** com uma folha de prova: um circuito por cada maneira de a peça estar, gravado em `.provas/`, na raiz e fora do git, com `cargo test -p rustsimu-core --test pecas escreve_a_folha -- --ignored`. Uma família nova usa `ensaio::write_proof`.

`AINDA_FALHAM`, em `comuns.rs`, tem as peças que se sabe que ainda não cumprem. Quando uma passa a cumprir, o teste obriga a tirá-la de lá.
