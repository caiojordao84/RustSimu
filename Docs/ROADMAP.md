# Roadmap do RustSimu

Documento interno e vivo. Diz o que vem a seguir, por versão. O que já saiu está no [CHANGELOG](../CHANGELOG.md), e o plano da 0.0.3, ponto por ponto, no [histórico](historico/Roadmap-0.0.3.md).

**Como usar:** uma ideia nova vai para a [Caixa de ideias](#caixa-de-ideias), no fim, mesmo que seja só uma frase ou um link. Quando for analisada, passa para uma versão ou fica com a razão por que não avança.

Marcas: `[ ]` por fazer, `[~]` em parte, `[x]` feito. Esforço: **P** pequeno, **M** médio, **G** grande, **GG** muito grande.

## Resumo

| Versão | Tema | Estado |
|---|---|---|
| 0.0.3 | Desenho mais rápido, relatórios, cabos, artigos, bibliotecas, legendas, blocos prontos e a higienização | Publicada em 26/12/2026 |
| **0.0.4A** | **Ar, óleo, rede elétrica, sinais analógicos, e o RustSimu no navegador** | Em curso desde 27/12/2026: as 416 peças estão provadas e aprovadas desde 31/12/2026; falta fechar a versão web e publicar |
| 0.0.x | O resto das máquinas, comando e proteção, automóvel, digital, GRAFCET, ANSI/NEMA e ligações ao exterior | A seguir; 292 peças |

## 0.0.4A: ar, óleo, rede elétrica e sinais analógicos, e no navegador

Em 30/12/2026 o âmbito mudou: até aí, a 0.0.4 só saía com todas as peças. O que entra e o que fica para depois está na [decisão 52](decisoes/52-o-que-entra-na-0-0-4a.md).

**A versão só sai quando estas três coisas forem verdade:**

1. As **416 peças** marcadas `0.0.4A` na [lista de peças](Component-Library-RustSimu/README.md) (383 fichas e 33 peças nossas sem ficha) estão provadas: desenho, simulação, ajustes, falhas, integração e teste. Nem 99% serve.
2. O programa **abre no navegador**, com as mesmas peças e a mesma simulação.
3. Os **183 exemplos `.ct`** que não têm peças digitais nem GRAFCET chegam completos à folha. Chegam todos desde 31/12/2026, com o pressostato eletrónico de ar, e todos trabalham; os outros 92, dos 275, ficam para a 0.0.x.

### Regras

- **O que é uma peça pronta** está em [Quando uma peça está pronta](Component-Library-RustSimu/README.md#quando-uma-peça-está-pronta). Vale para todas, também para as que já temos.
- **Primeiro o cálculo, depois as peças.** Cada lote começa pela sua base, provada com circuitos simples, antes da primeira peça.
- **Um cálculo novo não estraga o que funciona.** Os projetos de exemplo dão o mesmo resultado, ou a diferença é explicada e aprovada.
- **Desenhos aprovados por família**, no comparador, antes de entrarem no programa.
- **Cada lote fecha sozinho:** suíte verde, projetos antigos a abrir, um projeto de exemplo por família e a página do navegador a funcionar.
- **A casa fica arrumada em cada lote, não no fim.** Valem as [regras da casa](decisoes/23-regras-da-casa.md): o guardião passa, cada pasta nova traz o seu README, cada decisão que dure tem a sua página, e o lote não fecha com código repetido ou por usar.
- A lógica fica no `rustsimu-core`; os textos novos entram nas quatro línguas; a interface não menciona outros programas nem marcas.

### Ordem

| Parte | O que é | Fichas | Esforço | Depende de |
|---|---|---:|---|---|
| 1 (feita) | Trazer a versão do navegador | | M | |
| 2 (feita) | A prova: matriz vigiada e bancada de ensaio | | M | |
| 3 (feita) | Corrigir o que já sabemos que falha | (26) | M | 2 |
| 4 (feita) | Lote A: ar | 116 | GG | 3 |
| 5 (feita) | Lote B: óleo | 120 | GG | 3 |
| 6 (feita) | Lote C: rede elétrica com valores | 71 | GG | 2 |
| 7 (fechada) | Lote D: as máquinas de contínua e universais, a bancada e o veio | 10 | GG | 6 |
| 8 (feita) | Lote E: sinais analógicos, controlo e proporcionais | 59 | G | 4, 5 e 6 |
| 9 (feita) | Do lote I: imagem, régua do cilindro e ferramentas da folha | 7 | M | 8 |
| 10 | Fecho e publicação | | G | todas |

As 26 da parte 3 são fichas dos lotes seguintes: corrigem-se já, e provam-se por completo no seu lote. As que são de um lote que ficou para a 0.0.x provam-se lá.

### 1. Trazer a versão do navegador

Vem primeiro para as peças novas se irem experimentando também lá, e porque o protótipo se afasta do programa a cada mudança.

- [x] Protótipo feito fora deste repositório: abre os exemplos, simula-os e exporta. 75 imagens por segundo num exemplo, cerca de 50 com 16 folhas a simular, e 9 MB para descarregar.
- [x] Trazer as mudanças para aqui: disco em memória, relógio, WebGL, e diálogos de abrir e guardar.
- [x] Guardar os projetos, as preferências e as bibliotecas do utilizador entre visitas. O que ficou por guardar é proposto ao voltar, e dois separadores veem os mesmos projetos.
- [x] Rever os atalhos que o navegador apanha (`Ctrl+N`, `Ctrl+W`, `Ctrl+T`, `Ctrl+Tab`): lá usam `Alt`.
- [x] Compilar a página no CI em cada push, sem a publicar. Escrito em `ci.yml`; a primeira corrida é no próximo push.

**Pronto quando:** se fizer um projeto na página, fechar o separador, e ele lá estar ao voltar.

### 2. A prova

- [x] **Teste de cobertura:** lê a `Matriz.csv` e a `Paleta.csv` e falha se uma peça marcada como feita não existir na biblioteca, não tiver os ajustes todos ou não tiver o teste que indica.
- [~] **Bancada de ensaio:** montar um circuito pequeno, dar o estímulo, avançar o tempo e medir, com margem. Mede pressão, posição e a alimentação que chega a cada fio. O caudal, a tensão e a corrente entram com o cálculo de cada um, nas partes 4, 5 e 6: hoje a simulação não os tem.
- [x] **Ensaios comuns a todas as peças:** 8 orientações, guardar e reabrir, exportar, quatro línguas, e nada a funcionar sem alimentação. Correm nas 243 da biblioteca, e todas passam.
- [x] **Ajustes e falhas nas propriedades:** uma [forma única de os declarar](decisoes/25-ajustes-declarados.md), com unidade, faixa e valor inicial. São 2594 ajustes: não se escrevem janelas à mão.
- [x] Na release, a versão 0.0.4 não se publica com peças do âmbito dela por provar.
- [x] Corrigido o que os ensaios apanharam: a conversão de psi (147 por MPa em vez de 145), as válvulas configuráveis, que se passam a encontrar também pelo que são ("solenoide", "mola"), e as de ar, que em espanhol e inglês se chamavam "de óleo".
- [x] **A primeira peça:** o botão NA (FS460), aprovado em 27/12/2026.

**Pronto quando:** a primeira peça passar por tudo, do desenho à aprovação, e o teste falhar ao estragar qualquer parte dela.

### 3. Corrigir o que já sabemos que falha

- [x] **Reguladores de pressão** (FS004, FS005, FS067 a FS071): a `PVP1`, a `PRV` e a `PPE2` deixam passar o ar que recebem, até à pressão escolhida, e sem alimentação não dão nada. Na `PVP1` o ar entra por baixo: os números 1 e 2 trocaram de sítio.
- [x] **O que a importação perdia** (19 fichas): a abertura das reguladoras de caudal, o tempo dos temporizadores de ar, o tempo e a contagem dos relés, os detetores, o comutador, as válvulas de 2 e 4 vias, os cilindros que faltavam, o curso e a posição inicial. Os pormenores estão no lote A de [Peças dos `.ct` que faltam](Pecas-CT-Em-Falta.md#a-já-temos-peça-falta-ligar).
- [x] O relatório de importação diz «Apenas desenho» de uma peça que não simula. Pergunta-o à própria simulação.

**Pronto:** os exemplos `.ct` completos passaram de 78 para 126 em 27/12/2026. A regra das reguladoras e dos temporizadores está na [decisão 26](decisoes/26-reguladoras-e-temporizadores.md).

**Fica para a parte 4:** o caudal nominal do ficheiro (`NN_FLOW`), o desenho simplificado da `PPE2` e o resto dos ajustes das fichas dos temporizadores e dos cilindros.

### 4. Lote A: ar

- [x] **Base:** pressão em número em cada tubo, caudal pelas passagens (e na bancada), e volumes que enchem e esvaziam com o tempo. Vácuo na mesma conta. Ver a [decisão 27](decisoes/27-ar-em-volumes.md); ritmo dos cilindros aprovado em 27/12/2026.
- [x] **Alimentação e tratamento** (20): compressores, filtros, purgas, lubrificador, secador, arrefecedor, depósitos, arranque progressivo. Desenhos aprovados em 27/12/2026, peças no programa e as 20 fichas com a sua prova (`tests/pecas/tratamento.rs`). Regras na [decisão 28](decisoes/28-tratamento-do-ar.md); exemplo em `Projetos/Central de Ar Comprimido.toml`. Peças aprovadas a funcionar no mesmo dia.
- [x] **Direcionais** (27): cada uma com entrada própria na biblioteca. Desenhos aprovados em 27/12/2026, peças no programa e as 27 fichas com a sua prova (`tests/pecas/direcionais.rs`). Regras na [decisão 29](decisoes/29-forcas-nas-valvulas.md); exemplo em `Projetos/Ciclo Pneumático.toml`. Peças aprovadas a funcionar no mesmo dia.
- [x] **Bloqueio, caudal e pressão** (31): retenções simples, com mola e pilotadas, bocais, orifícios, contador, temporizadores, compensadores, pressostatos. Desenhos aprovados em 27/12/2026, peças no programa e as 31 fichas com a sua prova (`tests/pecas/bloqueio.rs` e `pressao.rs`). Regras na [decisão 30](decisoes/30-bloqueio-caudal-e-pressao.md); exemplo em `Projetos/Encher e Esvaziar um Depósito.toml`. Peças aprovadas a funcionar no mesmo dia.
- [x] **Vácuo e blocos** (15): ejetores, válvulas de vácuo, sequência, módulos de passo, sequenciador, comando bimanual, bloco de segurança. Desenhos aprovados em 27/12/2026, peças no programa e as 15 fichas com a sua prova (`tests/pecas/vacuo.rs` e `blocos.rs`). Regras na [decisão 31](decisoes/31-vacuo-e-blocos.md); exemplo em `Projetos/Pegar e Largar com Vácuo.toml`. Peças aprovadas a funcionar no mesmo dia.
- [x] **Atuadores e medida** (23): cilindros de haste dupla, de várias posições e sem haste, rotativos, músculos, manómetros e caudalímetros. Desenhos aprovados em 27/12/2026, peças no programa e as 23 fichas com a sua prova (`tests/pecas/atuadores.rs`, `rotacao.rs`, `musculos.rs` e `medida.rs`). Regras na [decisão 32](decisoes/32-atuadores-e-medida.md); exemplo em `Projetos/Medir um Cilindro e um Motor.toml`. Peças aprovadas a funcionar no mesmo dia.
- [x] **As nossas sem ficha** (10): os atuadores com a eletroválvula embutida, 10500 a 10509, com a garra (10506). Os desenhos já estavam aprovados. Têm [fichas nossas](Component-Library-RustSimu/Fichas-Proprias.md) e a prova de cada uma (`tests/pecas/embutidos.rs`). Regras na [decisão 33](decisoes/33-atuadores-com-eletrovalvula.md); exemplo em `Projetos/Agarrar e Virar uma Peça.toml`. Peças aprovadas a funcionar em 27/12/2026. As duas válvulas 5/3 (centro em escape e centro sob pressão) já estão provadas com as direcionais.

**Pronto quando:** um depósito encher e esvaziar no tempo que a conta dá, e o regulador segurar a pressão com o consumo a mudar.

### 5. Lote B: óleo

- [x] **Base:** pilotagem com relação de áreas, drenos, compensação de pressão, sensor de carga e perda de carga; acumuladores que dependem do tempo. O cálculo está feito e provado (`oleo_valvulas.rs`, na crate `fluidos`), na mesma rede do ar: ver a [decisão 34](decisoes/34-oleo-na-mesma-rede.md). Diferenças nos circuitos antigos aprovadas em 27/12/2026. A temperatura entrou com os permutadores da alimentação.
- [x] **Alimentação** (26): bombas variáveis, reversíveis e de palhetas, bomba acionada a ar, centrais com sensor de carga, direção hidrostática, filtro, permutadores, multiplicador de pressão. Desenhos aprovados em 27/12/2026, em [`revisao-alimentacao-oleo.html`](Estilo-Valvulas-SVG/revisao-alimentacao-oleo.html): 23 peças, com três que já existiam. O tubo, a via e a derivação (FS149 a FS151) são ferramentas da folha. Peças no programa e as 26 fichas com a sua prova (`tests/pecas/bombas.rs`, `centrais.rs` e `armazenamento.rs`). Regras na [decisão 35](decisoes/35-alimentacao-de-oleo.md); exemplo em `Projetos/Central de Óleo com Acumulador.toml`. Peças aprovadas a funcionar em 28/12/2026.
- [x] **Direcionais** (25): cada uma com entrada própria na biblioteca. Desenhos aprovados em 28/12/2026, em [`revisao-direcionais-oleo.html`](Estilo-Valvulas-SVG/revisao-direcionais-oleo.html). Peças no programa e as 25 fichas com a sua prova (`tests/pecas/direcionais_oleo.rs`). Regras na [decisão 36](decisoes/36-direcionais-de-oleo.md); exemplo em `Projetos/Fixar e Prensar em Sequência.toml`. Peças aprovadas a funcionar em 28/12/2026.
- [x] **Bloqueio e pressão** (43): retenções pilotadas e duplas, contrabalanço, sequência, redutoras, compensadores, cartuchos, joystick. Desenhos aprovados em 28/12/2026, em [`revisao-bloqueio-pressao-oleo.html`](Estilo-Valvulas-SVG/revisao-bloqueio-pressao-oleo.html): 40 peças novas, com três que já existiam. Peças no programa e as 43 fichas com a sua prova (`tests/pecas/bloqueio_oleo.rs`, `pressao_oleo.rs` e `reguladas_oleo.rs`). Regras na [decisão 37](decisoes/37-bloqueio-e-pressao-do-oleo.md); exemplo em `Projetos/Fixar com Pressão Reduzida.toml`. Peças aprovadas a funcionar em 28/12/2026.
- [x] **Caudal, atuadores e medida** (26): reguladoras compensadas de 2 e 3 vias, divisores, sincronismo, amortecimento, simulador de carga, rotativos, caudalímetros. Desenhos aprovados em 28/12/2026, em [`revisao-caudal-atuadores-medida-oleo.html`](Estilo-Valvulas-SVG/revisao-caudal-atuadores-medida-oleo.html): 20 peças novas, com seis que já existiam. Peças no programa e as 26 fichas com a sua prova (`tests/pecas/caudal_oleo.rs`, `atuadores_oleo.rs`, `cargas_oleo.rs` e `medida_oleo.rs`). Regras na [decisão 38](decisoes/38-caudal-atuadores-e-medida-do-oleo.md); exemplo em `Projetos/Dois Cilindros a Par.toml`. Peças aprovadas a funcionar em 28/12/2026.

**Pronto:** em `Projetos/Dois Cilindros a Par.toml`, dois cilindros com cargas diferentes avançam a par com o divisor e desacertam sem ele. Lote fechado em 28/12/2026.

### 6. Lote C: rede elétrica com valores

Os [critérios de aceitação](Estilo-Valvulas-SVG/Lote-C-criterios.md) (62 provas, com a conta de cada uma, as tolerâncias e o orçamento da LE01) são do utilizador, de 29/12/2026, e mandam neste lote. A [mesma lista em página](Estilo-Valvulas-SVG/Lote-C-revisao.html) serve para marcar resultados.

- [x] **C1. Rede em contínua:** propriedades, unidades e bornes ligados ao cálculo de cada ramo, com a conectividade, os valores e os estados separados. Feita em 29/12/2026, com a [decisão 39](decisoes/39-rede-com-valores.md) e as provas C01 a C06, C08 (com duas resistências), C56, C57 e C59 em [`rede.rs`](../crates/rustsimu-core/tests/simulacao/rede.rs). As seis fichas reabertas (FS259, FS260, FS261, FS265, FS271 e FS273) foram aprovadas a funcionar no mesmo dia, na `.provas/Prova rede com valores.toml`. A fonte de corrente (C07) está na [decisão 41](decisoes/41-semicondutores-por-curvas.md). O código de cores, a tolerância e o potenciómetro (C08 a C10) foram com os passivos.
- [x] **C2. Energia, tempo e frequência:** bobinas, condensadores, condições iniciais, alternada, trifásico e potências. O cálculo está feito desde 29/12/2026, com a [decisão 40](decisoes/40-rede-no-tempo.md):
  - [x] Na bancada, C11 a C20 em [`energia.rs`](../crates/rustsimu-core/tests/simulacao/energia.rs) e C49 a C55 em [`trifasico.rs`](../crates/rustsimu-core/tests/simulacao/trifasico.rs). Da C58, o RC e a ponte filtrada; o tirístor é da C3.
  - [x] Na folha, geradores rápidos, díodos em alternada, duas frequências no mesmo circuito e cargas trifásicas, em [`ondas_na_folha.rs`](../crates/rustsimu-core/tests/simulacao/ondas_na_folha.rs) e na `.provas/Prova ondas e trifásico.toml`.
  - [x] Condensador, condensador polarizado e bobina na folha (FS284 a FS286), com a carga guardada entre passos, e o transformador com a relação de espiras (FS287): em [`energia_na_folha.rs`](../crates/rustsimu-core/tests/simulacao/energia_na_folha.rs), nas provas [`passivos.rs`](../crates/rustsimu-core/tests/pecas/passivos.rs) e na `.provas/Prova condensadores, bobinas e transformador.toml`.
  - [x] Aprovação do utilizador às quatro peças a trabalhar, em 29/12/2026.
- [x] **C3. Semicondutores:** o modelo e os limites de cada um, na [decisão 41](decisoes/41-semicondutores-por-curvas.md). Com três peças que não têm ficha (fonte de corrente, IGBT e optoacoplador), e Schottky e TVS como tipos do díodo.
  - [x] Na bancada, C07, C21 a C30 e C35 em [`semicondutores.rs`](../crates/rustsimu-core/tests/simulacao/semicondutores.rs), em 29/12/2026.
  - [x] Na bancada, tirístor, TRIAC, DIAC, unijunção e operacional (C31 a C34) e o controlo de fase da C58, em [`disparo.rs`](../crates/rustsimu-core/tests/simulacao/disparo.rs), em 29/12/2026, com a [decisão 42](decisoes/42-pecas-com-memoria.md).
  - [x] Desenhos aprovados em 29/12/2026: os 20 da família, a fonte de corrente, o IGBT, o optoacoplador e o multímetro.
  - [x] Na folha, a fonte de corrente, os díodos (com Schottky e TVS), os LED, o Zener, os transístores, o IGBT e o optoacoplador (FS288 a FS299, RS1083, RS1085, RS1086 e RS1089), em 29/12/2026: provas em [`semicondutores.rs`](../crates/rustsimu-core/tests/pecas/semicondutores.rs) e [`transistores.rs`](../crates/rustsimu-core/tests/pecas/transistores.rs), e a `.provas/Prova semicondutores.toml`.
  - [x] Aprovação do utilizador a essas 16 linhas da lista (12 fichas e 4 peças sem ficha) a trabalhar, em 29/12/2026.
  - [x] Na folha, o unijunção, o tirístor, o DIAC, o TRIAC, os dois fotodíodos e os dois operacionais (FS300 a FS307), em 29/12/2026: provas em [`disparo.rs`](../crates/rustsimu-core/tests/pecas/disparo.rs) e [`luz_e_operacionais.rs`](../crates/rustsimu-core/tests/pecas/luz_e_operacionais.rs), e a `.provas/Prova tirístores, luz e operacionais.toml`.
  - [x] Aprovação do utilizador a essas oito peças a trabalhar, em 29/12/2026.
- [x] **Os outros passivos** (FS275 a FS283): resistência com código de cores e tolerância, NTC, PTC, varístor, LDR com e sem lâmpada, fusíveis e potenciómetros, com a [decisão 43](decisoes/43-calor-luz-e-fusiveis.md).
  - [x] Na bancada, em [`calor.rs`](../crates/rustsimu-core/tests/simulacao/calor.rs), e na folha, com C08 a C10, em [`resistencias.rs`](../crates/rustsimu-core/tests/pecas/resistencias.rs) e [`fusiveis.rs`](../crates/rustsimu-core/tests/pecas/fusiveis.rs), em 29/12/2026. Entram os fusíveis de dois, três e quatro polos (RS5001 a RS5004).
  - [x] Aprovação do utilizador às nove fichas e aos quatro fusíveis a trabalhar, em 29/12/2026, com a `.provas/Prova resistências, potenciómetros e fusíveis.toml`.
- [x] **C4. Instrumentos e sinalização** no relógio da simulação. Entra também o multímetro (com capacímetro), e a energia em Wh no wattímetro. Regras na [decisão 44](decisoes/44-aparelhos-de-medida.md).
  - [x] Na bancada, C36 a C48 em [`instrumentos.rs`](../crates/rustsimu-core/tests/simulacao/instrumentos.rs), em 29/12/2026.
  - [x] Desenhos aprovados em 30/12/2026, em [`revisao-lote-c.html`](Estilo-Valvulas-SVG/revisao-lote-c.html).
  - [x] Na folha, com ajustes, avarias, janelas e provas, em [`aparelhos.rs`](../crates/rustsimu-core/tests/pecas/aparelhos.rs), [`multimetro.rs`](../crates/rustsimu-core/tests/pecas/multimetro.rs), [`osciloscopio.rs`](../crates/rustsimu-core/tests/pecas/osciloscopio.rs), [`lampadas.rs`](../crates/rustsimu-core/tests/pecas/lampadas.rs) e [`janela.rs`](../crates/rustsimu-core/tests/pecas/janela.rs), em 30/12/2026.
  - [x] Aprovação do utilizador às 15 fichas e ao multímetro (RS1084) a trabalhar, em 30/12/2026, com a `.provas/Prova aparelhos de medida e sinalização.toml`.
- [x] **C5. Fecho:** catálogo e provas por ID, importação de `.ct`, regressões e fluidez. Lote fechado em 30/12/2026, com as 71 fichas e as 20 peças próprias aprovadas.
  - [x] FS408 a FS411 vêm de um `.ct` (C60), em 30/12/2026: `pol1` e `pol2` são as referências de tensão, e o `Generator` é o gerador de um ou de dois bornes. Provas em [`fontes_do_ct.rs`](../crates/rustsimu-core/tests/pecas/fontes_do_ct.rs). Os pontos de um perfil desenhado à mão não se importam, e o relatório di-lo.
  - [x] As doze peças próprias que faltavam (RS3003, RS3005, RS3007, RS3011, RS3013, RS3017, RS3018 e RS5005 a RS5009), em [`rede_propria.rs`](../crates/rustsimu-core/tests/pecas/rede_propria.rs) e [`fusiveis.rs`](../crates/rustsimu-core/tests/pecas/fusiveis.rs), com a `.provas/Prova alimentações, ponte e seccionadores.toml`.
  - [x] O desenho do cartucho fundido (RS5005 a RS5009), aprovado e no programa em 30/12/2026: o seccionador fica fechado, e só o polo fundido aparece a vermelho, com o elo aberto. Prova em [`estado_protecao.rs`](../crates/rustsimu-core/tests/simbolos/estado_protecao.rs).
  - [x] Regressões (C61): os sinais das 18 folhas de fontes, em três formatos e a três ritmos, em [`fontes.rs`](../crates/rustsimu-core/tests/pecas/fontes.rs). Os projetos só elétricos dão os mesmos estados da 0.0.3.
  - [x] Fluidez (C62), em 30/12/2026, com a LE01 e um osciloscópio, 3 × 60 s: imagens com p95 de 17,6 ms e p99 de 22,5 ms, comandos com p95 de 43 ms, e 0,999 s simulados por segundo, no pior dos três. Mede-se com `examples/fluidez.py`; ver a [decisão 45](decisoes/45-um-segundo-dura-um-segundo.md).
  - [x] Exemplo da família: Fonte de 24 V com Filtro.
  - [x] Aprovação do utilizador às doze peças e às quatro fichas a trabalhar, em 30/12/2026.

**Revisão do que já estava feito** (29/12/2026). Há uma [bancada](../crates/rustsimu-core/tests/simulacao/valores.rs) que resolve redes com fontes, resistências, bobinas, condensadores e díodos simples. Conferida com as contas dos critérios:

- [x] Certas: ponte de Wheatstone, carga RC e RL, retificação completa, neutro interrompido e ponte trifásica (C04, C12, C14, C26, C52 e C55).
- [x] O programa não usava esta conta: na folha, uma lâmpada com 1 MΩ em série acendia. Desde a C2, a folha usa a conta de `sim/solver/grid`, também nos transitórios.
- [x] Na folha, −24 V para 0 V e 24 V para 5 V não acendiam uma lâmpada, 1 V acendia-a, e 5 V com 12 V no mesmo nó não davam aviso.
- [x] Duas fontes ou baterias em série davam curto-circuito, porque o «−» de cada uma ficava preso a 0 V (C56).
- [x] O rendimento da FS265 e a resistência alterada da FS271 não mudavam nada na folha.
- [x] Um PWM mais rápido do que o passo da simulação lia-se sempre ligado. A partir de 10 Hz, conta pelo valor eficaz.
- [x] A ressonância saía com 38,6% de erro a 100 passos por período (C17). Com o método novo fica abaixo de 0,5%.
- [x] A LE01 não aguentava ser amostrada a 5000 vezes por segundo. Já não é preciso: só se segue no tempo a malha que o pede, e a matriz fica guardada. A prova de fluidez completa (C62) está feita na C5.
- Ficam para o [lote D](#7-lote-d-máquinas-comando-e-proteção) dois limites: os motores, os detetores e a eletrónica de potência ainda não gastam corrente, e a corrente não passa de uma folha para outra (a tensão já passa).

- [x] [**Fontes e ligações** (23)](Estilo-Valvulas-SVG/revisao-lote-c.html#fontes), 21 desenhos aprovados. O condutor e a derivação (FS414 e FS415) já se fazem na folha. O utilizador aprovou o funcionamento nas 18 folhas da [prova](../crates/rustsimu-core/tests/pecas/fontes.rs) em 28/12/2026. As quatro fichas que precisavam da integração com `.ct` fizeram-se na C5, e foram aprovadas em 30/12/2026.
  - Para repetir a prova, correr `cargo test -p rustsimu-core --test pecas fontes:: -- --include-ignored` e abrir com `cargo run -- ".provas/Prova fontes elétricas.toml"`. Com F5, comparar a lâmpada das duas primeiras folhas e comandar X1 na terceira.
- [x] [**Passivos** (13)](Estilo-Valvulas-SVG/revisao-lote-c.html#passivos): os 13 na biblioteca, provados e aprovados a trabalhar em 29/12/2026.
- [x] [**Semicondutores** (20)](Estilo-Valvulas-SVG/revisao-lote-c.html#semicondutores): as 20 na biblioteca, provadas e aprovadas a trabalhar em 29/12/2026.
- [x] [**Medida e sinalização** (15)](Estilo-Valvulas-SVG/revisao-lote-c.html#medicao), provadas e aprovadas a trabalhar em 30/12/2026: voltímetro, amperímetro, ohmímetro, wattímetros, osciloscópio, lâmpadas, cronómetro.
- [x] As 20 [peças próprias sem ficha](Estilo-Valvulas-SVG/revisao-lote-c.html#proprias), provadas e aprovadas a trabalhar em 30/12/2026.

**Pronto quando:** as propriedades das peças alimentarem a rede em contínua, alternada e trifásico, as provas dos critérios passarem, as 71 fichas e as 20 peças próprias estiverem provadas, FS408 a FS411 vierem de um `.ct`, os projetos de hoje derem os mesmos estados, e a LE01 cumprir o orçamento de fluidez (C62).

### 7. Lote D: máquinas de contínua e universais

Fechado em 30/12/2026 com o que está provado; o resto está na [0.0.x](#lote-d-o-que-falta). Os [critérios de aceitação](Estilo-Valvulas-SVG/Lote-D-criterios.md) (80 provas, D01 a D80, na [mesma lista em página](Estilo-Valvulas-SVG/Lote-D-revisao.html)) são do utilizador e mandam neste lote, por esta ordem: D1 veio e corrente contínua, D2 corrente alternada, D3 comando e proteção, D4 acionamentos e automóvel, D5 fecho. O [comparador](Estilo-Valvulas-SVG/revisao-lote-d.html) foi [revisto](Estilo-Valvulas-SVG/Lote-D-revisao-dos-desenhos.md): 116 desenhos já estão no programa e 63 são novos ou mudados. Os desenhos das 24 máquinas foram aprovados em 30/12/2026; nas outras famílias faltam quatro pontos.

- [x] **Base:** eixo com velocidade, binário, inércia e carga, e ligação mecânica entre eixos. O cálculo está feito na bancada em 30/12/2026, com D01 a D20 e D75 a passar ([decisão 46](decisoes/46-veio-na-mesma-conta.md)). As máquinas de alternada também, com D21 a D30 e a comparação com o Modelica ([decisão 47](decisoes/47-campo-girante-em-dois-eixos.md)). O comando e a proteção também, com D31 a D50 ([decisão 48](decisoes/48-comando-e-protecao-no-tempo.md)). Os acionamentos e o automóvel também, com D51 a D70 ([decisão 49](decisoes/49-acionamentos-e-automovel.md)). O fecho também, com D71 a D78 ([decisão 50](decisoes/50-tudo-na-mesma-conta.md)). Das 179 peças, 116 têm o cálculo de base completo, 34 em parte e 29 por fazer, como diz a [tabela](Component-Library-RustSimu/Provas-Lote-D.csv). Está na bancada; nenhuma peça da folha o usa ainda, a não ser as máquinas abaixo.
- [x] **Máquinas de contínua e universais** (9 fichas: FS344 a FS350, FS417 e FS584): motores de ímanes, de campo separado, em derivação, em série e universais, a bancada de ensaio e a ligação de eixos. Provadas (`tests/pecas/maquinas.rs`) e aprovadas a trabalhar em 30/12/2026. Regras na [decisão 51](decisoes/51-o-veio-na-folha.md); exemplo em `Projetos/Arranque Livre e Rotor Bloqueado.toml`.
- [x] O botão NA (FS460), na parte 2.

**Pronto:** um motor arranca com a corrente e o tempo que a conta dá, e a carga no eixo muda a rotação e a corrente. As outras peças do lote D continuam com as regras que já tinham, com a tensão do lote C a decidir se trabalham.

### 8. Lote E: sinais analógicos, controlo e proporcionais

Lote fechado em 30/12/2026, com as 59 fichas aprovadas.

Os [critérios de aceitação](Estilo-Valvulas-SVG/Lote-E-criterios.md) (80 provas, E01 a E80, na [mesma lista em página](Estilo-Valvulas-SVG/Lote-E-revisao.html)) são do utilizador. O [comparador](Estilo-Valvulas-SVG/revisao-lote-e.html) está revisto: 42 desenhos com os bornes certos e 17 por corrigir, na [revisão](Estilo-Valvulas-SVG/Lote-E-revisao-dos-desenhos.md). Estão todos aprovados.

- [x] **E1, os sinais** (E01 a E20), na bancada: a TAG, a escala, as saídas em tensão e em corrente e a leitura por períodos ([decisão 53](decisoes/53-uma-medida-traz-a-qualidade.md)). A cópia e a mudança de nome (E06 e E07) estão repetidas na folha, com os sensores.
- [x] **E2, os blocos** (E21 a E40, e as duas vistas da E09), na bancada: soma, ganho, integrador, atrasos, comparador, PID e estado, os mesmos em circuito e em diagrama ([decisão 54](decisoes/54-um-bloco-duas-vistas.md)).
- [x] **E3, o carretel e as passagens** (E41 a E60), na bancada: a posição intermédia no ar e no óleo, a redutora, a reguladora de caudal e a bomba comandadas, o cartão, o amplificador e os solenoides ([decisão 55](decisoes/55-a-abertura-parcial-entra-na-rede.md)).
- [x] **E4, o cilindro em malha fechada** (E61 a E70): os ensaios passam na bancada ([decisão 56](decisoes/56-a-malha-fechada-do-cilindro.md)) e na folha, em ar e em óleo ([decisão 61](decisoes/61-uma-malha-na-folha.md)). Os projetos «Posição pneumática com carga» e «Posição hidráulica com carga» estão nos exemplos, vistos pelo utilizador em 30/12/2026.
- [x] **E5, falhas e integração** (E71 a E80): a E71 a E77 passam na bancada ([decisão 57](decisoes/57-o-que-nao-muda-o-resultado.md)). Na folha, cada uma das 59 fichas tem a prova dela (E78), os projetos de antes dão os mesmos estados (E79), e oito malhas correm em tempo real dentro dos limites (E80) ([decisão 61](decisoes/61-uma-malha-na-folha.md)).

As peças:

- [x] **Sensores** (20), nas duas partes: pressão, caudal e posição. Desenhos aprovados e peças provadas em 30/12/2026 (`tests/pecas/sensores.rs` e `ligacao_sensores.rs`), com a E06 e a E07 repetidas na folha, e aprovadas a trabalhar no mesmo dia. Regras na [decisão 58](decisoes/58-a-peca-que-mede-da-o-nome.md). Os analógicos já vêm de um `.ct`; `PressureSwitchE` ainda não.
- [x] **Blocos de controlo** (18), em circuito e em diagrama, e **controladores** (3): comparador, PID e de estado. Desenhos aprovados e peças provadas em 30/12/2026 (`tests/pecas/controle.rs` e `ligacao_controle.rs`), e aprovadas a trabalhar no mesmo dia. Regras na [decisão 59](decisoes/59-os-blocos-na-folha.md). As três placas já vêm de um `.ct`.
- [x] **Proporcionais** (18): válvulas, reguladores, bomba, solenoides, amplificadores e cartão de valor pedido. Desenhos aprovados e peças provadas em 30/12/2026 (`tests/pecas/proporcionais.rs`, `proporcionais_ar.rs`, `proporcionais_oleo.rs` e `ligacao_proporcionais.rs`), aprovadas a trabalhar no mesmo dia. Regras na [decisão 60](decisoes/60-os-proporcionais-na-folha.md). `VSolProp` e `PropValve` já vêm de um `.ct`.

**Pronto quando:** um cilindro seguir a posição pedida, com o PID a corrigir uma mudança de carga.

### 9. Do lote I: imagem, régua e ferramentas da folha

Desenhos aprovados e ferramentas provadas em 31/12/2026, na [decisão 62](decisoes/62-as-ferramentas-da-folha.md). Aprovadas a trabalhar no mesmo dia, o que fechou as 415 peças de então.

- [x] **Imagem na folha** e **régua de distâncias** do cilindro, com os sensores no sítio (`tests/pecas/ferramentas.rs` e `regua.rs`). As réguas dos exemplos `.ct` entram todas.
- [x] **Ferramentas da folha** (5): texto, retângulo, elipse, indicador de estado e lista de peças (`tests/pecas/ferramentas.rs` e `indicador.rs`). As 75 listas dos exemplos `.ct` entram.

**Pronto quando:** as sete fichas estiverem provadas, a régua, o texto e a lista vierem de um `.ct`, e a régua puser cada sensor onde o cilindro o atua. O retângulo, a elipse, a imagem e o indicador de estado provam-se só dentro do programa (guardar, reabrir e exportar), porque nenhum exemplo `.ct` os tem.

### 10. Fecho e publicação

- [x] A lista sem nenhuma peça da 0.0.4A por provar, e os 183 exemplos `.ct` ao alcance completos e a simular. Em 31/12/2026 aprovou-se a última das 416, e cada exemplo correu com os comandos acionados: todos respondem (`os_exemplos_completos_trabalham`, em `tests/ficheiros/fluidsim/exemplos.rs`).
- [x] Projetos das versões anteriores abertos e simulados sem perdas. Em 31/12/2026, os 216 ficheiros que vinham com a 0.0.1, 0.0.1A, 0.0.1B, 0.0.2 e 0.0.3 têm as mesmas ligações e a mesma simulação que nas versões 0.0.2 e 0.0.3. A única diferença é o ritmo dos cilindros de ar no Ciclo Eletropneumático ([decisão 27](decisoes/27-ar-em-volumes.md)).
- [ ] Medir a fluidez no computador, no tablet, no telemóvel e no navegador, com o projeto mais pesado. No computador está medida em 31/12/2026: a LE01 e as oito malhas cumprem. No navegador, no mesmo computador e no mesmo dia, a LE01 e um projeto com uma malha cumprem; oito malhas andam a 0,44 do tempo, sem bloquear a página. No tablet, a aplicação anda a tempo com 79 a 105 imagens por segundo; a página, depois de se refazer só o que muda ([decisão 63](decisoes/63-fazer-so-o-que-muda.md)), também anda a tempo, com 70 imagens num projeto leve e 30 a 39 na LE01 e com uma malha ([decisão 61](decisoes/61-uma-malha-na-folha.md)). Falta o telemóvel, que por decisão de 31/12/2026 se mede depois de publicar.
- [ ] Experimentar a página num telemóvel verdadeiro e em Firefox, Chrome, Edge e Safari. Fica para depois da publicação.
- [ ] Publicar a página no GitHub Pages, só com uma versão, e sem a LE01. O `release.yml` já o faz, e o «Source» do Pages está em «GitHub Actions» desde 31/12/2026; falta a primeira publicação, com a versão.
- [x] Os quatro README com a versão do navegador, imagens novas e o CHANGELOG.

## 0.0.x: o que ficou para depois da 0.0.4A

São 292 peças, marcadas `0.0.x` na [lista](Component-Library-RustSimu/Lista.md). As regras são as mesmas da 0.0.4A. A ordem e o número de cada versão decidem-se quando a 0.0.4A sair.

### Lote D: o que falta

Valem os mesmos [critérios](Estilo-Valvulas-SVG/Lote-D-criterios.md) e o [comparador](Estilo-Valvulas-SVG/revisao-lote-d.html). O cálculo já está na bancada, e o que falta nele, peça a peça, está na [tabela](Component-Library-RustSimu/Provas-Lote-D.csv).

- [ ] **Levar o cálculo à folha:** cada motor, detetor e peça de potência gasta a sua corrente na conta, e a corrente passa de uma folha para outra. É aí que D79 e D80 se fecham.
- [ ] **Máquinas** (15): indução, monofásicas, síncronas, alternador, motor de arranque e limpa-vidros. Os desenhos estão aprovados desde 30/12/2026.
- [ ] **Comando, relés e proteção** (65): curvas de disparo, relé de segurança, tensão de atração e de queda, limitador de arranque, contactos `reed`.
- [ ] **Automóvel** (13): comutadores de ignição, de luzes e de limpa-vidros, interruptores térmicos, comando por impulsos, sensores do motor.
- [ ] As 77 peças nossas sem ficha: variadores, arrancadores, motores de passo, relés de estado sólido, supervisores.

**Pronto quando:** a proteção disparar na sua curva, com as 80 provas dos critérios passadas.

### Lote F: digital

- [ ] **Base:** fio digital próprio, cálculo por passos com memória, e entradas soltas com regra escrita. Hoje os fios digitais de um `.ct` chegam como tubos de ar.
- [ ] **Com sinais elétricos** (34): portas, disparo de Schmitt, 18 memórias e monoestáveis, comutador hexadecimal, mostrador, somadores, contador, registos.
- [ ] **Com fio digital** (30): entradas e saídas, portas, temporizadores, contadores, e o módulo lógico com o circuito numa folha própria.
- [ ] As peças lógicas dos projetos antigos voltam a funcionar.

**Pronto quando:** cada peça bater com a tabela de verdade ou o diagrama de tempos completo.

### Lote G: GRAFCET

- [ ] **Base:** etapas, transições e ações pela IEC 60848, e um leitor de condições com variáveis, tempos e flancos, que explica os erros de escrita.
- [ ] As 9 fichas: etapa, transição, ação, sincronização, GRAFCET parcial, os três controladores (8, 16 e 32 entradas e saídas) e a ligação ao circuito.

**Pronto quando:** os 29 exemplos com GRAFCET correrem a sequência toda.

### Lote H: variantes ANSI/NEMA

- [ ] Uma terceira biblioteca de símbolos do programa, com as 42 fichas. A peça é a mesma e simula da mesma maneira; o símbolo troca-se numa peça ou no projeto inteiro.

**Pronto quando:** um projeto passar de IEC para ANSI/NEMA e voltar, com os fios presos e o mesmo resultado.

### Lote I: diagramas e ligações ao exterior

- [ ] **Diagrama de estados e diagrama funcional:** o que cada peça fez ao longo da simulação, no ecrã e no PDF.
- [ ] **Ligações ao exterior** (6): entradas e saídas digitais e analógicas, conector e canais universais. **Por decidir:** a forma de comunicar. Proposta: Modbus TCP, que os autómatos correntes entendem. Uma página não pode abrir essa ligação; no navegador, estas peças dizem-no em vez de fingirem.

**Pronto quando:** um sinal ir a um programa de ensaio e voltar, e a falta de ligação se ver na folha.

### Exemplos `.ct`

- [ ] Os 92 que têm peças digitais ou GRAFCET, até aos 275 completos.

## Fica para depois

Pontos que sobraram da 0.0.3 e não são precisos para a 0.0.4A:

- Um bloco pronto com várias folhas.
- A tabela de peças que não caiba numa folha continuar na seguinte.
- Trocar os desenhos de ar e óleo por símbolos do utilizador.
- Abrir o `.xlsx` no Excel e no LibreOffice. Só foi conferido no GridCraft.

Peças elétricas para uma versão 0.0.x a seguir à 0.0.4A ([decisão 41](decisoes/41-semicondutores-por-curvas.md)):

- Fontes dependentes, condensador variável, extensómetro e transformador com tomada central.
- Darlington, fototransístor e regulador linear.
- Frequencímetro, medidor LCR e traçador de curvas.

## Caixa de ideias

Uma linha por ideia: data, o que é, link ou ficheiro, e o que interessa (com o minuto, se for vídeo).

| Data | Ideia | Link ou ficheiro | O que interessa |
|---|---|---|---|
| 25/12/2026 | **Modo de avarias** | [Plano de higienização](Plano-Higienizacao.md#ideias) | O professor esconde uma avaria e o aluno procura-a na simulação, com multímetro e manómetro. As falhas e os aparelhos de medida da 0.0.4 deixam quase tudo pronto |
| 26/12/2026 | **Primeira abertura no Android** | Visto no telefone | Depois de instalar, o ecrã fica cerca de 4 s preto enquanto os símbolos são copiados. Nas outras vezes abre em 2 s |

O diagrama de tempos e as peças em falta dos `.ct`, que estavam aqui, passaram para a 0.0.4A e a 0.0.x.
