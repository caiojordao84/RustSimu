# Fichas técnicas para especificação

[Voltar ao plano](README.md)

A cobertura considera só a [biblioteca própria](RustSimu.md). “Falta” indica que a ficha continua sem peça própria. Uma classe de importação, um desenho de terceiros ou um identificador legado não preenche essa lacuna. Todas entram na 0.0.4: o [plano](README.md) diz a ordem e o que cada uma tem de cumprir.

As faixas, opções, valores iniciais e modelos de falha pertencem à [biblioteca de referência](https://www.art-systems.de/www/site/en/fluidsim/components.html). A função e os próximos passos são uma síntese em português. Use os links de cada ficha para comparar o símbolo e a foto, quando disponível.

O ponto decimal, as unidades e os valores publicados foram mantidos. Um traço indica campo sem valor. Para tabelas repetidas, o número do bloco conserva a ordem da ficha. Os ajustes de falha são independentes da operação normal. Nas descrições, NA corresponde a normalmente aberto, NF a normalmente fechado e LS a sensoriamento de carga.

## Áreas

- [Pneumática](#f-p1_1_1)
- [Hidráulica](#f-p2_1_1)
- [Eletrotécnica e eletrônica](#f-p3_1_1)
- [Digital com sinais elétricos](#f-p3_1_2)
- [Comandos elétricos IEC](#f-p4_1_1)
- [Comandos ANSI/NEMA](#f-p4_1_2)
- [Tecnologia digital](#f-p4_1_3)
- [GRAFCET](#f-p4_1_4)
- [Recursos diversos](#f-p4_1_5)

<a id="f-p1_1_1"></a>
## Pneumática

[Voltar ao plano](README.md)

<a id="f-p1_1_1_1"></a>
### Alimentação e tratamento

**Ensaio sugerido**  
Interromper o ar a montante. O tratamento em série deve parar de abastecer a carga, respeitando o volume que já está pressurizado.

<a id="FS001"></a>
#### FS001 · Compressed air supply

**Direto** · Alimentar a rede com ar sob pressão e limitar vazão. Conferir a resposta sob carga.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PPE1` Fonte de ar comprimido

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_1.html) · `Pneu.Supply.AirSupply` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de trabalho | -0.1 ... 2 MPa | 0.6 |
| Vazão máxima | 0 ... 5000 l/min | 1000 |
| Volume | 0.001 ... 1000 l | 0.1 |

<a id="FS002"></a>
#### FS002 · Compressor

**Falta** · Comprimir ar e parar no limite de pressão. PPE1 fornece ar pronto. Falta o compressor com ciclo de operação próprio.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Fonte de ar comprimido. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_2.html) · `Pneu.Supply.Compressor01` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de trabalho | 0 ... 2 MPa | 0.6 |
| Vazão máxima | 0 ... 5000 l/min | 1000 |
| Volume | 0.001 ... 1000 l | 0.1 |

<a id="FS003"></a>
#### FS003 · Variable compressor

**Falta** · Comprimir ar com vazão regulável durante a operação. É uma variante da mesma família de FS002.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_3.html) · `Pneu.Supply.Compressor02` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de trabalho | 0 ... 2 MPa | 0.6 |
| Vazão máxima | 0 ... 5000 l/min | 1000 |
| Volume | 0.001 ... 1000 l | 0.1 |

<a id="FS004"></a>
#### FS004 · Air service unit, simplified representation

**Parcial** · Filtra e regula em série. Corrigir a passagem do modelo simples importado.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct PPE2.

**Base própria parcial** · `PRV` Unidade de conservação

**Compatibilidade .ct** · `PPE2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_4.html) · `Pneu.Supply.AirServiceUnit01` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 750 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS005"></a>
#### FS005 · Air service unit

**Parcial** · Separa condensado e regula a jusante. Condicionar a saída à alimentação.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PRV` Unidade de conservação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_5.html) · `Pneu.Supply.AirServiceUnit02` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 750 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS006"></a>
#### FS006 · Start-up valve with filter control valve

**Falta** · Enche a rede gradualmente com filtro e regulador. Modelar a rampa e a descarga.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_6.html) · `Pneu.Supply.StartupValve` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 110 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 500 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS007"></a>
#### FS007 · Manifold

**Configurável** · Distribui ar em várias saídas do mesmo nó. Compor derivações.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_7.html) · `Pneu.Supply.ManifoldC8` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS008"></a>
#### FS008 · Air pressure reservoir

**Falta** · Armazenar ar com pressão inicial configurável. Dimensionar carga e descarga pelo volume.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct AccPneu2.

**Compatibilidade .ct** · `AccPneu2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_8.html) · `Pneu.Supply.Accumulator1` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.001 ... 1000 l | 0.4 |
| Pressão de pré-carga | 0 ... 2 MPa | 0 |

<a id="FS009"></a>
#### FS009 · Air pressure reservoir

**Falta** · Reservar ar com volume definido. Conferir se basta uma configuração da versão própria de FS008.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct AccPneu2.

**Compatibilidade .ct** · `AccPneu2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_9.html) · `Pneu.Supply.Accumulator2` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.001 ... 1000 l | 0.4 |

<a id="FS010"></a>
#### FS010 · Air filter

**Falta** · Retém partículas. Simular a perda de carga e a obstrução.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_10.html) · `Pneu.Supply.AirFilter` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS011"></a>
#### FS011 · Manual drain filter

**Falta** · Filtra e acumula condensado para dreno manual.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_11.html) · `Pneu.Supply.AirFilterManualDrain` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS012"></a>
#### FS012 · Automatic drain filter

**Falta** · Filtra e esvazia automaticamente o separador de água.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_12.html) · `Pneu.Supply.AirFilterAutomaticDrain` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

**Falhas para ensaiar**

- Obstrução com vazão residual

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 10 |

<a id="FS013"></a>
#### FS013 · Manual drain

**Falta** · Esvazia o condensado por intervenção do operador.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_13.html) · `Pneu.Supply.DrainManual` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

<a id="FS014"></a>
#### FS014 · Automatic drain

**Falta** · Descarrega o condensado ao atingir o nível de atuação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_14.html) · `Pneu.Supply.DrainAutomatic` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

<a id="FS015"></a>
#### FS015 · Lubricator

**Falta** · Adiciona névoa de óleo à linha.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_15.html) · `Pneu.Supply.Lubricator` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

<a id="FS016"></a>
#### FS016 · Cooler

**Falta** · Retira calor do ar comprimido.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_16.html) · `Pneu.Supply.Cooler` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

<a id="FS017"></a>
#### FS017 · Air Dryer

**Falta** · Reduz a umidade do ar antes da distribuição.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_17.html) · `Pneu.Supply.AirDryer` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1000 |

<a id="FS018"></a>
#### FS018 · Connection (pneumatic)

**Ferramenta** · Ponto de encaixe do tubo em uma via de ar.

**O que falta fazer** · Lote A. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Terminal da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_18.html) · `Pneu.Connection` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS019"></a>
#### FS019 · Line (pneumatic)

**Ferramenta** · Conduzir ar entre nós. Conferir separadamente as perdas distribuídas.

**O que falta fazer** · Lote A. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Tubo de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_19.html) · `Pneu.Line` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS020"></a>
#### FS020 · Pneumatic T-connection

**Ferramenta** · Une ramais pneumáticos no mesmo nó.

**O que falta fazer** · Lote A. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_1_20.html) · `Pneu.Interface.MultiPin` · [Ensaio da família](#f-p1_1_1_1) · [Matriz](Lista.md#p1_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p1_1_1_2"></a>
### Direcionais configuráveis

**Ensaio sugerido**  
Conferir os caminhos de cada casa, a posição inicial, a prioridade em comando simultâneo e o retorno após retirar o piloto.

<a id="FS021"></a>
#### FS021 · 2/n Way Valve

**Configurável** · 2 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar. Corrigir primeiro o que a importação perde.

**Configuração ou ferramenta** · Direcional configurável de ar

**Compatibilidade .ct** · `WV_2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_1.html) · `Pneu.DirectionalValve.TwoPins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS022"></a>
#### FS022 · 3/n Way Valve

**Configurável** · 3 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_2.html) · `Pneu.DirectionalValve.ThreePins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS023"></a>
#### FS023 · 4/n Way Valve

**Configurável** · 4 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar. Corrigir primeiro o que a importação perde.

**Configuração ou ferramenta** · Direcional configurável de ar

**Compatibilidade .ct** · `WV_4`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_3.html) · `Pneu.DirectionalValve.FourPins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS024"></a>
#### FS024 · 5/n Way Valve

**Configurável** · 5 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_4.html) · `Pneu.DirectionalValve.FivePins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS025"></a>
#### FS025 · 6/n-way directional valve

**Configurável** · 6 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_5.html) · `Pneu.DirectionalValve.SixPins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS026"></a>
#### FS026 · 8/n-way directional valve

**Configurável** · 8 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_2_6.html) · `Pneu.DirectionalValve.EightPins` · [Ensaio da família](#f-p1_1_1_2) · [Matriz](Lista.md#p1_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="f-p1_1_1_3"></a>
### Direcionais mecânicas

**Ensaio sugerido**  
Acionar a came nos dois sentidos. Conferir rolete, retorno livre, NF e NA com pressão na via 1.

<a id="FS027"></a>
#### FS027 · 3/2-way roller lever valve, normally closed

**Direto** · A came toca o rolete e libera ar. Ao soltar, a saída descarrega.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWM3` Válvula 3/2 rolete · `PSG1` Fim de curso pneumático 3/2

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_1.html) · `Pneu.DirectionalValve.ThreePins_amechl2_extl1_pltl_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS028"></a>
#### FS028 · 3/2-way roller lever valve, normally open

**Configurável** · Escolher rolete, repouso 1–2 e acionamento 2–3.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_2.html) · `Pneu.DirectionalValve.ThreePins_amechl2_extl1_pltl_b3_2_con3_b3_1_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS029"></a>
#### FS029 · 3/2-way idle return roller valve, normally closed

**Configurável** · Acionar em um sentido e deixar o rolete escapar no retorno. Ensaiar a direção.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_3.html) · `Pneu.DirectionalValve.ThreePins_amechl3_extl1_pltl_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS030"></a>
#### FS030 · Pressurizing valve

**Configurável** · Usar apalpador para pressurizar a saída quando a came tocar.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar. Corrigir primeiro o que a importação perde.

**Configuração ou ferramenta** · Direcional configurável de ar

**Compatibilidade .ct** · `PVWM_DXF`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_4.html) · `Pneu.DirectionalValve.ThreePins_amechl1_b3_8_con3_b3_9_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS031"></a>
#### FS031 · Pneumatic proximity switch, solenoid operated

**Parcial** · Comutar pneumaticamente por campo magnético. Falta integrar essa detecção à 3/2.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PSG1` Fim de curso pneumático 3/2 · `10504` Cilindro Magnético (Para Sensores Reed)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_5.html) · `Pneu.DirectionalValve.ThreePins_amechl5_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS032"></a>
#### FS032 · 3/2-way valve with pushbutton, normally closed

**Direto** · Botão pressionado alimenta 2. A mola restabelece o escape.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWM1` Válvula 3/2 botão (repouso fechada)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_6.html) · `Pneu.DirectionalValve.ThreePins_amanl1_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS033"></a>
#### FS033 · 3/2-way valve with pushbutton, normally open

**Configurável** · Inverter o repouso da 3/2 de botão. Em repouso 1–2, pressionada 2–3.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_7.html) · `Pneu.DirectionalValve.ThreePins_amanl1_b3_2_con3_b3_1_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS034"></a>
#### FS034 · 3/2-way valve with selection switch or striking button

**Configurável** · Selecionar comando manual com retenção ou cogumelo e conferir o rearme.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_8.html) · `Pneu.DirectionalValve.ThreePins_amanl2_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS035"></a>
#### FS035 · 5/2-way valve, with selection switch

**Direto** · Mantém a direção escolhida e alterna alimentação e escapes do cilindro.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWM8` Válvula 5/2 seletor

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_3_9.html) · `Pneu.DirectionalValve.FivePins_amanl2_b5_2_con5_b5_4_sprb` · [Ensaio da família](#f-p1_1_1_3) · [Matriz](Lista.md#p1_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="f-p1_1_1_4"></a>
### Direcionais com solenoide

**Ensaio sugerido**  
Alimentar somente a bobina e depois a via 1. Conferir comutação, descarga, retenção ou retorno conforme a válvula.

<a id="FS036"></a>
#### FS036 · 3/2-way solenoid valve, normally closed

**Direto** · Energizar para alimentar 2. Sem sinal, a mola liga 2 ao escape.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWE1` Válvula 3/2 solenóide

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_1.html) · `Pneu.DirectionalValve.ThreePins_amanl1_extl1_aeml_pltl_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS037"></a>
#### FS037 · 3/2-way solenoid valve, normally open

**Configurável** · Usar solenoide com mola e posição inicial 1–2.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_2.html) · `Pneu.DirectionalValve.ThreePins_amanl1_extl1_aeml_pltl_b3_2_con3_b3_1_sprb` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS038"></a>
#### FS038 · 5/2-way solenoid valve

**Direto** · Alterna a alimentação entre os dois ramais. A mola retorna ao desligar.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWE4` Válvula 5/2 solenóide

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_3.html) · `Pneu.DirectionalValve.FivePins_amanl1_extl1_aeml_pltl_b5_2_con5_b5_4_sprb` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS039"></a>
#### FS039 · 5/2-way solenoid impulse valve

**Direto** · Um pulso em cada lado seleciona e mantém a última posição.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWE3` Válvula 5/2 solenóide impulso

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_4.html) · `Pneu.DirectionalValve.FivePins_amanl1_extl1_aeml_pltl_b5_2_con5_b5_4_amanr1_extr1_aemr_pltr` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS040"></a>
#### FS040 · 5/3-way solenoid valve, mid-position closed

**Direto** · Alterna os sentidos por solenoides e bloqueia as vias no centro.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWE5` Válvula 5/3 solenoide, centro fechado

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_5.html) · `Pneu.DirectionalValve.FivePins_amanl1_extl1_aeml_pltl_spls_b5_2_con5_b5_1_b5_4_amanr1_extr1_aemr_pltr_sprs` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS041"></a>
#### FS041 · Festo solenoid valve for valve terminal VTSA

**Parcial** · Validar o carretel e as interfaces da ilha VTSA específica.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PVWE5` Válvula 5/3 solenoide, centro fechado

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_4_6.html) · `Pneu.DirectionalValveNC.SolenoidValve_VSVA_573202` · [Ensaio da família](#f-p1_1_1_4) · [Matriz](Lista.md#p1_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.012 |
| Tempo de retorno | 1e-4 ... 10 s | 0.038 |

<a id="f-p1_1_1_5"></a>
### Direcionais pneumáticas

**Ensaio sugerido**  
Aplicar pulsos separados e simultâneos nos pilotos. Medir a posição mantida após remover os comandos.

<a id="FS042"></a>
#### FS042 · 3/2-way valve, pneumatically operated, normally closed

**Direto** · Piloto pneumático abre a passagem. A mola descarrega a saída no retorno.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWP1` Válvula 3/2 piloto

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_1.html) · `Pneu.DirectionalValve.ThreePins_apneul_b3_6_con3_b3_7_sprb` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS043"></a>
#### FS043 · 3/2-way valve, pneumatically operated, normally open

**Configurável** · Usar piloto para interromper a alimentação e descarregar 2.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_2.html) · `Pneu.DirectionalValve.ThreePins_apneul_b3_7_con3_b3_6_sprb` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Fuga entre as vias 1 e 3

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0 ... 5000 l/min | 1000 |

<a id="FS044"></a>
#### FS044 · 5/2-way valve, pneumatically operated

**Direto** · O sinal pneumático inverte o sentido. A mola restaura o repouso.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWP3` Válvula 5/2 piloto

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_3.html) · `Pneu.DirectionalValve.FivePins_apneul_b5_3_con5_b5_5_sprb` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS045"></a>
#### FS045 · 5/2-way impulse valve, pneumatically operated

**Direto** · Dois pilotos selecionam a direção com memória após o pulso.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVWP4` Válvula 5/2 piloto impulso

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_4.html) · `Pneu.DirectionalValve.FivePins_apneul_b5_3_con5_b5_5_apneur` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS046"></a>
#### FS046 · 5/3-way pneumatic valve, mid-position closed

**Configurável** · Usar dois pilotos, centragem por molas e centro bloqueado.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de ar

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_5.html) · `Pneu.DirectionalValve.FivePins_apneul_splt_b5_3_con5_b5_1_b5_4_apneur_sprt` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 20 |
| Força mínima | 0.01 ... 100 N | 15 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1.3 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1.3 |
| Mola pneumática à esquerda | 0.01 ... 100 cm2 | 0.5 |
| Mola pneumática à direita | 0.01 ... 100 cm2 | 0.5 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Centro pressurizado indevidamente

<a id="FS047"></a>
#### FS047 · Low pressure amplifier unit, 2 compartments

**Falta** · Amplificar sinais pneumáticos fracos em dois canais de comando.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_5_6.html) · `Pneu.ValveGroup.LowPressureAmplifier` · [Ensaio da família](#f-p1_1_1_5) · [Matriz](Lista.md#p1_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |

<a id="f-p1_1_1_6"></a>
### Vazão e bloqueio

**Ensaio sugerido**  
Alternar alimentação e contrapressão. Ensaiar ambos os sentidos, fuga e condição de bloqueio. Para E e OU usar 00, 01, 10 e 11.

<a id="FS048"></a>
#### FS048 · Shuttle valve

**Direto** · Levar ar à saída por qualquer entrada, isolando o outro ramal.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVS1` Válvula de alternância (OU)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_1.html) · `Pneu.ShutoffValve.ShuttleValve` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 500 |

<a id="FS049"></a>
#### FS049 · Quick exhaust valve

**Direto** · Alimentar o cilindro e descarregá-lo localmente quando faltar pressão na entrada.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVS2` Escape rápido

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_2.html) · `Pneu.ShutoffValve.QuickExhaust` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada 1–2 | 0.1 ... 5000 l/min | 300 |
| Vazão nominal normalizada 2–3 | 0.1 ... 5000 l/min | 550 |

<a id="FS050"></a>
#### FS050 · Two pressure valve

**Direto** · Só há saída com pressão nas duas entradas.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PVS3` Válvula de duas pressões (E)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_3.html) · `Pneu.ShutoffValve.TwoPressureValve` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 550 |

<a id="FS051"></a>
#### FS051 · Check valve

**Falta** · Impedir refluxo com duas vias. PVS4 combina estrangulamento e retenção. Falta a retenção pneumática simples.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Estrangulamento com retenção. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_4.html) · `Pneu.ShutoffValve.CheckValve01` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 136 |

<a id="FS052"></a>
#### FS052 · Spring loaded check valve

**Falta** · Vencer a mola para abrir e bloquear o refluxo.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_5.html) · `Pneu.ShutoffValve.CheckValve02` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 2 MPa | 0.1 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 136 |

<a id="FS053"></a>
#### FS053 · Check valve with pilot control

**Falta** · Permitir o fluxo inverso apenas com piloto pressurizado. Prever as duas vias principais e a pilotagem.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct CheckValvePilotOperatedP.

**Compatibilidade .ct** · `CheckValvePilotOperatedP`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_6.html) · `Pneu.ShutoffValve.CheckValvePilotToOpen01` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 108 |

<a id="FS054"></a>
#### FS054 · Spring loaded pilot-operated check valve

**Falta** · Abrir o retorno por piloto com o esforço inicial da mola.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_7.html) · `Pneu.ShutoffValve.CheckValvePilotToOpen02` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 2 MPa | 0.1 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 108 |

<a id="FS055"></a>
#### FS055 · Pilot to close check valve

**Falta** · Fechar a retenção quando o piloto estiver pressurizado.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_8.html) · `Pneu.ShutoffValve.CheckValvePilotToClose01` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 108 |

<a id="FS056"></a>
#### FS056 · Pilot to close spring loaded check valve

**Falta** · Bloquear por piloto levando em conta a pré-carga da mola.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_9.html) · `Pneu.ShutoffValve.CheckValvePilotToClose02` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 2 MPa | 0.1 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 108 |

<a id="FS057"></a>
#### FS057 · Nozzle

**Falta** · Limitar a vazão por bocal fixo. Definir curva de pressão e vazão.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_10.html) · `Pneu.FlowValve.Nozzle01` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="FS058"></a>
#### FS058 · Throttle valve

**Falta** · Estrangular a passagem de ar nos dois sentidos. Preservar a abertura percentual na importação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct DV_P1.

**Compatibilidade .ct** · `DV_P1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_11.html) · `Pneu.FlowValve.NozzleVariable01` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="FS059"></a>
#### FS059 · Orifice

**Falta** · Produzir queda de pressão em orifício de seção fixa.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_12.html) · `Pneu.FlowValve.Nozzle02` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="FS060"></a>
#### FS060 · Variable orifice

**Falta** · Variar a área do orifício durante a operação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_13.html) · `Pneu.FlowValve.NozzleVariable02` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="FS061"></a>
#### FS061 · Throttle check valve

**Direto** · Restringir em um sentido e permitir retorno livre. Conferir LEVEL no .ct.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `PVS4` Estrangulamento com retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_14.html) · `Pneu.FlowValve.ThrottleCheckValve` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 85 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 110 |

**Falhas para ensaiar**

- Retenção travada fechada
- Retenção travada aberta

<a id="FS062"></a>
#### FS062 · Throttle check valve, x2

**Configurável** · Compor duas reguladoras unidirecionais, uma para cada ramal.

**O que falta fazer** · Lote A. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar. Corrigir primeiro o que a importação perde.

**Peças para composição** · `PVS4` Estrangulamento com retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_15.html) · `Pneu.FlowValve.TwoThrottleCheckValves` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 85 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 110 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 85 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 110 |

<a id="FS063"></a>
#### FS063 · Pneumatic counter

**Falta** · Contar pulsos pneumáticos, sinalizar o valor ajustado e aceitar reset.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PAZ1.

**Compatibilidade .ct** · `PAZ1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_16.html) · `Pneu.ShutoffValve.PneumaticCounter` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Contagem | 0 ... 9999 | 3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |

<a id="FS064"></a>
#### FS064 · Pneumatic timer, normally closed

**Parcial** · Retardar a abertura da 3/2 compacta. Verificar tempo ajustável e importação.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `PVG2` Temporizador pneumático NF

**Compatibilidade .ct** · `TimerClosedP`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_17.html) · `Pneu.ShutoffValve.Timer1` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0.1 ... 100 s | 3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 50 |

<a id="FS065"></a>
#### FS065 · Pneumatic timer, normally open

**Parcial** · Retardar o fechamento da 3/2 compacta. Conferir rearme e escala de tempo.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `PVG3` Temporizador pneumático NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_18.html) · `Pneu.ShutoffValve.Timer2` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0.1 ... 100 s | 3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 50 |

<a id="FS066"></a>
#### FS066 · Ring sensor

**Falta** · Detectar por contrapressão quando um objeto obstrui o jato do anel.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_6_19.html) · `Pneu.Sensor.RingSensor` · [Ensaio da família](#f-p1_1_1_6) · [Matriz](Lista.md#p1_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Acionado | 0 ... 1 | 0 |

<a id="f-p1_1_1_7"></a>
### Controle de pressão

**Ensaio sugerido**  
Variar a pressão de entrada abaixo e acima do ajuste. Distinguir fechamento de duas vias e alívio em três vias.

<a id="FS067"></a>
#### FS067 · Pressure reducing valve

**Parcial** · Manter a pressão reduzida entre duas vias sem criar pressão a montante. Corrigir a simulação de PVP1.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PVP1` Válvula reguladora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_1.html) · `Pneu.PressureValve.PressureRegulator2Way01` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS068"></a>
#### FS068 · Variable pressure reducing valve

**Parcial** · Ajustar a referência em operação na versão de duas vias.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PVP1` Válvula reguladora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_2.html) · `Pneu.PressureValve.PressureRegulator2Way02` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS069"></a>
#### FS069 · Pressure control valve with manometer

**Parcial** · Regular a saída e indicar a pressão efetiva no manômetro. Corrigir a simulação de PVP1.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct 152841.

**Base própria parcial** · `PVP1` Válvula reguladora de pressão

**Compatibilidade .ct** · `152841`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_3.html) · `Pneu.PressureValve.PressureReducingValve03` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS070"></a>
#### FS070 · Pressure reducing valve

**Parcial** · Reduzir pressão com alívio secundário. Conferir descarga a jusante. Corrigir a simulação de PVP1.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PVP1` Válvula reguladora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_4.html) · `Pneu.PressureValve.PressureReducingValve01` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS071"></a>
#### FS071 · Variable pressure reducing valve

**Parcial** · Variar a pressão de saída em marcha e aliviar o excesso.

**O que falta fazer** · Lote A. Defeito conhecido, a corrigir primeiro. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PVP1` Válvula reguladora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_5.html) · `Pneu.PressureValve.PressureReducingValve02` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS072"></a>
#### FS072 · Closing pressure compensator

**Falta** · Compensar a pressão reduzindo a passagem acima do ajuste.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_6.html) · `Pneu.PressureValve.PressureCompensatorCloser01` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS073"></a>
#### FS073 · Variable closing pressure compensator

**Falta** · Variar a referência do compensador de fechamento em marcha. Permitir ajuste em operação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_7.html) · `Pneu.PressureValve.PressureCompensatorCloser02` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS074"></a>
#### FS074 · Opening pressure compensator

**Falta** · Abrir a passagem quando a diferença de pressão vencer o ajuste.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_8.html) · `Pneu.PressureValve.PressureCompensatorOpener01` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="FS075"></a>
#### FS075 · Variable opening pressure compensator

**Falta** · Ajustar em operação o limiar de abertura do compensador. Permitir ajuste em operação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_7_9.html) · `Pneu.PressureValve.PressureCompensatorOpener02` · [Ensaio da família](#f-p1_1_1_7) · [Matriz](Lista.md#p1_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 2 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 1 MPa | 0.05 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 300 |

<a id="f-p1_1_1_8"></a>
### Comutação por pressão

**Ensaio sugerido**  
Cruzar o limiar nos dois sentidos, medir a histerese e conferir os contatos de mesma TAG.

<a id="FS076"></a>
#### FS076 · Pressure sensor

**Direto** · Acionar contato por limite de pressão. Ensaiar subida e retorno.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PSW1` Pressostato

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_8_1.html) · `Pneu.Sensor.PressureSwitch` · [Ensaio da família](#f-p1_1_1_8) · [Matriz](Lista.md#p1_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | Pressostato, Vacuostato | Pressostato |
| Pressão de comutação | -0.1 ... 2 MPa | 0.3 |
| Histerese | 0 ... 1 MPa | 0 |

<a id="FS077"></a>
#### FS077 · Vacuum switch

**Parcial** · Detectar vácuo por TAG em 7576/7588. Falta o ajuste contínuo do limiar de depressão.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7576` Pressostato / Vacuostato Eletrônico NA · `7588` Pressostato / Vacuostato Eletrônico NF

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_8_2.html) · `Pneu.Vacuum.VacuumSwitch` · [Ensaio da família](#f-p1_1_1_8) · [Matriz](Lista.md#p1_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | Pressostato, Vacuostato | Vacuostato |
| Pressão de comutação | -0.1 ... 2 MPa | -0.04 |
| Histerese | 0 ... 1 MPa | 0 |

<a id="FS078"></a>
#### FS078 · Pneumatic to electric converter

**Parcial** · Transformar pressão em sinal elétrico. Conferir a resposta diferencial.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PEW` Conversor pressão → elétrico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_8_3.html) · `Pneu.Sensor.DifferentialPressureSwitch` · [Ensaio da família](#f-p1_1_1_8) · [Matriz](Lista.md#p1_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | -2 ... 2 MPa | 0.3 |
| Histerese | 0 ... 1 MPa | 0 |

<a id="f-p1_1_1_9"></a>
### Vácuo

**Ensaio sugerido**  
Alimentar 1, ligar a ventosa em 2 e manter a descarga em 3. Testar peça presente, perda de alimentação e vazamento.

<a id="FS079"></a>
#### FS079 · Vacuum generator 05 H

**Parcial** · 05 H · Alimentar 1, aspirar em 2 e descarregar em 3. Calibrar curva da versão.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAV1` Gerador de vácuo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_1.html) · `Pneu.Vacuum.VacuumGenerator_05H` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vácuo máximo | -0.999 ... 0 bar | -0.85 |
| Pressão de trabalho no vácuo máximo | 0.1 ... 20 bar | 5 |
| Consumo de ar a 600 kPa | 1 ... 1000 l/min | 11.6 |
| Vazão máxima de sucção | 0.1 ... 1000 l/min | 6 |

<a id="FS080"></a>
#### FS080 · Vacuum generator 05 L

**Parcial** · 05 L · Alimentar 1, aspirar em 2 e descarregar em 3. Calibrar curva da versão.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAV1` Gerador de vácuo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_2.html) · `Pneu.Vacuum.VacuumGenerator_05L` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vácuo máximo | -0.999 ... 0 bar | -0.6 |
| Pressão de trabalho no vácuo máximo | 0.1 ... 20 bar | 6 |
| Consumo de ar a 600 kPa | 1 ... 1000 l/min | 12 |
| Vazão máxima de sucção | 0.1 ... 1000 l/min | 15 |

<a id="FS081"></a>
#### FS081 · Single-level ejector with push-out unit (Vacuum generator)

**Parcial** · Somar ao ejetor o pulso de sopro que solta a peça.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAV1` Gerador de vácuo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_3.html) · `Pneu.Vacuum.VacuumGeneratorEjectorPulseValve` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vácuo máximo | -0.999 ... 0 bar | -0.85 |
| Pressão de trabalho no vácuo máximo | 0.1 ... 20 bar | 4.25 |
| Consumo de ar a 600 kPa | 1 ... 1000 l/min | 11.6 |
| Vazão máxima de sucção | 0.1 ... 1000 l/min | 6 |
| Volume | 0.001 ... 10 l | 0.05 |

<a id="FS082"></a>
#### FS082 · Vacuum suction cup

**Direto** · Manter a peça por sucção e soltar ao perder vácuo. Conferir o contato com a carga.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PAV1S` Ventosa · `PAV1` Gerador de vácuo · `10507` Ventosa com Gerador de Vácuo (Venturi)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_4.html) · `Pneu.Vacuum.VacuumSuctionCup` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0 ... 1 | 0 |
| Diâmetro | 1 ... 1000 mm | 20 |
| Carga a elevar | 0.001 ... 1000 kg | 0.1 |
| Fator de segurança | 0.1 ... 100 | 1 |
| Vazamento | 0 ... 1000 l/min | 0 |

<a id="FS083"></a>
#### FS083 · Vacuum efficiency valve

**Falta** · Isolar ventosas livres para reduzir a perda de vácuo.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_5.html) · `Pneu.Vacuum.VacuumEfficiencyValve` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima da mola | 0 ... 1 bar | 0.1 |
| Pressão máxima da mola | 0.01 ... 1 bar | 0.2 |
| Vazão mínima com Δp de 50 kPa | 0.001 ... 1000 l/min | 1.9 |
| Vazão máxima com Δp de 50 kPa | 0.1 ... 1000 l/min | 4 |

<a id="FS084"></a>
#### FS084 · Adjustable vacuum actuator valve

**Falta** · Comutar o corpo de válvula ao atingir a depressão ajustada na pilotagem.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PVG1V.

**Compatibilidade .ct** · `PVG1V`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_9_6.html) · `Pneu.Vacuum.VacuumActuator` · [Ensaio da família](#f-p1_1_1_9) · [Matriz](Lista.md#p1_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | -0.1 ... 0 MPa | -0.025 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="f-p1_1_1_10"></a>
### Blocos de válvulas

**Ensaio sugerido**  
Ensaiar a ordem dos sinais, a partida, o rearme e a interrupção de uma sequência. Para blocos de segurança, restringir a avaliação à simulação.

<a id="FS085"></a>
#### FS085 · Pressure sequence valve

**Falta** · Liberar ar ao atingir o ajuste do piloto, depois rearmar.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PVG1.

**Compatibilidade .ct** · `PVG1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_1.html) · `Pneu.PressureValve.PressureSequenceValve` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | 0 ... 20 bar | 3 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 100 |

<a id="FS086"></a>
#### FS086 · Time delay valve, normally closed

**Parcial** · Retardar a passagem NF por estrangulador e reservatório. Validar regulagem.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `PVG2` Temporizador pneumático NF

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_2.html) · `Pneu.ValveGroup.Timer3` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.001 ... 100 l | 0.01 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 50 |

<a id="FS087"></a>
#### FS087 · Time delay valve, normally open

**Parcial** · Retardar o corte da passagem NA. Validar a recuperação ao retirar o sinal.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `PVG3` Temporizador pneumático NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_3.html) · `Pneu.ValveGroup.Timer4` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.001 ... 100 l | 0.01 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 50 |

<a id="FS088"></a>
#### FS088 · Stepper module, type TAA

**Falta** · Memorizar um passo, aguardar confirmação e passar o comando ao próximo.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PG1.

**Compatibilidade .ct** · `PG1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_4.html) · `Pneu.ValveGroup.TAA_01` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição inicial | Esquerda, Direita | Esquerda |
| Posição desejada | 0 ... 2 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |

<a id="FS089"></a>
#### FS089 · Stepper module, type TAB

**Falta** · Implementar o passo com estado inicial distinto e entrada de reinicialização.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PG2.

**Compatibilidade .ct** · `PG2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_5.html) · `Pneu.ValveGroup.TAB_01` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição inicial | Esquerda, Direita | Direita |
| Posição desejada | 0 ... 2 | 0 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 60 |

<a id="FS090"></a>
#### FS090 · Quickstepper

**Falta** · Avançar uma sequência de até doze passos por confirmações.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct QuickStepper.

**Compatibilidade .ct** · `QuickStepper`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_6.html) · `Pneu.ValveGroup.Quickstepper` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS091"></a>
#### FS091 · Two-hand control block

**Falta** · Validar coincidência das entradas 11 e 12 em até 0,5 s e conferir a condição de rearme.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_7.html) · `Pneu.ValveGroup.ControlBlockForTwoHandStart` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 50 |

<a id="FS092"></a>
#### FS092 · Control block VOFA with safety function

**Falta** · VOFA 569819 · Modelar o comando redundante e a monitoração de estado.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_8.html) · `Pneu.ValveGroup.ControlBlock_VOFA_569819` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 950 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.022 |
| Tempo de retorno | 1e-4 ... 10 s | 0.056 |

<a id="FS093"></a>
#### FS093 · Control block VOFA with safety function

**Falta** · VOFA 574011 · Modelar o comando redundante e a monitoração de estado.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_10_9.html) · `Pneu.ValveGroup.ControlBlock_VOFA_574011` · [Ensaio da família](#f-p1_1_1_10) · [Matriz](Lista.md#p1_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 1050 |
| Tensão mínima | 0.1 ... 300 V | 20 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.024 |
| Tempo de retorno | 1e-4 ... 10 s | 0.054 |

<a id="f-p1_1_1_11"></a>
### Proporcionais

**Ensaio sugerido**  
Aplicar referências mínima, central e máxima. Comparar a saída com a curva esperada, incluindo zona morta.

<a id="FS094"></a>
#### FS094 · Proportional 5/3-way directional valve

**Falta** · Converter sinal contínuo em deslocamento do carretel e vazão proporcional.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PropValve.

**Compatibilidade .ct** · `PropValve`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_11_1.html) · `Pneu.Proportional.MPYE` · [Ensaio da família](#f-p1_1_1_11) · [Matriz](Lista.md#p1_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 773 |

<a id="FS095"></a>
#### FS095 · Proportional pressure regulator

**Falta** · Regular a pressão de saída em função da referência analógica.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_11_2.html) · `Pneu.Proportional.PressureRegulator` · [Ensaio da família](#f-p1_1_1_11) · [Matriz](Lista.md#p1_1_1_11)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 850 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 100 V | 0 |
| Tensão máxima | 0.1 ... 100 V | 10 |
| Pressão nominal em U_min | 0 ... 20 bar | 0 |
| Pressão nominal em U_max | 0 ... 20 bar | 6 |
| Faixa de regulação da pressão | 0.01 ... 10 bar | 0.15 |

<a id="f-p1_1_1_12"></a>
### Atuadores

**Ensaio sugerido**  
Verificar repouso, avanço, retorno, carga e batentes. Em motores, inverter o sentido e ensaiar parada.

<a id="FS096"></a>
#### FS096 · Configurable cylinder

**Parcial** · Parametrizar geometria, carga e amortecimento. Conferir as opções disponíveis para cada construção.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAL1` Cilindro simples ação · `PAL2` Cilindro dupla ação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_1.html) · `Pneu.Actuator.CYL_CONF` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS097"></a>
#### FS097 · Single acting cylinder

**Direto** · Avançar com ar e recuar por mola. Usar PAL1 para alimentação externa.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PAL1` Cilindro simples ação · `10500` Cilindro Simples Efeito (Retorno por Mola)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_2.html) · `Pneu.Actuator.CYL_CONF_con1_b_s_1_ps_2_prs_1_spr_s` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS098"></a>
#### FS098 · Single acting cylinder, return spring in piston chamber

**Parcial** · Avançar por mola e recuar com ar. Separar o cilindro da válvula integrada.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10501` Cilindro Simples Efeito (Avanço por Mola)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_3.html) · `Pneu.Actuator.CYL_CONF_con1ex_b_s_1_ps_1_cu_s_2_prs_1_spl_s` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS099"></a>
#### FS099 · Double acting cylinder

**Direto** · Avançar e recuar alternando pressão nas câmaras.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PAL2` Cilindro dupla ação · `10502` Cilindro Pneumático Dupla Ação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_4.html) · `Pneu.Actuator.CYL_CONF_con2_b_s_1_ps_2_cu_s_2_prs_1` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS100"></a>
#### FS100 · Cylinder, Double-acting, with in and out Piston Rod

**Parcial** · Deslocar a haste passante para ambos os lados. Verificar áreas úteis.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10505` Cilindro Dupla Haste Passante

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_5.html) · `Pneu.Actuator.CYL_CONF_con2_b_s_2_ps_1_cu_s_2_prs_d_c_1` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS101"></a>
#### FS101 · Cylinder, double-acting, with two piston rods and single trestle

**Parcial** · Mover duas hastes com travessa comum. Falta geometria própria.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `PAL2` Cilindro dupla ação

**Compatibilidade .ct** · `CylDPZPA`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_6.html) · `Pneu.Actuator.CYL_CONF_con2_b_t_1_pt_1_mc_r_prt_1` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS102"></a>
#### FS102 · Cylinder, double-acting, with two in and out piston rods and double trestle

**Parcial** · Aplicar o esforço de duas hastes passantes a duas travessas.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAL2` Cilindro dupla ação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_7.html) · `Pneu.Actuator.CYL_CONF_con2_b_t_2_pt_1_mc_r_mc_l_prt_d_1` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS103"></a>
#### FS103 · Multiple position cylinder, double-acting

**Parcial** · Combinar cursos para obter várias posições discretas.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PAL2` Cilindro dupla ação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_8.html) · `Pneu.Actuator.MultiPositionCylinder` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 1 ... 1000 mm | 8 |
| Curso total | 1 ... 2000 mm | 200 |
| Posição do êmbolo | 0 ... 2000 mm | 0 |
| Posição intermediária | 0 ... 1000 mm | 0 |
| Força externa | -10000 ... 10000 N | 0 |

<a id="FS104"></a>
#### FS104 · Linear drive with solenoid coupling

**Parcial** · Mover o carro por acoplamento magnético sem haste externa.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10503` Cilindro Pneumático Sem Haste

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_9.html) · `Pneu.Actuator.CYL_CONF_con2_b_s_0_ps_3` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS105"></a>
#### FS105 · Linear drive, pneumatic, with shape-fitting adaptor

**Parcial** · Deslocar o carro sem haste por acoplamento mecânico.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `10503` Cilindro Pneumático Sem Haste

**Compatibilidade .ct** · `CylDGPPPVAB`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_10.html) · `Pneu.Actuator.CYL_CONF_con2_b_s_0_ps_4` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS106"></a>
#### FS106 · Linear drive, pneumatic, with shape-fitting adaptor

**Parcial** · Acionar carro sem haste com amortecimento no fim de curso.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Corrigir primeiro o que a importação perde.

**Base própria parcial** · `10503` Cilindro Pneumático Sem Haste

**Compatibilidade .ct** · `CylDGPPPVAB`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_11.html) · `Pneu.Actuator.CYL_CONF_con2_b_s_0_ps_4_cu_s_2` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de referência | 0.1 ... 20 bar | 6 |
| Velocidade de referência | 0.1 ... 2 m/s | 1 |
| Atrito em Δp de referência | 1 ... 5000 N | 120 |
| Força de partida em Δp de referência | 1 ... 5000 N | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 10 MPa | 0.05 |
| Pressão da mola em x máximo | 0 ... 10 MPa | 0.1 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Fuga em A
- Fuga em B
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 1 |
| Atrito | 0 ... 10000000 N.s/m | 10000 |

<a id="FS107"></a>
#### FS107 · Air motor

**Direto** · Converter alimentação de ar em rotação contínua.

**O que falta fazer** · Lote A. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `PAR2` Motor pneumático

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_12.html) · `Pneu.Actuator.RotaryMotor` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | -1000 ... 1000 N.m | 0 |
| Deslocamento volumétrico | 0.001 ... 5 l | 0.1 |
| Atrito | 0.001 ... 100 N.m.s/rad | 3 |
| Momento de inércia | 0.0001 ... 10 kg.m2 | 0.0001 |

<a id="FS108"></a>
#### FS108 · Compressed air motor with mid-exhaust

**Parcial** · Inverter a rotação conforme a via alimentada e conferir o escape central.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10509` Motor Pneumático Reversível · `PAR2` Motor pneumático

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_13.html) · `Pneu.Actuator.MotorWithMidExhaust` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão | 0.1 ... 2 MPa | 0.3 |
| Rotação | 1 ... 10000 1/min | 975 |
| Torque | 0.01 ... 100 N.m | 0.62 |
| Razão n₀ / n nominal | 1.001 ... 10 | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | -100 ... 100 N.m | 0 |
| Torque externo | Torque de frenagem, Torque motor | Torque de frenagem |
| Momento de inércia | 1e-6 ... 10 kg.m2 | 0.002 |
| Pulsos por volta | 0 ... 20 | 1 |

<a id="FS109"></a>
#### FS109 · Semi-rotary actuator

**Parcial** · Girar entre limites definidos. Conferir ângulo, batentes e sensores de posição.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10508` Atuador Rotativo / Oscilador Pneumático

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_14.html) · `Pneu.Actuator.SemiRotaryMotor` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição inicial | 0 ... 360 deg | 0 |
| Ângulo máximo de rotação | 1 ... 360 deg | 180 |
| Deslocamento volumétrico | 0.01 ... 1000 l | 0.1 |
| Atrito | 0.01 ... 100 N.m.s/rad | 0.1 |
| Momento de inércia | 1e-005 ... 1 kg.m2 | 0.0001 |
| Torque externo | -1000 ... 1000 N.m | 0 |

<a id="FS110"></a>
#### FS110 · Semi-rotary actuator

**Parcial** · Girar entre limites definidos. Conferir ângulo, batentes e sensores de posição.

**O que falta fazer** · Lote A. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `10508` Atuador Rotativo / Oscilador Pneumático

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_15.html) · `Pneu.Actuator.SemiRotaryMotor2` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição inicial | 0 ... 360 deg | 0 |
| Ângulo máximo de rotação | 1 ... 360 deg | 180 |
| Torque a 6 bar | 0.01 ... 1000 N.m | 2 |
| Momento de inércia | 1e-005 ... 1 kg.m2 | 0.0001 |
| Atrito | 0.01 ... 100 N.m.s/rad | 0.1 |
| Torque externo | -1000 ... 1000 N.m | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Eixo de rotação | Horizontal, Vertical | Horizontal |
| Posição | Esquerda, Direita, Superior, Inferior | Esquerda |
| Massa em movimento | 0 ... 10000 kg | 0 |
| Distância ao eixo de rotação | 1 ... 10000 mm | 10 |

<a id="FS111"></a>
#### FS111 · Fluidic muscle

**Falta** · Converter pressão em encurtamento e força de tração.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_16.html) · `Pneu.Actuator.FluidicMuscle1` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | DMSP-10, DMSP-20, DMSP-40, MAS-10, MAS-20, MAS-40 | DMSP-10 |
| Comprimento | 40 ... 9000 mm | 250 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força externa | -1000000 ... 1000000 N | 0 |
| Massa em movimento | 0 ... 10000 kg | 0 |
| Coeficiente de atrito estático | 0 ... 2 | 0 |
| Coeficiente de atrito dinâmico | 0 ... 2 | 0 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

<a id="FS112"></a>
#### FS112 · Fluidic muscle with one double acting cylinder

**Falta** · Acoplar o músculo a um cilindro de dupla ação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_17.html) · `Pneu.Actuator.FluidicMuscle2` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | DMSP-10, DMSP-20, DMSP-40, MAS-10, MAS-20, MAS-40 | DMSP-10 |
| Comprimento | 40 ... 9000 mm | 250 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força externa | -1000000 ... 1000000 N | 0 |
| Massa em movimento | 0 ... 10000 kg | 0 |
| Coeficiente de atrito estático | 0 ... 2 | 0 |
| Coeficiente de atrito dinâmico | 0 ... 2 | 0 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

<a id="FS113"></a>
#### FS113 · Fluidic muscle with two double acting cylinders

**Falta** · Aplicar a contração muscular a dois cilindros de dupla ação.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_12_18.html) · `Pneu.Actuator.FluidicMuscle3` · [Ensaio da família](#f-p1_1_1_12) · [Matriz](Lista.md#p1_1_1_12)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | DMSP-10, DMSP-20, DMSP-40, MAS-10, MAS-20, MAS-40 | DMSP-10 |
| Comprimento | 40 ... 9000 mm | 250 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 20 |
| Diâmetro da haste | 0 ... 1000 mm | 8 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Comprimento de amortecimento | 1 ... 100 mm | 10 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força externa | -1000000 ... 1000000 N | 0 |
| Massa em movimento | 0 ... 10000 kg | 0 |
| Coeficiente de atrito estático | 0 ... 2 | 0 |
| Coeficiente de atrito dinâmico | 0 ... 2 | 0 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

<a id="f-p1_1_1_13"></a>
### Instrumentação

**Ensaio sugerido**  
Aplicar dois valores conhecidos e um intermediário. Conferir unidade, indicação, saturação e ponto de comutação.

<a id="FS114"></a>
#### FS114 · Pressure gauge

**Falta** · Indicar a pressão em MPa. A classe importada 152841 já fornece leitura. Falta disponibilizar o manômetro pneumático na biblioteca.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct 152841.

**Compatibilidade .ct** · `152841`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_1.html) · `Pneu.Sensor.Manometer` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Falhas para ensaiar**

- Alteração da escala linear

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Desvio de zero | 0 ... 100 MPa | 0.5 |
| Inclinação | -10 ... 10 | 1 |

<a id="FS115"></a>
#### FS115 · Differential pressure gauge

**Falta** · Mostrar a diferença entre as pressões de dois nós.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_2.html) · `Pneu.Sensor.DiffManometer` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS116"></a>
#### FS116 · Pressure indicator

**Falta** · Indicar visualmente a presença de pressão na tomada.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_3.html) · `Pneu.Sensor.PressureIndicator` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | -0.1 ... 2 MPa | 0.3 |

<a id="FS117"></a>
#### FS117 · Analog pressure sensor

**Falta** · Converter a pressão em sinal analógico para o circuito elétrico. Ligar à ficha 429.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PressSenseProp.

**Compatibilidade .ct** · `PressSenseProp`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_4.html) · `Pneu.Proportional.PressureSensor` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima | -2 ... 2 MPa | 0 |
| Pressão máxima | -2 ... 2 MPa | 1 |
| Tensão em p1 | -100 ... 100 V | 0 |
| Tensão em p2 | -100 ... 100 V | 10 |

<a id="FS118"></a>
#### FS118 · Analog pressure sensor

**Falta** · Converter a pressão em sinal analógico para o circuito elétrico. Ligar à ficha 429.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct PressSenseProp.

**Compatibilidade .ct** · `PressSenseProp`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_5.html) · `Pneu.Proportional.PressureSensor02` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima | -2 ... 2 MPa | 0 |
| Pressão máxima | -2 ... 2 MPa | 1 |
| Tensão em p1 | -100 ... 100 V | 0 |
| Tensão em p2 | -100 ... 100 V | 10 |

<a id="FS119"></a>
#### FS119 · Flow meter

**Falta** · Medir vazão instantânea e integrar o consumo de ar.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_6.html) · `Pneu.Sensor.Flowmeter` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 2000 |

<a id="FS120"></a>
#### FS120 · Flow meter

**Falta** · Medir vazão instantânea e integrar o consumo de ar.

**O que falta fazer** · Lote A. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_7.html) · `Pneu.Sensor.Flowmeter03` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 2000 |

<a id="FS121"></a>
#### FS121 · Analog flow meter

**Falta** · Produzir sinal proporcional à vazão. Vincular à ficha 432.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_8.html) · `Pneu.Proportional.FlowSensor` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido da vazão | Ignorar, Considerar | Ignorar |
| Vazão mínima | -500 ... 500 l/min | 0 |
| Vazão máxima | -500 ... 500 l/min | 1000 |
| Tensão em q1 | -100 ... 100 V | 0 |
| Tensão em q2 | -100 ... 100 V | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal normalizada | 0.1 ... 5000 l/min | 2000 |

<a id="FS122"></a>
#### FS122 · Pressure sensor with switching outputs and display

**Parcial** · Exibir pressão e comandar saídas com limites independentes. Vincular à ficha 434.

**O que falta fazer** · Lote E. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct PressureSwitchE.

**Base própria parcial** · `PSW1` Pressostato

**Compatibilidade .ct** · `PressureSwitchE`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_9.html) · `Pneu.Sensor.PressureSensor2D` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | -0.1 ... 2 MPa | 0.3 |
| Pressão de comutação 2 | -0.1 ... 2 MPa | 1 |
| Histerese | 0 ... 2 MPa | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | -0.1 ... 2 MPa | 0.3 |
| Pressão de comutação 2 | -0.1 ... 2 MPa | 1 |
| Histerese | 0 ... 2 MPa | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 1 ... 300 V | 13 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS123"></a>
#### FS123 · Pressure sensor with display

**Falta** · Exibir pressão com saída de sinal associada a FS435. O indicador importado sozinho não cobre essa função.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct 152841.

**Compatibilidade .ct** · `152841`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_10.html) · `Pneu.Sensor.PressureSensor1A1D` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | -0.1 ... 2 MPa | 0.3 |
| Pressão de comutação 2 | -0.1 ... 2 MPa | 1 |
| Histerese | 0 ... 2 MPa | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima | -0.1 ... 2 MPa | 0 |
| Pressão máxima | -0.1 ... 2 MPa | 1 |
| Tensão em p1 | -100 ... 100 V | 0 |
| Tensão em p2 | -100 ... 100 V | 10 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 1 ... 300 V | 13 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS124"></a>
#### FS124 · Flow sensor

**Falta** · Medir vazão e comutar por limites. Vincular à ficha 436.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p1_1_1_13_11.html) · `Pneu.Sensor.FlowSensor1A2D` · [Ensaio da família](#f-p1_1_1_13) · [Matriz](Lista.md#p1_1_1_13)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Medição de volume | — | Falso |
| Limite 1 de vazão | -5000 ... 5000 l/min | 10 |
| Limite 2 de vazão | -5000 ... 5000 l/min | 20 |
| Histerese de vazão | 0 ... 5000 l/min | 0 |
| Limite 1 de volume | 0 ... 100000 l | 100 |
| Limite 2 de volume | 0 ... 100000 l | 200 |
| Histerese de volume | 0 ... 10000 l | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Medição de volume | — | Falso |
| Limite 1 de vazão | -5000 ... 5000 l/min | 10 |
| Limite 2 de vazão | -5000 ... 5000 l/min | 20 |
| Histerese de vazão | 0 ... 5000 l/min | 0 |
| Limite 1 de volume | 0 ... 100000 l | 100 |
| Limite 2 de volume | 0 ... 100000 l | 200 |
| Histerese de volume | 0 ... 10000 l | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão mínima | -5000 ... 5000 l/min | 0 |
| Vazão máxima | -5000 ... 5000 l/min | 100 |
| Tensão em q1 | -100 ... 100 V | 0 |
| Tensão em q2 | -100 ... 100 V | 10 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 1 ... 300 V | 12 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="f-p2_1_1"></a>
## Hidráulica

[Voltar ao plano](README.md)

<a id="f-p2_1_1_1"></a>
### Alimentação e armazenamento

**Ensaio sugerido**  
Montar tanque, bomba e alívio. Variar carga e rotação. Conferir o retorno ao tanque, a descarga e a pressão máxima.

<a id="FS125"></a>
#### FS125 · Pump unit

**Configurável** · Montar bomba, sucção, tanque e alívio. Conferir os retornos da central.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HBOMB` Bomba de caudal constante · `HTANQ` Reservatório · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_1.html) · `Hyd.Supply.PumpBlock01` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 6 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | 0 ... 5000 1/min | 1450 |
| Deslocamento volumétrico | 0.1 ... 5000 cm3 | 1.6 |
| Vazamento interno | 0 ... 10 l/(min.bar) | 0.002 |

<a id="FS126"></a>
#### FS126 · Pump unit (simplified representation)

**Configurável** · Compor a fonte de vazão com teto de pressão. Falta a representação compacta.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HBOMB` Bomba de caudal constante · `HTANQ` Reservatório · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_2.html) · `Hyd.Supply.SimpleFlowSource` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão fornecida | 0 ... 500 l/min | 2 |
| Pressão máxima | 0 ... 40 MPa | 6 |
| Vazamento interno | 0 ... 10 l/(min.bar) | 0 |

<a id="FS127"></a>
#### FS127 · Fixed displacement pump

**Direto** · Bombear óleo de S para P com vazão definida.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HBOMB` Bomba de caudal constante

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_3.html) · `Hyd.Supply.Pump01` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | 0 ... 5000 1/min | 1320 |
| Deslocamento volumétrico | 0.1 ... 10000 cm3 | 1.6 |
| Pressão máxima | 0.1 ... 40 MPa | 6 |
| Vazamento interno | 0 ... 10 l/(min.bar) | 0 |

<a id="FS128"></a>
#### FS128 · Variable displacement pump

**Falta** · Variar a cilindrada em carga. HBOMB tem vazão constante. Falta a bomba variável própria.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Bomba de caudal constante. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_4.html) · `Hyd.Supply.Pump02` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | 0 ... 5000 1/min | 1320 |
| Deslocamento volumétrico | 0.1 ... 10000 cm3 | 1.6 |
| Razão de vazões | 0 ... 100 % | 100 |
| Pressão máxima | 0.01 ... 40 MPa | 6 |
| Vazamento interno | 0 ... 10 l/(min.bar) | 0 |

<a id="FS129"></a>
#### FS129 · Reversible pump-motor unit with two directions of flow and variable displacement volume, external drain and two directions

**Falta** · Inverter o fluxo e alternar entre bomba e motor com dreno externo e cilindrada variável.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Bomba de caudal constante, Motor hidráulico de dois sentidos. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_5.html) · `Hyd.Supply.PumpMotorExternalLeakage` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de operação | Bomba, Motor | Bomba |
| Rotação | -5000 ... 5000 1/min | 1450 |
| Razão de vazões | 0 ... 100 % | 100 |
| Pressão máxima | 1 ... 400 bar | 160 |
| Deslocamento volumétrico | 0.001 ... 5 l | 0.008 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.01 |
| Torque externo | -1000 ... 1000 N.m | 0 |
| Atrito | 0.001 ... 100 N.m.s/rad | 0.0108 |
| Momento de inércia | 0.0001 ... 10 kg.m2 | 0.0001 |

<a id="FS130"></a>
#### FS130 · Proportional adjustable pump

**Falta** · Variar a cilindrada em função de um comando proporcional. É da mesma família de FS128.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Bomba de caudal constante. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_6.html) · `Hyd.Supply.PumpProportional` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de controle | Controle de deslocamento, Controle de velocidade | Controle de deslocamento |
| Deslocamento volumétrico | 0.1 ... 5000 cm3 | 1.6 |
| Rotação mínima | 0 ... 5000 1/min | 0 |
| Rotação máxima | 0 ... 5000 1/min | 1320 |
| Razão mínima de vazões | 0 ... 1 | 0 |
| Razão máxima de vazões | 0 ... 1 | 1 |
| Pressão máxima | 0.01 ... 40 MPa | 6 |
| Vazamento interno | 0 ... 10 l/(min.bar) | 0 |

<a id="FS131"></a>
#### FS131 · Variable vane pump, pilot operated

**Falta** · Regular a cilindrada de uma bomba de palhetas por pilotagem.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Bomba de caudal constante. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_7.html) · `Hyd.Supply.VariableVanePumpPilotOperated` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS132"></a>
#### FS132 · Piston pump, pneumatically operated

**Falta** · Transformar ar comprimido em bombeamento hidráulico alternativo.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_8.html) · `Hyd.Supply.PistonPump01` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0.01 ... 10000 cm3 | 0.5 |
| Relação 1 para | 0.1 ... 1000 | 28 |
| Pressão de ruptura | 0.1 ... 1000 bar | 160 |
| Curso total (%) | 0.1 ... 100 % | 100 |
| Curso total | 1 ... 1000 mm | 50 |

<a id="FS133"></a>
#### FS133 · Hydraulic power pack with LS variable and constant displacement pump combination

**Parcial** · Combinar bombas fixa e variável com leitura de carga, proteção e comando de partida.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HBOMB` Bomba de caudal constante · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_9.html) · `Hyd.Supply.LoadSensingPumpUnit2` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | 0 ... 5000 1/min | 950 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0 ... 10000 cm3 | 5.3684 |
| Vazamento | 0.0001 ... 10 l/(min.bar) | 0.0075 |
| Pré-carga da mola | 0.1 ... 10 MPa | 1.05 |
| Pressão máxima | 0.1 ... 40 MPa | 6 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.1 |
| Constante de tempo | 0.001 ... 10 s | 0.02 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0 ... 10000 cm3 | 4.7368 |
| Vazamento | 0.0001 ... 10 l/(min.bar) | 0.01375 |
| Pressão de abertura | 0 ... 40 MPa | 5 |

<a id="FS134"></a>
#### FS134 · Hydraulic power pack with LS variable and constant displacement pump combination

**Parcial** · Combinar bombas fixa e variável com leitura de carga, proteção e comando de partida.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HBOMB` Bomba de caudal constante · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_10.html) · `Hyd.Supply.LoadSensingPumpUnit` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | 0 ... 5000 1/min | 910 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0 ... 10000 cm3 | 5.6044 |
| Pressão de abertura | 0 ... 40 MPa | 5 |
| Pré-carga da mola | 0.1 ... 10 MPa | 1.17 |
| Vazamento | 0.0001 ... 10 l/(min.bar) | 0.028333 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0 ... 10000 cm3 | 4.5055 |
| Pressão de abertura | 0 ... 40 MPa | 5 |
| Vazamento | 0.0001 ... 10 l/(min.bar) | 0.003333 |

<a id="FS135"></a>
#### FS135 · Steering unit (Orbitrol)

**Falta** · Dosar vazão de direção conforme giro do volante. Modelar retorno ao centro e carga.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_11.html) · `Hyd.Supply.SteeringUnit_1` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | -10 ... 10 N.m | 0 |
| Deslocamento volumétrico | 0 ... 10000 cm3 | 32 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS136"></a>
#### FS136 · Steering unit (Orbitrol)

**Falta** · Dosar vazão de direção conforme giro do volante. Modelar retorno ao centro e carga.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_12.html) · `Hyd.Supply.SteeringUnit_2` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | -10 ... 10 N.m | 0 |
| Deslocamento volumétrico | 0 ... 10000 cm3 | 32 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS137"></a>
#### FS137 · Tank

**Direto** · Receber o retorno e alimentar a sucção.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HTANQ` Reservatório

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_13.html) · `Hyd.Supply.Tank` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS138"></a>
#### FS138 · Hose with quick-action coupling

**Falta** · Permitir engate e desengate rápido da mangueira. O tubo de óleo cobre apenas a ligação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Tubo de óleo. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_14.html) · `Hyd.Supply.HoseLine` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS139"></a>
#### FS139 · Reservoir

**Parcial** · Acumular energia por compressão e devolvê-la à rede. Diferenciar as construções.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HACUM` Acumulador de gás

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_15.html) · `Hyd.Supply.Accumulator01` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.01 ... 100 l | 0.32 |
| Pressão de pré-carga | 0 ... 40 MPa | 1 |
| Expoente politrópico | 0.5 ... 3 | 1.4 |

<a id="FS140"></a>
#### FS140 · Reservoir

**Parcial** · Acumular energia por compressão e devolvê-la à rede. Diferenciar as construções.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HACUM` Acumulador de gás

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_16.html) · `Hyd.Supply.Accumulator02` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Volume | 0.01 ... 100 l | 0.32 |
| Pressão de pré-carga | 0 ... 40 MPa | 1 |
| Expoente politrópico | 0.5 ... 3 | 1.4 |

<a id="FS141"></a>
#### FS141 · Diaphragm accumulator with shutoff block

**Configurável** · Combinar HACUM e HLIMP com uma direcional 2/2 configurada para bloqueio manual. Conferir isolamento e descarga.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HACUM` Acumulador de gás · `HLIMP` Limitadora de pressão

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_17.html) · `Hyd.Supply.AccumulatorWithShutoffBlock` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de pré-carga | 0 ... 40 MPa | 1 |
| Volume | 0.01 ... 100 l | 0.32 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 35 MPa | 8 |

<a id="FS142"></a>
#### FS142 · Filter

**Falta** · Filtrar o óleo entre duas vias. Prever perda de carga e efeito da saturação do filtro.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_18.html) · `Hyd.Supply.Filter` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.001 |

<a id="FS143"></a>
#### FS143 · Cooler

**Falta** · Resfriar o óleo e calcular a troca de calor. Definir conexões e efeito sobre a temperatura.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_19.html) · `Hyd.Supply.Cooler` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.001 |

<a id="FS144"></a>
#### FS144 · Heater

**Falta** · Aquecer o óleo e acompanhar a temperatura.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_20.html) · `Hyd.Supply.Heater` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.001 |

<a id="FS145"></a>
#### FS145 · Pressure intensifier

**Falta** · Aumentar a pressão pela relação entre áreas dos pistões.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_21.html) · `Hyd.Actuator.PressureIntensifier` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS146"></a>
#### FS146 · T distributor

**Configurável** · Ramificar a vazão em T. Avaliar resistência local.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_22.html) · `Hyd.Supply.Distributor2x` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.04 |

<a id="FS147"></a>
#### FS147 · 4-way distributor plate

**Configurável** · Compor quatro tomadas de um distribuidor comum.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_23.html) · `Hyd.Supply.Distributor4x` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.04 |

<a id="FS148"></a>
#### FS148 · 4-way distributor plate, with pressure gauge

**Configurável** · Reunir quatro tomadas e mostrar a pressão do nó.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HMANO` Manómetro

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_24.html) · `Hyd.Supply.Distributor4xWithGauge` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.04 |

<a id="FS149"></a>
#### FS149 · Connection (hydraulic)

**Ferramenta** · Conectar uma via de óleo ao tubo.

**O que falta fazer** · Lote B. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Terminal da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_25.html) · `Hyd.Connection` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS150"></a>
#### FS150 · Line (hydraulic)

**Ferramenta** · Transportar vazão entre dois nós hidráulicos.

**O que falta fazer** · Lote B. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Tubo de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_26.html) · `Hyd.Line` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS151"></a>
#### FS151 · Hydraulic T-connection

**Ferramenta** · Conectar três ramais de óleo ao mesmo nó.

**O que falta fazer** · Lote B. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_1_27.html) · `Hyd.Interface.MultiPin` · [Ensaio da família](#f-p2_1_1_1) · [Matriz](Lista.md#p2_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p2_1_1_2"></a>
### Direcionais configuráveis

**Ensaio sugerido**  
Validar P, T, A e B em cada posição. Testar centragem, piloto e caminhos extras nas versões de seis ou oito vias.

<a id="FS152"></a>
#### FS152 · 2/n Way Valve

**Configurável** · 2 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_1.html) · `Hyd.DirectionalValve.TwoPins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS153"></a>
#### FS153 · 3/n Way Valve

**Configurável** · 3 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_2.html) · `Hyd.DirectionalValve.ThreePins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS154"></a>
#### FS154 · 4/n Way Valve

**Configurável** · 4 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_3.html) · `Hyd.DirectionalValve.FourPins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS155"></a>
#### FS155 · 5/n Way Valve

**Configurável** · 5 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_4.html) · `Hyd.DirectionalValve.FivePins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS156"></a>
#### FS156 · 6/n-way directional valve

**Configurável** · 6 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_5.html) · `Hyd.DirectionalValve.SixPins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS157"></a>
#### FS157 · 8/n-way directional valve

**Configurável** · 8 vias, 2 a 4 posições. Definir caminhos, repouso, comandos e retorno.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_2_6.html) · `Hyd.DirectionalValve.EightPins` · [Ensaio da família](#f-p2_1_1_2) · [Matriz](Lista.md#p2_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="f-p2_1_1_3"></a>
### Direcionais mecânicas

**Ensaio sugerido**  
Aplicar o comando manual ou a came e conferir fluxo em repouso, extremos e centro sob carga.

<a id="FS158"></a>
#### FS158 · 2/2-way stem-actuated valve

**Configurável** · Apalpador 2/2. Abrir P–A ao pressionar. Ensaiar a came.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_1.html) · `Hyd.DirectionalValve.TwoPins_amechl1_b2_1_con2_b2_3_sprb` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS159"></a>
#### FS159 · 2/2-way stem-actuated valve

**Configurável** · Apalpador 2/2. Bloquear P–A ao pressionar. Ensaiar a came.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_2.html) · `Hyd.DirectionalValve.TwoPins_amechl1_b2_3_con2_b2_1_sprb` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS160"></a>
#### FS160 · 3/2-way hand-lever valve

**Configurável** · Usar alavanca para alternar P–A e A–T.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_3.html) · `Hyd.DirectionalValve.ThreePins_amanl5_b3_1_con3_b3_2_sprb` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado

<a id="FS161"></a>
#### FS161 · 4/2-way hand-lever valve (i)

**Direto** · Alavanca 4/2 em repouso P–B e A–T. Ao atuar, P–A e B–T.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HV42M` Válvula 4/2 de alavanca

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_4.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_6_con4_b4_8_sprb` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS162"></a>
#### FS162 · 4/2-way hand-lever valve (ii)

**Configurável** · Inverter a posição inicial da 4/2 manual para P–A e B–T.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_5.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_8_con4_b4_6_sprb` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS163"></a>
#### FS163 · 4/3-way hand-lever valve with shutoff position (i)

**Configurável** · Selecionar alavanca, três posições e centro fechado.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_6.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_6_con4_b4_1_b4_8_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS164"></a>
#### FS164 · 4/3-way hand-lever valve with shutoff position (ii)

**Configurável** · Selecionar alavanca, três posições e centro fechado. Conferir a ordem das posições laterais.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_7.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_8_con4_b4_1_b4_6_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS165"></a>
#### FS165 · 4/3-way hand-lever valve with floating position (i)

**Configurável** · Centro flutuante com P bloqueado, A e B para T. Usar alavanca.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_8.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_6_con4_b4_5_b4_8_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS166"></a>
#### FS166 · 4/3-way hand-lever valve with floating position (ii)

**Configurável** · Centro flutuante com P bloqueado, A e B para T. Usar alavanca. Conferir a ordem das posições laterais.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_9.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_8_con4_b4_5_b4_6_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS167"></a>
#### FS167 · 4/3-way hand-lever valve with bypass position (i)

**Configurável** · Centro em circulação P–T com A e B bloqueados. Usar alavanca.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_10.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_6_con4_b4_18_b4_8_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS168"></a>
#### FS168 · 4/3-way hand-lever valve with bypass position (ii)

**Configurável** · Centro em circulação P–T com A e B bloqueados. Usar alavanca. Conferir a ordem das posições laterais.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_3_11.html) · `Hyd.DirectionalValve.FourPins_amanl5_b4_8_con4_b4_18_b4_6_amanr2` · [Ensaio da família](#f-p2_1_1_3) · [Matriz](Lista.md#p2_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="f-p2_1_1_4"></a>
### Direcionais com solenoide

**Ensaio sugerido**  
Energizar cada lado isoladamente e depois ambos. Conferir retorno e ligações no centro.

<a id="FS169"></a>
#### FS169 · 4/2-way solenoid valve (i)

**Direto** · A bobina troca P–B e A–T por P–A e B–T. Retorno por mola.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HV42E` Válvula 4/2 solenoide, retorno por mola

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_1.html) · `Hyd.DirectionalValve.FourPins_amanl1_aeml_b4_6_con4_b4_8_sprb` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS170"></a>
#### FS170 · 4/2-way solenoid valve (ii)

**Configurável** · Configurar solenoide com repouso P–A e B–T.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_2.html) · `Hyd.DirectionalValve.FourPins_amanl1_aeml_b4_8_con4_b4_6_sprb` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS171"></a>
#### FS171 · 4/3-way solenoid valve with shutoff position (i)

**Direto** · Em repouso bloquear as quatro vias. Energizar um lado por vez.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HV43F` Válvula 4/3 solenoide, centro fechado

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_3.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_6_con4_b4_1_b4_8_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS172"></a>
#### FS172 · 4/3-way solenoid valve with shutoff position (ii)

**Configurável** · Inverter as posições externas da 4/3 de centro fechado.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HV43F` Válvula 4/3 solenoide, centro fechado

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_4.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_8_con4_b4_1_b4_6_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS173"></a>
#### FS173 · 4/3-way solenoid valve with floating position (i)

**Configurável** · Selecionar dois solenoides e centro flutuante para descarregar A e B.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_5.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_6_con4_b4_5_b4_8_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS174"></a>
#### FS174 · 4/3-way solenoid valve with floating position (ii)

**Configurável** · Selecionar dois solenoides e centro flutuante para descarregar A e B. Conferir a ordem das posições laterais.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_6.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_8_con4_b4_5_b4_6_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS175"></a>
#### FS175 · 4/3-way solenoid valve with bypass position (i)

**Direto** · Em repouso recircular P para T e reter o atuador.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HV43C` Válvula 4/3 solenoide, centro em circulação

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_7.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_6_con4_b4_18_b4_8_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="FS176"></a>
#### FS176 · 4/3-way solenoid valve with bypass position (ii)

**Configurável** · Inverter as posições externas e preservar o centro em circulação.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HV43C` Válvula 4/3 solenoide, centro em circulação

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_4_8.html) · `Hyd.DirectionalValve.FourPins_amanl1_extl1_aeml_spls_b4_8_con4_b4_18_b4_6_amanr1_extr1_aemr_sprs` · [Ensaio da família](#f-p2_1_1_4) · [Matriz](Lista.md#p2_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição desejada | 0 ... 4 | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.164 |
| Tempo de posicionamento | 1e-4 ... 10 s | 0.02 |
| Tempo de retorno | 1e-4 ... 10 s | 0.03 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 300 V | 20 |
| Comando elétrico esquerdo em U_min | 0.01 ... 100 N | 70 |
| Comando elétrico direito em U_min | 0.01 ... 100 N | 70 |
| Acionamento mecânico à esquerda | 0.01 ... 100 N | 100 |
| Acionamento mecânico à direita | 0.01 ... 100 N | 100 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força física da mola | 0.01 ... 100 N | 30 |
| Força mínima | 0.01 ... 100 N | 20 |
| Força mínima de pilotagem | 0.01 ... 100 N | 15 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Esquerda | 0.01 ... 100 cm2 | 1 |
| Direita | 0.01 ... 100 cm2 | 1 |
| Pilotagem à esquerda | 0.01 ... 100 cm2 | 1 |
| Pilotagem à direita | 0.01 ... 100 cm2 | 1 |

**Falhas para ensaiar**

- Êmbolo ou carretel travado
- Interligação de todas as vias na posição 2

<a id="f-p2_1_1_5"></a>
### Bloqueio e retenção

**Ensaio sugerido**  
Aplicar pressão direta, reversa e, quando existir, piloto independente. Medir a abertura e retenção.

<a id="FS177"></a>
#### FS177 · Shutoff valve

**Configurável** · Interromper ou liberar a linha por comando manual 2/2.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Configuração ou ferramenta** · Direcional configurável de óleo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_1.html) · `Hyd.FlowValve.ShutoffValve` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

**Falhas para ensaiar**

- Alavanca girada 90°
- Passagem sempre aberta
- Passagem sempre fechada

<a id="FS178"></a>
#### FS178 · Check valve

**Direto** · Admitir fluxo direto e vedar no sentido contrário.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_2.html) · `Hyd.ShutoffValve.CheckValve01` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.09 |

<a id="FS179"></a>
#### FS179 · Check valve

**Parcial** · Exigir diferencial mínimo para vencer a mola.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_3.html) · `Hyd.ShutoffValve.CheckValve02` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.6 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.864 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.09 |

<a id="FS180"></a>
#### FS180 · Check valve with pilot control

**Parcial** · Desbloquear por pressão piloto. Falta via de comando e relação de áreas.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_4.html) · `Hyd.ShutoffValve.CheckValvePilotToOpen01` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |

<a id="FS181"></a>
#### FS181 · Check valve with pilot control

**Parcial** · Desbloquear por pressão piloto. Falta via de comando e relação de áreas. Incluir pré-carga da mola.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_5.html) · `Hyd.ShutoffValve.CheckValvePilotToOpen02` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.2 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.864 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |

<a id="FS182"></a>
#### FS182 · Vented pilot to open check valve

**Parcial** · Liberar retorno por piloto com respiro ou dreno independente.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_6.html) · `Hyd.ShutoffValve.CheckValveVentedPilotToOpen` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 400 bar | 5 |
| Faixa de regulação da pressão | 0 ... 100 bar | 5 |
| Razão de áreas X / B | 0.1 ... 10 | 3 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |

<a id="FS183"></a>
#### FS183 · Double non-return valve, delockable

**Parcial** · Reter os dois ramais e destravar o lado de retorno por pilotagem cruzada.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_7.html) · `Hyd.ShutoffValve.DoubleNonReturnValve01` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |

<a id="FS184"></a>
#### FS184 · Double non-return valve, delockable

**Parcial** · Reter os dois ramais e destravar o lado de retorno por pilotagem cruzada. Incluir pré-carga da mola.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_8.html) · `Hyd.ShutoffValve.DoubleNonReturnValve02` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |

<a id="FS185"></a>
#### FS185 · Pilot to close check valve

**Parcial** · Usar pressão de pilotagem para impedir a passagem direta.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_9.html) · `Hyd.ShutoffValve.CheckValvePilotToClose01` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |

<a id="FS186"></a>
#### FS186 · Pilot to close spring loaded check valve

**Parcial** · Usar pressão de pilotagem para impedir a passagem direta. Incluir pré-carga da mola.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HRETN` Válvula de retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_10.html) · `Hyd.ShutoffValve.CheckValvePilotToClose02` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.2 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.864 |
| Razão entre áreas | 0.1 ... 10 | 3.3 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.093 |

<a id="FS187"></a>
#### FS187 · Shuttle valve

**Falta** · Selecionar a entrada hidráulica dominante sem interligar as fontes.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_11.html) · `Hyd.ShutoffValve.ShuttleValve` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.09 |

<a id="FS188"></a>
#### FS188 · Two pressure valve

**Falta** · Exigir pressão hidráulica nas duas entradas. Implementar a lógica de óleo.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_5_12.html) · `Hyd.ShutoffValve.TwoPressureValve` · [Ensaio da família](#f-p2_1_1_5) · [Matriz](Lista.md#p2_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.09 |

<a id="f-p2_1_1_6"></a>
### Controle de pressão

**Ensaio sugerido**  
Variar a carga a jusante e a pressão do dreno. Conferir ajuste, alívio, sequência ou margem LS conforme a função.

<a id="FS189"></a>
#### FS189 · Pressure relief valve

**Direto** · Abrir P–T ao atingir a pressão de alívio.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_1.html) · `Hyd.PressureValve.PressureReliefValve01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.8 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.17 |

**Falhas para ensaiar**

- Alteração da escala linear

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Desvio de zero | -40 ... 40 MPa | 0 |
| Inclinação | 0 ... 10 | 0.5 |

<a id="FS190"></a>
#### FS190 · Pressure relief valve

**Parcial** · Incluir diferencial entre P e T, força de mola e abertura progressiva.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_2.html) · `Hyd.PressureValve.PressureReliefValve02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.5 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.06 |

**Falhas para ensaiar**

- Retenção travada fechada
- Retenção travada aberta
- Alteração da escala linear

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Desvio de zero | -40 ... 40 MPa | 0 |
| Inclinação | 0 ... 10 | 0.5 |

<a id="FS191"></a>
#### FS191 · Pressure regulator, balanced

**Falta** · Regular a pressão com compensação das forças sobre o êmbolo.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_3.html) · `Hyd.PressureValve.PressureReliefValveBalanced` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.5 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.09 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.7 |

<a id="FS192"></a>
#### FS192 · Bi-directional pressure relief valve

**Configurável** · Montar dois alívios opostos entre ramais. Validar a influência da contrapressão.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_4.html) · `Hyd.PressureValve.PressureReliefValveBiDirectional` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 10 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.16 |
| Vazamento | 0 ... 100 l/(min.bar) | 0 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 2.3 |

<a id="FS193"></a>
#### FS193 · Counterbalance valve

**Falta** · Conter carga motriz até haver pressão de liberação no contrabalanço.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_5.html) · `Hyd.PressureValve.CounterbalanceValve` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3.0 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |
| Razão entre áreas | 0.1 ... 10 | 3 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS194"></a>
#### FS194 · Counterbalance valve

**Falta** · Conter carga motriz até haver pressão de liberação no contrabalanço.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_6.html) · `Hyd.PressureValve.CounterbalanceValve2` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3.0 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |
| Razão entre áreas | 0.1 ... 10 | 3 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS195"></a>
#### FS195 · Pressure sequence valve

**Falta** · Liberar o segundo circuito por pressão de sequência. Tratar piloto e dreno.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_7.html) · `Hyd.PressureValve.PressureSequenceValve01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.7 |

<a id="FS196"></a>
#### FS196 · Pressure sequence valve

**Falta** · Liberar o segundo circuito por pressão de sequência. Tratar piloto e dreno.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_8.html) · `Hyd.PressureValve.PressureSequenceValve02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.7 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS197"></a>
#### FS197 · Priority valve Load Sensing, dynamic

**Falta** · Reservar vazão prioritária e enviar o excedente usando sinal LS dinâmico.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_9.html) · `Hyd.Proportional.PriorityValveLS` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pré-carga da mola | 0 ... 40 MPa | 0.8 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.24 |
| Resistência hidráulica P–CF | 1e-6 ... 1000 bar.min2/l2 | 0.9 |
| Resistência hidráulica P–EF | 1e-6 ... 1000 bar.min2/l2 | 0.9 |
| Resistência hidráulica CF | 1e-6 ... 1000 bar.min2/l2 | 10 |
| Resistência hidráulica LS–EF | 1e-6 ... 10000 bar.min2/l2 | 1450 |

A referência publica um máximo de 1000 nesta resistência, abaixo do valor inicial dela. O nosso é 10000.

<a id="FS198"></a>
#### FS198 · Pressure relief valve, piloted

**Parcial** · Modelar dois estágios de alívio, piloto e referência de drenagem. Drenagem em T.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_10.html) · `Hyd.PressureValve.PressureReliefValvePiloted01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3.5 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.5 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

<a id="FS199"></a>
#### FS199 · Pressure relief valve, piloted

**Parcial** · Modelar dois estágios de alívio, piloto e referência de drenagem. Drenagem em Y.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_11.html) · `Hyd.PressureValve.PressureReliefValvePiloted02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3.5 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.5 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

<a id="FS200"></a>
#### FS200 · Pressure relief valve, piloted

**Parcial** · Modelar dois estágios de alívio, piloto e referência de drenagem.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HLIMP` Limitadora de pressão

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_12.html) · `Hyd.PressureValve.PressureReliefValvePiloted03` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.1 |
| Vazamento | 0 ... 100 l/(min.bar) | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.55 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.7 |
| Vazamento | 0 ... 100 l/(min.bar) | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro | 0.001 ... 100 mm | 0.5 |

<a id="FS201"></a>
#### FS201 · Pressure reducing valve

**Falta** · Manter pressão reduzida a jusante sob variação da alimentação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_13.html) · `Hyd.PressureValve.PressureRegulator2Way01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS202"></a>
#### FS202 · Variable pressure reducing valve

**Falta** · Manter pressão reduzida a jusante sob variação da alimentação. Permitir ajuste em operação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_14.html) · `Hyd.PressureValve.PressureRegulator2Way02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS203"></a>
#### FS203 · 3-way pressure regulator

**Falta** · Alimentar ou aliviar a saída do regulador de três vias.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_15.html) · `Hyd.PressureValve.PressureRegulator3Way` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 1.9 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS204"></a>
#### FS204 · 3-way pressure reducing valve, piloted

**Falta** · Regular e aliviar a pressão secundária com estágio piloto.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_16.html) · `Hyd.PressureValve.PressureReducingValve3WayPiloted` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.1 |
| Vazamento | 0 ... 100 l/(min.bar) | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 0.1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.15 |
| Vazamento | 0 ... 100 l/(min.bar) | 0 |
| Faixa de regulação da pressão | 0.01 ... 40 MPa | 0.5 |
| Faixa de pressão de transição | -5 ... 5 MPa | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro | 0.001 ... 100 mm | 0.5 |

<a id="FS205"></a>
#### FS205 · Pressure compensator, upstream (pre)

**Falta** · Compensar a montante para manter diferencial no estrangulador.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_17.html) · `Hyd.PressureValve.PressureCompensatorUpstream_1` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.15 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.06 |

<a id="FS206"></a>
#### FS206 · Pressure compensator, upstream (pre)

**Falta** · Compensar a montante para manter diferencial no estrangulador.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_18.html) · `Hyd.PressureValve.PressureCompensatorUpstream_2` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.15 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.06 |

<a id="FS207"></a>
#### FS207 · Pressure compensator, downstream (post)

**Falta** · Compensar a jusante para manter diferencial no dosador.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_19.html) · `Hyd.PressureValve.PressureCompensatorDownstream_1` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.02 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.018 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.058 |

<a id="FS208"></a>
#### FS208 · Pressure compensator, downstream (post)

**Falta** · Compensar a jusante para manter diferencial no dosador.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_20.html) · `Hyd.PressureValve.PressureCompensatorDownstream_2` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.02 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.018 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.058 |

<a id="FS209"></a>
#### FS209 · Load-Sensing Pressure compensator for open centre load sensing

**Falta** · Ajustar a margem de pressão em circuito LS de centro aberto.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_21.html) · `Hyd.PressureValve.PressureCompensatorOpenerLS_1` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.15 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.058 |

<a id="FS210"></a>
#### FS210 · Load-Sensing Pressure compensator for open centre load sensing

**Falta** · Ajustar a margem de pressão em circuito LS de centro aberto.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_22.html) · `Hyd.PressureValve.PressureCompensatorOpenerLS_2` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.4 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.15 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.058 |

<a id="FS211"></a>
#### FS211 · Pilot valves (Joystick), 2x2-channel

**Falta** · Gerar quatro sinais piloto proporcionais ao movimento do joystick.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_23.html) · `Hyd.PressureValve.PilotValvesJoystick` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão máxima | 0 ... 40 MPa | 1.5 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | -100 ... 100 % | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | -100 ... 100 % | 0 |

<a id="FS212"></a>
#### FS212 · Shock and anti-cavitation valve

**Falta** · Limitar picos de pressão e repor óleo para evitar cavitação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_24.html) · `Hyd.PressureValve.ShockAndAntiCavitationValve` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.8 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 3.8 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

<a id="FS213"></a>
#### FS213 · Closing pressure compensator

**Falta** · Reduzir a passagem ao alcançar o diferencial de fechamento.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_25.html) · `Hyd.PressureValve.PressureCompensatorCloser01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS214"></a>
#### FS214 · Variable closing pressure compensator

**Falta** · Reduzir a passagem ao alcançar o diferencial de fechamento. Permitir ajuste em operação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_26.html) · `Hyd.PressureValve.PressureCompensatorCloser02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS215"></a>
#### FS215 · Opening pressure compensator

**Falta** · Aumentar a passagem quando o diferencial superar a referência.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_27.html) · `Hyd.PressureValve.PressureCompensatorOpener01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS216"></a>
#### FS216 · Variable opening pressure compensator

**Falta** · Aumentar a passagem quando o diferencial superar a referência. Permitir ajuste em operação.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_28.html) · `Hyd.PressureValve.PressureCompensatorOpener02` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal | 0 ... 40 MPa | 1 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS217"></a>
#### FS217 · Opening cartridge valve

**Falta** · Abrir o cartucho 2/2 pelo balanço das forças nas áreas de comando.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_29.html) · `Hyd.PressureValve.CartridgeValveOpener01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | Sem limitador de curso, Com limitador de curso | Sem limitador de curso |
| Curso máximo | 0 ... 100 % | 100 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.5 |
| Área A | 0.1 ... 100 cm2 | 6 |
| Área B | 0.1 ... 100 cm2 | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.05 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |

<a id="FS218"></a>
#### FS218 · Closing cartridge valve

**Falta** · Fechar o cartucho 2/2 pela pressão na câmara de comando.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_6_30.html) · `Hyd.PressureValve.CartridgeValveCloser01` · [Ensaio da família](#f-p2_1_1_6) · [Matriz](Lista.md#p2_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | Sem limitador de curso, Com limitador de curso | Sem limitador de curso |
| Curso máximo | 0 ... 100 % | 100 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.5 |
| Área | 0.1 ... 100 cm2 | 6 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.05 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |

<a id="f-p2_1_1_7"></a>
### Pressostatos

**Ensaio sugerido**  
Subir e baixar a pressão em torno do ajuste e conferir comutação do contato remoto.

<a id="FS219"></a>
#### FS219 · Pressure sensor

**Direto** · Comutar ao superar o ajuste de pressão do óleo.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HPRES` Pressostato hidráulico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_7_1.html) · `Hyd.Sensor.PressureSwitch` · [Ensaio da família](#f-p2_1_1_7) · [Matriz](Lista.md#p2_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | -0.1 ... 40 MPa | 3 |
| Histerese | 0 ... 10 MPa | 0 |

<a id="f-p2_1_1_8"></a>
### Vazão e divisão

**Ensaio sugerido**  
Medir vazão sob duas cargas diferentes, nos dois sentidos. Verificar a soma dos ramais e o retorno.

<a id="FS220"></a>
#### FS220 · Nozzle

**Parcial** · Representar a seção fixa do bocal e sua curva de vazão.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_1.html) · `Hyd.FlowValve.Orifice01` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.19 |

<a id="FS221"></a>
#### FS221 · Flow control valve

**Direto** · Dosar a passagem nos dois sentidos conforme a abertura.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_2.html) · `Hyd.FlowValve.ThrottleValve` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.19 |

<a id="FS222"></a>
#### FS222 · Orifice

**Parcial** · Calcular a queda de pressão conforme a área de orifício.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_3.html) · `Hyd.FlowValve.Orifice02` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.19 |

<a id="FS223"></a>
#### FS223 · Variable orifice

**Parcial** · Calcular a queda de pressão conforme a área de orifício. Permitir ajuste em operação.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_4.html) · `Hyd.FlowValve.ThrottleValve02` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.19 |

<a id="FS224"></a>
#### FS224 · Throttle check valve

**Direto** · Estrangular no sentido regulado e liberar o retorno por retenção.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HREGU` Reguladora de caudal com retenção

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_5.html) · `Hyd.FlowValve.ThrottleCheckValve` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Abertura | 0 ... 100 % | 100 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.07 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.05 |

**Falhas para ensaiar**

- Retenção travada fechada
- Retenção travada aberta

<a id="FS225"></a>
#### FS225 · 2-way flow control valve

**Parcial** · Sustentar vazão diante de variação da carga. Falta compensação de pressão.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_6.html) · `Hyd.FlowValve.FlowControlValve2Way01` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal | 0 ... 500 l/min | 1 |
| Pré-carga da mola | 0 ... 10 MPa | 0.6 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.05 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.3 |

**Falhas para ensaiar**

- Falha da compensação de pressão

<a id="FS226"></a>
#### FS226 · 2-way flow control valve

**Parcial** · Sustentar vazão diante de variação da carga. Falta compensação de pressão. Sentido A–B.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HREGB` Reguladora de caudal

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_7.html) · `Hyd.FlowValve.FlowControlValve2Way02` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal | 0 ... 500 l/min | 1 |
| Pré-carga da mola | 0 ... 10 MPa | 0.45 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.05 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.4 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

**Falhas para ensaiar**

- Retenção travada fechada
- Retenção travada aberta
- Falha da compensação de pressão

<a id="FS227"></a>
#### FS227 · 3-way flow control valve

**Falta** · Manter a vazão regulada e desviar o excedente pela terceira via.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_8.html) · `Hyd.FlowValve.FlowControlValve3Way01` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazão nominal | 0 ... 500 l/min | 1 |
| Pré-carga da mola | 0 ... 10 MPa | 0.5 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.05 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.4 |

<a id="FS228"></a>
#### FS228 · Flow divider valve

**Falta** · Dividir a entrada em dois fluxos iguais mesmo com cargas diferentes.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_9.html) · `Hyd.FlowValve.FlowDivider` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.375 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.537 |

<a id="FS229"></a>
#### FS229 · Flow Divider/Combiner

**Falta** · Repartir a vazão e recombinar os fluxos no retorno.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_10.html) · `Hyd.FlowValve.FlowDividerCombiner` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |
| Vazamento A–B | 0 ... 100 l/(min.bar) | 0 |
| Razão qA / qB | 0.1 ... 10 | 1 |
| Faixa de regulação da pressão | 0.001 ... 10 MPa | 0.025 |

<a id="FS230"></a>
#### FS230 · Synchronizing flow divider/combiner

**Falta** · Corrigir o sincronismo de dois atuadores ao dividir ou reunir vazão.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_11.html) · `Hyd.FlowValve.FlowDividerCombinerSync` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |
| Vazamento A–B | 0 ... 100 l/(min.bar) | 0 |
| Razão qA / qB | 0.1 ... 10 | 1 |
| Faixa de regulação da pressão | 0.001 ... 10 MPa | 0.025 |

<a id="FS231"></a>
#### FS231 · Flush valve with pressure relief valve

**Falta** · Renovar o óleo do circuito com seleção de ramal e limitação de pressão.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_8_12.html) · `Hyd.ShutoffValve.FlushValveWithPRV` · [Ensaio da família](#f-p2_1_1_8) · [Matriz](Lista.md#p2_1_1_8)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pré-carga da mola | 0 ... 40 MPa | 0.25 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de abertura | 0 ... 40 MPa | 0.5 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.08 |

<a id="f-p2_1_1_9"></a>
### Proporcionais

**Ensaio sugerido**  
Percorrer toda a faixa de comando e verificar neutralidade, saturação e queda de pressão.

<a id="FS232"></a>
#### FS232 · 4/3-ways control valve

**Falta** · Dosar continuamente a passagem de uma 4/3 pelo comando elétrico. HV43F comuta entre posições discretas.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Válvula 4/3 solenoide, centro fechado. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_1.html) · `Hyd.Proportional.DirectionalValve43_02` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Perfil da ranhura de controle | Retangular, Triangular | Retangular |
| Sobreposição relativa do carretel | -50 ... 50 % | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 1.4 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.00026 |

<a id="FS233"></a>
#### FS233 · 4/3-way proportional valve

**Falta** · Modular a abertura da 4/3 com dois canais proporcionais. Verificar sobreposição.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Válvula 4/3 solenoide, centro fechado. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_2.html) · `Hyd.Proportional.DirectionalValve43_01` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Perfil da ranhura de controle | Retangular, Triangular | Triangular |
| Sobreposição relativa do carretel | -50 ... 50 % | 25 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 3.2 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.001 |

<a id="FS234"></a>
#### FS234 · 4/3-way proportional valve

**Falta** · Modular a abertura da 4/3 com dois canais proporcionais. Verificar sobreposição.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Válvula 4/3 solenoide, centro fechado. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_3.html) · `Hyd.Proportional.DirectionalValve43_04` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Perfil da ranhura de controle | Retangular, Triangular | Triangular |
| Sobreposição relativa PA e PB | -90 ... 90 % | 0 |
| Sobreposição relativa TA e TB | -90 ... 90 % | -20 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.045 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.0016 |

<a id="FS235"></a>
#### FS235 · Proportional throttle valve

**Falta** · Controlar continuamente a restrição por corrente de comando.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Reguladora de caudal. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_4.html) · `Hyd.Proportional.ThrottleValve` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Perfil da ranhura de controle | Retangular, Triangular | Triangular |
| Sobreposição relativa do carretel | -50 ... 50 % | 0 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |
| Vazamento | 0 ... 10 l/(min.bar) | 0 |

<a id="FS236"></a>
#### FS236 · Proportional pressure relief valve

**Falta** · Ajustar o alívio por sinal elétrico proporcional.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Limitadora de pressão. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_5.html) · `Hyd.Proportional.PressureReliefValve` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima de abertura | 0 ... 40 MPa | 0 |
| Pressão máxima de abertura | 0 ... 40 MPa | 10 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.1 |

<a id="FS237"></a>
#### FS237 · Pilot-operated proportional pressure relief valve

**Falta** · Ajustar o alívio por sinal elétrico proporcional. Incluir estágio piloto.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Limitadora de pressão. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_6.html) · `Hyd.Proportional.PressureReliefValvePiloted` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima de abertura | 0 ... 40 MPa | 0 |
| Pressão máxima de abertura | 0 ... 40 MPa | 10 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 2 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.05 |

<a id="FS238"></a>
#### FS238 · 3-way proportional pressure reducing valve

**Falta** · Modular pressão reduzida a partir de comando analógico.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_7.html) · `Hyd.Proportional.PressureReducingValve3Way` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal mínima | 0 ... 400 bar | 0 |
| Pressão nominal máxima | 0 ... 400 bar | 110 |
| Corrente mínima (% de I máx.) | 0 ... 100 % | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.0625 |
| Faixa de regulação da pressão | 0.1 ... 400 bar | 20 |
| Faixa de pressão de transição | 0 ... 400 bar | 4 |

<a id="FS239"></a>
#### FS239 · Pilot-operated proportional pressure reducing valve

**Falta** · Modular pressão reduzida a partir de comando analógico. Incluir estágio piloto.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_8.html) · `Hyd.Proportional.PressureReducingValvePiloted` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão nominal mínima | 0 ... 40 MPa | 0 |
| Pressão nominal máxima | 0 ... 40 MPa | 3 |
| Faixa de regulação da pressão | 0.01 ... 10 MPa | 0.1 |
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.05 |

<a id="FS240"></a>
#### FS240 · Proportional 6/3-way hand lever valve

**Falta** · Dosar seis vias conforme deslocamento da alavanca. Falta curso contínuo.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Direcional configurável de óleo. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_9.html) · `Hyd.Proportional.DirectionalValve63WithHandLever` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | -100 ... 100 % | 0 |
| Resistência hidráulica P1 → T1 | 1e-6 ... 1000 bar.min2/l2 | 0.045 |
| Resistência hidráulica P2 → A e B | 1e-6 ... 1000 bar.min2/l2 | 0.051 |
| Resistência hidráulica T2 → A e B | 1e-6 ... 1000 bar.min2/l2 | 0.0362 |
| Vazamento | 0 ... 10 l/(min.bar) | 5E-06 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.01 |

<a id="FS241"></a>
#### FS241 · Load-sensing control block

**Falta** · Coordenar distribuidores e gerar realimentação de carga LS.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_9_10.html) · `Hyd.Proportional.MobileValveBlockLS` · [Ensaio da família](#f-p2_1_1_9) · [Matriz](Lista.md#p2_1_1_9)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p2_1_1_10"></a>
### Atuadores

**Ensaio sugerido**  
Inverter a alimentação, variar carga e conferir curso ou giro. Validar o amortecimento e os limites quando aplicáveis.

<a id="FS242"></a>
#### FS242 · Configurable cylinder

**Parcial** · Configurar construção, curso, forças e amortecimento do cilindro.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HCILD` Cilindro hidráulico de duplo efeito · `HCILS` Cilindro hidráulico de simples efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_1.html) · `Hyd.Actuator.CYL_CONF` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 0 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 40 MPa | 0.4 |
| Pressão da mola em x máximo | 0 ... 40 MPa | 1 |
| Comprimento de amortecimento | 0 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 0.035 |
| Atrito viscoso | 0 ... 10000000 N.s/m | 10000 |

<a id="FS243"></a>
#### FS243 · Double acting cylinder

**Direto** · Alternar pressão entre A e B para avançar e recuar.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HCILD` Cilindro hidráulico de duplo efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_2.html) · `Hyd.Actuator.CYL_CONF_cyl2` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 0 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 40 MPa | 0.4 |
| Pressão da mola em x máximo | 0 ... 40 MPa | 1 |
| Comprimento de amortecimento | 0 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 0.035 |
| Atrito viscoso | 0 ... 10000000 N.s/m | 10000 |

<a id="FS244"></a>
#### FS244 · Double acting cylinder with shock adsorber at stroke end

**Parcial** · Amortecer o fim de curso pela restrição progressiva da saída.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HCILD` Cilindro hidráulico de duplo efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_3.html) · `Hyd.Actuator.CYL_CONF_cyl3` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 0 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 40 MPa | 0.4 |
| Pressão da mola em x máximo | 0 ... 40 MPa | 1 |
| Comprimento de amortecimento | 0 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 0.035 |
| Atrito viscoso | 0 ... 10000000 N.s/m | 10000 |

<a id="FS245"></a>
#### FS245 · Double acting cylinder with in and out piston rod and shock adsorber at stroke end

**Parcial** · Amortecer o fim de curso pela restrição progressiva da saída. Haste passante.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HCILD` Cilindro hidráulico de duplo efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_4.html) · `Hyd.Actuator.CYL_CONF_cyl4` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 0 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 40 MPa | 0.4 |
| Pressão da mola em x máximo | 0 ... 40 MPa | 1 |
| Comprimento de amortecimento | 0 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 0.035 |
| Atrito viscoso | 0 ... 10000000 N.s/m | 10000 |

<a id="FS246"></a>
#### FS246 · Single acting cylinder

**Direto** · Deslocar por uma via de pressão e retornar sem a segunda câmara ativa.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HCILS` Cilindro hidráulico de simples efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_5.html) · `Hyd.Actuator.CYL_CONF_cyl1` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 0 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 5000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Massa em movimento | 0.01 ... 1000 kg | 0.3 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 10 l/(min.bar) | 0 |
| Pressão da mola em x = 0 | 0 ... 40 MPa | 0.4 |
| Pressão da mola em x máximo | 0 ... 40 MPa | 1 |
| Comprimento de amortecimento | 0 ... 100 mm | 10 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Área do êmbolo | 0 ... 10000 cm2 | 2.0106 |
| Área anular | 0 ... 10000 cm2 | 1.2252 |

**Falhas para ensaiar**

- Vazamento interno
- Atrito excessivo

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Vazamento | 0 ... 1000 l/(min.bar) | 0.035 |
| Atrito viscoso | 0 ... 10000000 N.s/m | 10000 |

<a id="FS247"></a>
#### FS247 · Loading unit/cylinder load simulator

**Parcial** · Acoplar cilindros opostos e calcular a resultante das quatro superfícies.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HCILD` Cilindro hidráulico de duplo efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_6.html) · `Hyd.Actuator.LoadingUnit_1` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 1 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 10000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Massa em movimento | 0.01 ... 1000 kg | 0.6 |
| Pressão de abertura | 0 ... 40 MPa | 12 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

<a id="FS248"></a>
#### FS248 · Loading unit/cylinder load simulator

**Parcial** · Acoplar cilindros opostos e calcular a resultante das quatro superfícies.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HCILD` Cilindro hidráulico de duplo efeito

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_7.html) · `Hyd.Actuator.LoadingUnit_2` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Diâmetro do êmbolo | 1 ... 1000 mm | 16 |
| Diâmetro da haste | 1 ... 1000 mm | 10 |
| Posição do êmbolo | 0 ... 5000 mm | 0 |
| Curso máximo | 1 ... 10000 mm | 200 |
| Ângulo de montagem | 0 ... 360 deg | 0 |
| Massa em movimento | 0.01 ... 1000 kg | 0.6 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força de partida | 0 ... 10000 N | 65 |
| Força de atrito de Coulomb | 0 ... 10000 N | 55 |
| Atrito viscoso | 0.1 ... 10000 N.s/m | 215 |

<a id="FS249"></a>
#### FS249 · Hydraulic motor

**Direto** · Converter a diferença de pressão em giro nos dois sentidos.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HMOTO` Motor hidráulico de dois sentidos

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_8.html) · `Hyd.Actuator.RotaryMotor` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | -1000 ... 1000 N.m | 0 |
| Deslocamento volumétrico | 0.001 ... 5 l | 0.008 |
| Atrito | 0.001 ... 100 N.m.s/rad | 0.0108 |
| Momento de inércia | 0.0001 ... 10 kg.m2 | 0.0001 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.0126 |

<a id="FS250"></a>
#### FS250 · Semi-rotary actuator

**Parcial** · Limitar o giro por batentes e modelar o torque ao fim do curso.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HMOTO` Motor hidráulico de dois sentidos

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_10_9.html) · `Hyd.Actuator.SemiRotaryMotor` · [Ensaio da família](#f-p2_1_1_10) · [Matriz](Lista.md#p2_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição inicial | 0 ... 360 deg | 0 |
| Ângulo máximo de rotação | 1 ... 360 deg | 180 |
| Deslocamento volumétrico | 0.01 ... 1000 l | 0.1 |
| Atrito | 0.01 ... 100 N.m.s/rad | 0.1 |
| Momento de inércia | 1e-005 ... 1 kg.m2 | 0.0001 |
| Torque externo | -1000 ... 1000 N.m | 0 |

<a id="f-p2_1_1_11"></a>
### Instrumentação

**Ensaio sugerido**  
Aplicar pressão ou vazão de referência e verificar leitura em mais de um ponto e resposta à desconexão.

<a id="FS251"></a>
#### FS251 · Pressure gauge

**Direto** · Indicar a pressão local em bar.

**O que falta fazer** · Lote B. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `HMANO` Manómetro

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_1.html) · `Hyd.Sensor.Manometer` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS252"></a>
#### FS252 · Differential pressure gauge

**Configurável** · Comparar duas leituras do circuito. Falta o mostrador diferencial único.

**O que falta fazer** · Lote B. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HMANO` Manómetro

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_2.html) · `Hyd.Sensor.DiffManometer` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS253"></a>
#### FS253 · Pressure indicator

**Parcial** · Sinalizar presença de pressão em vez de somente medir seu valor.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HMANO` Manómetro

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_3.html) · `Hyd.Sensor.PressureIndicator` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação | -0.1 ... 40 MPa | 3 |

<a id="FS254"></a>
#### FS254 · Analog pressure sensor

**Falta** · Converter pressão do óleo em sinal contínuo. Associar à ficha 430.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_4.html) · `Hyd.Proportional.PressureSensor` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima | -40 ... 40 MPa | 0 |
| Pressão máxima | -40 ... 40 MPa | 10 |
| Tensão em p1 | -100 ... 100 V | 0 |
| Tensão em p2 | -100 ... 100 V | 10 |

<a id="FS255"></a>
#### FS255 · Pressure switch, electronic

**Parcial** · Acrescentar ao pressostato saídas ajustáveis e canal analógico. Vincular à ficha 431.

**O que falta fazer** · Lote E. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HPRES` Pressostato hidráulico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_5.html) · `Hyd.Sensor.PressureSensor1A2D` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | 0 ... 40 MPa | 3 |
| Pressão de comutação 2 | 0 ... 40 MPa | 4 |
| Histerese | 0 ... 40 MPa | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | 0 ... 40 MPa | 3 |
| Pressão de comutação 2 | 0 ... 40 MPa | 4 |
| Histerese | 0 ... 40 MPa | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão mínima | 0 ... 40 MPa | 0 |
| Pressão máxima | 0 ... 40 MPa | 10 |
| Tensão em p1 | -100 ... 100 V | 0 |
| Tensão em p2 | -100 ... 100 V | 10 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 1 ... 300 V | 18 |

<a id="FS256"></a>
#### FS256 · Flow meter

**Falta** · Mostrar vazão instantânea e volume acumulado na linha de óleo.

**O que falta fazer** · Lote B. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_6.html) · `Hyd.Sensor.Flowmeter` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.001 |

<a id="FS257"></a>
#### FS257 · Flow meter

**Parcial** · Calcular vazão pelo giro de um motor ligado ao tacômetro.

**O que falta fazer** · Lote B. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `HMOTO` Motor hidráulico de dois sentidos

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_7.html) · `Hyd.Sensor.Flowmeter_2` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento volumétrico | 0.1 ... 5000 cm3 | 8.2 |
| Atrito | 0.001 ... 100 N.m.s/rad | 0.0108 |
| Momento de inércia | 0.0001 ... 10 kg.m2 | 0.0001 |
| Vazamento | 0 ... 10 l/(min.bar) | 0.0126 |
| Pulsos por volta | 0 ... 20 | 3 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido da vazão | Ignorar, Considerar | Ignorar |
| Vazão mínima | -500 ... 500 l/min | 0 |
| Vazão máxima | -500 ... 500 l/min | 10 |
| Tensão em q1 | -100 ... 100 V | 0 |
| Tensão em q2 | -100 ... 100 V | 10 |

<a id="FS258"></a>
#### FS258 · Analog flow meter

**Falta** · Fornecer sinal elétrico proporcional à vazão de óleo. Vincular à ficha 433.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p2_1_1_11_8.html) · `Hyd.Proportional.FlowSensor` · [Ensaio da família](#f-p2_1_1_11) · [Matriz](Lista.md#p2_1_1_11)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido da vazão | Ignorar, Considerar | Ignorar |
| Vazão mínima | -500 ... 500 l/min | 0 |
| Vazão máxima | -500 ... 500 l/min | 10 |
| Tensão em q1 | -100 ... 100 V | 0 |
| Tensão em q2 | -100 ... 100 V | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência hidráulica | 1e-6 ... 1000 bar.min2/l2 | 0.001 |

<a id="f-p3_1_1"></a>
## Eletrotécnica e eletrônica

[Voltar ao plano](README.md)

<a id="f-p3_1_1_1"></a>
### Alimentações

**Ensaio sugerido**  
Abrir uma fase ou o retorno. Testar polaridade, independência entre neutro e PE e retirada de energia.

<a id="FS259"></a>
#### FS259 · Constant voltage source

**Parcial** · Manter tensão constante sob carga. O núcleo usa potenciais discretos.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3010` Alimentação CC Bipolar (+ / -) · `3019` Bateria CC

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_1.html) · `ET.Source.ConstantVoltage` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 0 ... 400 V | 12 |

**Falhas para ensaiar**

- Tensão incorreta

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 0 ... 400 V | 0 |

<a id="FS260"></a>
#### FS260 · Potential

**Parcial** · Definir tensão referida à massa. Falta referência analógica livre.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3008` Alimentação CC Positivo (+) · `3009` Alimentação CC Negativo (-)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_2.html) · `ET.Source.Pot` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | -400 ... 400 V | 5 |

<a id="FS261"></a>
#### FS261 · Potential/Terminal

**Parcial** · Alternar entre terminal passivo e potencial de alimentação.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `4011` Borne Quadrado (1P) · `4012` Borne Redondo (1P) · `3008` Alimentação CC Positivo (+)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_3.html) · `ET.Source.LineOrPotential` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Conectado ao potencial | — | Verdadeiro |
| Tensão | 0 ... 400 V | 12 |
| Ligado | — | Verdadeiro |

**Falhas para ensaiar**

- Tensão incorreta

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 0 ... 400 V | 0 |

<a id="FS262"></a>
#### FS262 · Ground

**Falta** · Estabelecer o zero do cálculo elétrico. Distinguir da proteção PE.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_4.html) · `ET.Source.Ground` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS263"></a>
#### FS263 · Three-phase alternator

**Parcial** · Gerar três fases defasadas. Falta o modelo eletromecânico do alternador.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3004` Alimentação Trifásica (L1+L2+L3)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_5.html) · `ET.Source.ThreePhaseAlternator` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.01 ... 1000 Hz | 50 |
| Tensão de fase | 0 ... 400 V | 7 |

<a id="FS264"></a>
#### FS264 · Connector panel

**Configurável** · Compor painel de terminais por polos independentes.

**O que falta fazer** · Lote C. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `4015` Régua de Bornes (2P) · `4016` Régua de Bornes (3P) · `4017` Régua de Bornes (4P)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_6.html) · `ET.Misc.DistributorPlateA1A2E1E2` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS265"></a>
#### FS265 · DC power supply

**Direto** · Retificar a alimentação monofásica e fornecer polos CC quando houver CA.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3014` Fonte de Alimentação CA/CC Monofásica

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_14.html) · `ET.Source.AC_DC_Transformer` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz mínima | 10 ... 400 V | 90 |
| Frequência CA mínima | 10 ... 100 Hz | 30 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão CC | 0 ... 400 V | 12 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rendimento | 0.1 ... 1 | 0.9 |

<a id="FS266"></a>
#### FS266 · Phase conductor

**Direto** · Disponibilizar L1 na fonte trifásica.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3004` Alimentação Trifásica (L1+L2+L3) · `3006` Alimentação Trifásica + N (L1+L2+L3+N) · `3000` Alimentação Fase (L)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_8.html) · `ET.Source.L1` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |
| Defasagem | 0 ... 360 deg | 0 |

<a id="FS267"></a>
#### FS267 · Phase conductor

**Direto** · Disponibilizar L2 na fonte trifásica.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3004` Alimentação Trifásica (L1+L2+L3) · `3006` Alimentação Trifásica + N (L1+L2+L3+N)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_9.html) · `ET.Source.L2` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |
| Defasagem | 0 ... 360 deg | 120 |

<a id="FS268"></a>
#### FS268 · Phase conductor

**Direto** · Disponibilizar L3 na fonte trifásica.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3004` Alimentação Trifásica (L1+L2+L3) · `3006` Alimentação Trifásica + N (L1+L2+L3+N)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_10.html) · `ET.Source.L3` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0 ... 400 V | 230 |
| Frequência | 1 ... 100 Hz | 50 |
| Defasagem | 0 ... 360 deg | 240 |

<a id="FS269"></a>
#### FS269 · Neutral conductor

**Direto** · Disponibilizar o neutro como retorno da rede.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3001` Alimentação Neutro (N)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_11.html) · `ET.Source.N` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS270"></a>
#### FS270 · Protective earth conductor

**Direto** · Conectar o condutor de proteção ao PE.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3002` Proteção Terra (PE) · `3015` Alimentação Proteção (PE Barra)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_12.html) · `ET.Source.PE` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS271"></a>
#### FS271 · Plug and socket

**Parcial** · Representar conexão destacável entre plugue e tomada. Conferir separação em operação.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3020` Tomada de Corrente (Schuko 2P+T)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_13.html) · `ET.Protection.PlugAndSocket` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Conectado | — | Verdadeiro |

**Falhas para ensaiar**

- Interrupção da corrente
- Resistência alterada
- Curto à massa

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 100 |

<a id="FS273"></a>
#### FS273 · Transformer DC/DC

**Falta** · Converter tensão contínua em outra tensão contínua.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_15.html) · `ET.Source.DC_DC_Transformer1I1O` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 0.1 ... 400 V | 5 |

<a id="FS274"></a>
#### FS274 · Generator (Pulse Width Modulation)

**Parcial** · Gerar pulsos com frequência e razão cíclica controladas. Conferir ajuste em marcha.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9015` Gerador de Pulsos

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_1_16.html) · `ET.Source.PulseWidthGenerator1I1O` · [Ensaio da família](#f-p3_1_1_1) · [Matriz](Lista.md#p3_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.01 ... 10000 Hz | 1 |
| Razão cíclica | 0 ... 100 % | 50 |
| Amplitude | 0 ... 400 V | 5 |

<a id="f-p3_1_1_2"></a>
### Passivos

**Ensaio sugerido**  
Para elementos lineares, comparar com uma rede série e uma paralela calculadas à parte. Para armazenamento, conferir o transitório.

<a id="FS275"></a>
#### FS275 · Resistor

**Parcial** · Representar carga resistiva. Falta resolver tensão e corrente em redes arbitrárias.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1050` Resistência de Potência (1P)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_1.html) · `ET.Basic.Resistor` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 100 |

**Falhas para ensaiar**

- Resistência alterada
- Interrupção da corrente

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 100 |

<a id="FS276"></a>
#### FS276 · Resistor, temperature-dependent (NTC)

**Falta** · Diminuir resistência com o aumento da temperatura.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_2.html) · `ET.Basic.ResistorNTC2` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura ambiente | -40 ... 140 °C | 22 |
| Resistência 1 a −40 °C | 1 ... 1E7 Ohm | 147560 |
| Resistência 2 a 0 °C | 1 ... 1E7 Ohm | 15040 |
| Resistência 3 a 20 °C | 1 ... 1E7 Ohm | 5855 |
| Resistência 4 a 120 °C | 1 ... 1E7 Ohm | 187.9 |
| Constante térmica de tempo | 0.001 ... 1000 s | 15 |
| Fator de dissipação | 1e-5 ... 1 W/K | 0.0156 |

<a id="FS277"></a>
#### FS277 · Resistor, temperature-dependent (PTC)

**Falta** · Aumentar resistência com o aquecimento.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_3.html) · `ET.Basic.ResistorPTC` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura ambiente | -40 ... 140 °C | 22 |
| Constante térmica de tempo | 0.001 ... 1000 s | 5 |
| Fator de dissipação | 1e-5 ... 1 W/K | 7.5e-4 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura de referência | -80 ... 300 °C | -40 |
| Resistência de referência | 1 ... 1E7 Ohm | 105 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura de referência | -80 ... 300 °C | 20 |
| Resistência de referência | 1 ... 1E7 Ohm | 63 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura de referência | -80 ... 300 °C | 80 |
| Resistência de referência | 1 ... 1E7 Ohm | 22000 |

<a id="FS278"></a>
#### FS278 · Resistor, voltage-dependent (VDR)

**Falta** · Fazer a resistência depender da tensão aplicada.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_4.html) · `ET.Basic.ResistorVDR` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS279"></a>
#### FS279 · Resistor, light-dependent (LDR)

**Falta** · Alterar resistência de acordo com a iluminação.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_5.html) · `ET.Basic.ResistorLDR` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Intensidade luminosa | 0 ... 100 % | 0 |
| Resistência mínima | 1 ... 1E6 Ohm | 183 |
| Resistência máxima | 1 ... 1E6 Ohm | 34324 |

<a id="FS280"></a>
#### FS280 · Light-dependent resistor (LDR) with lamp

**Falta** · Acoplar intensidade da lâmpada à resistência do LDR.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_6.html) · `ET.Group.LampLDR` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 2.4 |
| Razão R fria / R quente | 0.001 ... 1000 | 0.1 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Cobertura | 0 ... 1 | 0 |
| Resistência mínima | 1 ... 1E6 Ohm | 176.5 |
| Resistência máxima | 1 ... 1E6 Ohm | 2333.3 |

<a id="FS281"></a>
#### FS281 · Fuse

**Direto** · Interromper o ramo por fusão. Validar separadamente a curva tempo × corrente.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `5000` Fusível 1P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_7.html) · `ET.Protection.Fuse` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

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

<a id="FS282"></a>
#### FS282 · Potentiometer

**Falta** · Ajustar a divisão de tensão pela posição do cursor.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_8.html) · `ET.Basic.Potentiometer` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição do cursor | 0 ... 100 % | 0 |
| Resistência | 1E-4 ... 100000 kOhm | 1 |
| Resistência de proteção | 1E-6 ... 1000 Ohm | 1e-6 |

**Falhas para ensaiar**

- Resistência alterada
- Posição incorreta

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 10 |
| Posição do cursor | 0 ... 100 % | 50 |

<a id="FS283"></a>
#### FS283 · Double potentiometer

**Falta** · Vincular dois divisores ao mesmo eixo.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_9.html) · `ET.Group.Potentiometer2x` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição do cursor | 0 ... 100 % | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1E-4 ... 100000 kOhm | 1 |
| Resistência de proteção | 1E-6 ... 1000 Ohm | 1e-6 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1E-4 ... 100000 kOhm | 1 |
| Resistência de proteção | 1E-6 ... 1000 Ohm | 1e-6 |

<a id="FS284"></a>
#### FS284 · Capacitor

**Falta** · Armazenar carga elétrica e responder a variações de tensão.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_10.html) · `ET.Basic.Capacitor` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Capacitância | 1E-4 ... 1E7 uF | 1 |

<a id="FS285"></a>
#### FS285 · Capacitor, polarized

**Falta** · Acrescentar polaridade ao capacitor e tratar ligação invertida.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_11.html) · `ET.Basic.CapacitorPol` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Capacitância | 1E-4 ... 1E7 uF | 1 |

<a id="FS286"></a>
#### FS286 · Coil

**Falta** · Armazenar energia magnética e reagir à variação de corrente.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_12.html) · `ET.Basic.Inductor` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Indutância | 1E-3 ... 1E4 mH | 100 |

<a id="FS287"></a>
#### FS287 · Transformer

**Parcial** · Transferir CA entre enrolamentos. Validar a relação de transformação sob carga.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3012` Transformador Monofásico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_2_13.html) · `ET.Basic.Transformer` · [Ensaio da família](#f-p3_1_1_2) · [Matriz](Lista.md#p3_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Indutância 1 | 1E-3 ... 1E4 mH | 595 |
| Espiras 1 | 1E-3 ... 5E4 | 600 |
| Espiras 2 | 1E-3 ... 5E4 | 200 |
| Coeficiente de acoplamento | 0 ... 1 | 0.9 |

<a id="f-p3_1_1_3"></a>
### Semicondutores

**Ensaio sugerido**  
Ensaiar polaridade direta e inversa, controle e saturação. Confrontar a curva com uma referência independente.

<a id="FS288"></a>
#### FS288 · 1N4007, Diode

**Parcial** · Conduzir no sentido direto. Falta curva específica do 1N4007.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `3016` Diodo Semicondutor

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_1.html) · `ET.Semiconductor.Diode_1N4007` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Tensão de referência | 0.1 ... 100 V | 0.7 |
| Corrente de referência | 1 ... 10000 mA | 12.6 |
| Resistência em série | 0.001 ... 1000 Ohm | 0.0341512 |
| Corrente de saturação | 1e-15 ... 100 A | 7.02767e-9 |

<a id="FS289"></a>
#### FS289 · LED, red

**Falta** · LED vermelho · Relacionar luz à corrente e à polaridade.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_2.html) · `ET.Semiconductor.LED_red` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Tensão de referência | 0.1 ... 100 V | 2 |
| Corrente de referência | 1 ... 10000 mA | 25 |
| Resistência em série | 0.001 ... 1000 Ohm | 9 |
| Corrente de saturação | 1e-15 ... 100 A | 1e-12 |

<a id="FS290"></a>
#### FS290 · LED, green

**Falta** · LED verde · Relacionar luz à corrente e à polaridade.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_3.html) · `ET.Semiconductor.LED_green` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Tensão de referência | 0.1 ... 100 V | 2.2 |
| Corrente de referência | 1 ... 10000 mA | 30 |
| Resistência em série | 0.001 ... 1000 Ohm | 9 |
| Corrente de saturação | 1e-15 ... 100 A | 1e-12 |

<a id="FS291"></a>
#### FS291 · LED, blue

**Falta** · LED azul · Relacionar luz à corrente e à polaridade.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_4.html) · `ET.Semiconductor.LED_blue` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência máxima | 0.1 ... 100000 W | 1000 |
| Tensão de referência | 0.1 ... 100 V | 4 |
| Corrente de referência | 1 ... 10000 mA | 35 |
| Resistência em série | 0.001 ... 1000 Ohm | 12.5 |
| Corrente de saturação | 1e-15 ... 100 A | 1e-12 |

<a id="FS292"></a>
#### FS292 · LED, red or green

**Falta** · LED bicolor · Relacionar luz à corrente e à polaridade.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_5.html) · `ET.Semiconductor.LED_green_red` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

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

<a id="FS293"></a>
#### FS293 · Z-diode

**Falta** · Regular tensão em ruptura reversa.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_6.html) · `ET.Semiconductor.ZDiode` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de referência | 0.1 ... 100 V | 0.7 |
| Corrente de referência | 1 ... 10000 mA | 9 |
| Corrente de saturação | 1e-10 ... 100 A | 1e-10 |
| Tensão Zener | 0.1 ... 100 V | 10 |
| Corrente na tensão Zener | 1 ... 10000 mA | 15 |

<a id="FS294"></a>
#### FS294 · BC140, NPN transistor

**Falta** · Controlar a corrente de coletor pela base de um NPN.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_7.html) · `ET.Semiconductor.NPN_BC140` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho direto de corrente | 0.1 ... 1000 | 120 |
| Ganho reverso de corrente | 0.1 ... 1000 | 1 |
| Corrente de saturação | 1e-16 ... 1e-3 A | 8.81138e-14 |
| Tensão Early direta | 1 ... 1000 V | 64 |

<a id="FS295"></a>
#### FS295 · BC160, PNP transistor

**Falta** · Modelar ganho e polaridades do PNP.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_8.html) · `ET.Semiconductor.PNP_BC160` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho direto de corrente | 0.1 ... 1000 | 230 |
| Ganho reverso de corrente | 0.1 ... 1000 | 1 |
| Corrente de saturação | 1e-16 ... 1e-3 A | 8.81138e-14 |
| Tensão Early direta | 1 ... 1000 V | 64 |

<a id="FS296"></a>
#### FS296 · 2N3819, N-channel JFET transistor

**Falta** · Controlar a corrente do JFET pela tensão da junção de porta. Canal N.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_9.html) · `ET.Semiconductor.NJFET_2N3819` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de limiar | -20 ... 0 V | -3 |
| Parâmetro de transcondutância | 1e-6 ... 1e-1 A/V2 | 1.304e-3 |
| Modulação do comprimento do canal | 1e-6 ... 1e-1 1/V | 2.25e-3 |

<a id="FS297"></a>
#### FS297 · 2N3820, P-channel JFET transistor

**Falta** · Controlar a corrente do JFET pela tensão da junção de porta. Canal P.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_10.html) · `ET.Semiconductor.PJFET_2N3820` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de limiar | 0 ... 20 V | 2.5 |
| Parâmetro de transcondutância | 1e-6 ... 1e-1 A/V2 | 1.271e-3 |
| Modulação do comprimento do canal | 1e-6 ... 1e-1 1/V | 0.04 |

<a id="FS298"></a>
#### FS298 · BUZ10, N-channel MOSFET transistor

**Falta** · Simular o MOSFET de canal N com limiar e resistência de condução.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_11.html) · `ET.Semiconductor.BUZ10` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS299"></a>
#### FS299 · BS250, P-channel MOSFET transistor

**Falta** · Controlar um MOSFET de canal P pela tensão de porta. Conferir o sentido das correntes e a polaridade de comando.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_12.html) · `ET.Semiconductor.BS250` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS300"></a>
#### FS300 · Unijunction transistor

**Falta** · Disparar o transistor unijunção pela tensão do emissor.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_13.html) · `ET.Semiconductor.UJT` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS301"></a>
#### FS301 · Thyristor

**Falta** · Disparar por porta e manter condução acima da corrente de sustentação.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_14.html) · `ET.Semiconductor.Thyristor` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS302"></a>
#### FS302 · Diac

**Falta** · Conduzir nos dois sentidos ao ultrapassar a tensão de disparo.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_15.html) · `ET.Semiconductor.Diac` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS303"></a>
#### FS303 · Triac

**Falta** · Controlar os dois semiciclos da CA por pulsos de porta.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_16.html) · `ET.Semiconductor.Triac` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS304"></a>
#### FS304 · Photodiode

**Falta** · Converter luz incidente em corrente elétrica.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_17.html) · `ET.Semiconductor.Photodiode` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Iluminância | 0 ... 100000 lx | 0 |
| Corrente de escuro | 1e-6 ... 1000 uA | 1e-3 |
| Corrente de curto a 100 lx | 0.001 ... 1000 uA | 2 |

<a id="FS305"></a>
#### FS305 · Photodiode with lamp

**Falta** · Acoplar o fluxo luminoso da lâmpada à fotocorrente.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_18.html) · `ET.Group.LampPhotodiode` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 2.4 |
| Razão R fria / R quente | 0.001 ... 1000 | 0.1 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Cobertura | 0 ... 1 | 0 |
| Corrente de escuro | 1e-6 ... 1000 uA | 1e-3 |
| Corrente de curto a 100 lx | 0.001 ... 1000 uA | 10 |

<a id="FS306"></a>
#### FS306 · Operational amplifier

**Falta** · Amplificar a diferença entre entradas com limites internos.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_19.html) · `ET.Semiconductor.OpAmp3` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modelo físico | Modelo linear, Modelo não linear | Modelo não linear |
| Ganho em malha aberta | 1 ... 1e7 | 200000 |
| Resistência de entrada | 0.001 ... 1e3 MOhm | 6.3 |
| Resistência de saída | 1 ... 1000 Ohm | 10 |
| Tensão máxima | -400 ... 400 V | 15 |
| Tensão mínima | -400 ... 400 V | -15 |
| Limite superior de controle | 1 ... 100 % | 92 |
| Limite inferior de controle | 1 ... 100 % | 83 |
| Tensão de desvio | -10 ... 10 V | 0 |
| Taxa máxima de variação | 0.01 ... 100000 V/us | 0.5 |

<a id="FS307"></a>
#### FS307 · Operational amplifier with power supply pins

**Falta** · Modelar a saturação do amplificador conforme os dois trilhos de alimentação.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_3_20.html) · `ET.Semiconductor.OpAmp4` · [Ensaio da família](#f-p3_1_1_3) · [Matriz](Lista.md#p3_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modelo físico | Modelo linear, Modelo não linear | Modelo não linear |
| Ganho em malha aberta | 1 ... 1e7 | 200000 |
| Resistência de entrada | 0.001 ... 1e3 MOhm | 6.3 |
| Resistência de saída | 1 ... 1000 Ohm | 10 |
| Limite superior de controle | 1 ... 100 % | 92 |
| Limite inferior de controle | 1 ... 100 % | 83 |
| Tensão de desvio | -10 ... 10 V | 0 |
| Taxa máxima de variação | 0.01 ... 100000 V/us | 0.5 |

<a id="f-p3_1_1_4"></a>
### Medição e sensores

**Ensaio sugerido**  
Comparar a leitura em uma fonte e carga conhecidas. Alterar a escala e testar sinal nulo.

<a id="FS308"></a>
#### FS308 · Ohmmeter

**Falta** · Medir a resistência equivalente entre dois pontos.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_1.html) · `ET.Sensor.OhmMeter` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 0.1 ... 9 V | 9 |
| Resistor em série | 1 ... 1000 kOhm | 47 |

<a id="FS309"></a>
#### FS309 · Oscilloscope

**Falta** · Mostrar formas de onda por canal, base de tempo e disparo.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_2.html) · `ET.Sensor.Oscilloscope` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1E-3 ... 10 MOhm | 10 |

<a id="FS310"></a>
#### FS310 · Power factor meter

**Falta** · Calcular e mostrar a relação entre potência ativa e aparente.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_3.html) · `ET.Sensor.PowerFactorMeter` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS311"></a>
#### FS311 · Wattmeter

**Falta** · Medir potência ativa combinando tensão e corrente.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_4.html) · `ET.Sensor.WattMeter` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Intervalo de tempo | 0.001 ... 100 s | 0.1 |

<a id="FS312"></a>
#### FS312 · Wattmeter (3 phases)

**Falta** · Medir e somar a potência ativa das três fases.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_5.html) · `ET.Sensor.WattMeter3Lines` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Intervalo de tempo | 0.001 ... 100 s | 0.1 |

<a id="FS313"></a>
#### FS313 · Pressure sensor

**Falta** · Fazer a resistência depender da força aplicada. Os detectores nativos apenas comutam.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_6.html) · `ET.Basic.PressureSensor` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força externa | 0 ... 10000 N | 0 |
| Área | 0.01 ... 1000 cm2 | 0.25 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Força externa mínima | 0 ... 10000 N | 0 |
| Força externa máxima | 1e-3 ... 10000 N | 1 |
| Resistência em F mín. | 1 ... 1e5 kOhm | 900 |
| Resistência em F máx. | 1 ... 1e5 kOhm | 11.1 |

<a id="FS314"></a>
#### FS314 · Hot-film air-mass meter

**Falta** · Converter vazão mássica de ar em sinal do sensor de filme quente.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_7.html) · `ET.Basic.ResistorHFM` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Fluxo de ar | 0 ... 1 | 0 |

<a id="FS315"></a>
#### FS315 · Knock sensor

**Falta** · Detectar vibração de detonação e gerar resposta elétrica.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_8.html) · `ET.Sensor.KnockSensor` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS316"></a>
#### FS316 · Reluctance speed sensor

**Falta** · Produzir tensão de velocidade pela passagem dos dentes do rotor.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_9.html) · `Automotive.Sensor.ReluctanceSpeedSensor` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | -8000 ... 8000 1/min | 0 |
| Posição da roda | 0 ... 360 deg | 0 |

<a id="FS317"></a>
#### FS317 · Hall sensor

**Falta** · Converter campo magnético em sinal pelo efeito Hall.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_4_10.html) · `Automotive.Sensor.Hallsensor` · [Ensaio da família](#f-p3_1_1_4) · [Matriz](Lista.md#p3_1_1_4)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rotação | -8000 ... 8000 1/min | 0 |
| Posição da roda | 0 ... 360 deg | 0 |
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 1000 W | 0.1 |

<a id="f-p3_1_1_5"></a>
### Comando e proteção

**Ensaio sugerido**  
Conferir polos antes e após manobra, disparo, rearme e continuidade do neutro onde aplicável.

<a id="FS318"></a>
#### FS318 · Switch-disconnector, 4 poles

**Direto** · Comutar e reter quatro contatos simultaneamente.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `2005` Interruptor de Potência Tetrapolar (4P)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_1.html) · `ET.Switch.MakeSwitchManualDetent4x` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS319"></a>
#### FS319 · Rotary cam switch, 5 poles

**Parcial** · Configurar a tabela de cinco contatos em três posições.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8020` Chave Seletora 3 Posições (I-0-II) · `8021` Chave Seletora 3 Posições (I-II-III)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_2.html) · `ET.Switch.RotaryCamSwitch5x` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 1, 2, 3 | 2 |

<a id="FS320"></a>
#### FS320 · Circuit breaker

**Direto** · Interromper o circuito unipolar quando a proteção atua.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `6010` Disjuntor Termomagnético 1P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_3.html) · `ET.Switch.CircuitBreakerSimple` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente nominal | 0.1 ... 100 A | 4 |
| Curva de atuação | B, C | B |
| Temperatura de disparo | 50 ... 150 °C | 80 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Múltiplo da corrente nominal | 1.5 ... 10 | 2 |
| Tempo de disparo | 0.1 ... 100 s | 30 |

<a id="FS321"></a>
#### FS321 · Circuit breaker three phase

**Direto** · Abrir conjuntamente as três fases no disparo.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `6009` Disjuntor Termomagnético 3P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_4.html) · `ET.Switch.CircuitBreakerSimpleThreePhase` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente nominal | 0.1 ... 100 A | 10 |
| Curva de atuação | B, C | B |
| Temperatura de disparo | 50 ... 150 °C | 80 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Múltiplo da corrente nominal | 1.5 ... 10 | 2 |
| Tempo de disparo | 0.1 ... 100 s | 30 |

<a id="FS322"></a>
#### FS322 · Motor circuit breaker

**Direto** · Proteger e seccionar a alimentação do motor trifásico.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `6003` Disjuntor-Motor Guardamotor 3P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_5.html) · `ET.Switch.MotorCircuitBreaker` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente nominal | 0.1 ... 100 A | 0.5 |
| Temperatura de disparo | 50 ... 150 °C | 80 |

<a id="FS323"></a>
#### FS323 · Motor protection relay

**Direto** · Disparar o térmico e transferir o estado aos contatos auxiliares.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `6007` Relé Térmico de Sobrecarga 3P · `8016` Contato Auxiliar Relé Térmico NA (97-98) · `8017` Contato Auxiliar Relé Térmico NF (95-96)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_6.html) · `ET.Switch.MotorProtectionRelay` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente nominal | 0.1 ... 100 A | 0.5 |
| Temperatura de disparo | 50 ... 150 °C | 80 |

<a id="FS324"></a>
#### FS324 · Safety relay PNOZ

**Falta** · Supervisionar canais, realimentação e rearme. Especificar o modelo e as entradas da variante necessária.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_7.html) · `ET.Switch.SafetyRelay_PNOZ_S4` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de operação | Partida automática ou manual, Rearme monitorado por borda de descida, Rearme monitorado por borda de subida | Partida automática ou manual |
| Tensão mínima | 0.1 ... 100 V | 21.6 |

<a id="FS325"></a>
#### FS325 · RCD (Residual-current device)

**Parcial** · Disparar o DR por fuga para PE. Validar os valores de sensibilidade e de tempo.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `6005` Disjuntor Diferencial Residual DR I+N (2P) · `6006` Disjuntor Diferencial Residual DR III+N (4P)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_5_8.html) · `ET.Switch.RCD_4Lines` · [Ensaio da família](#f-p3_1_1_5) · [Matriz](Lista.md#p3_1_1_5)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo | A, B | B |
| Corrente diferencial nominal | 1 ... 100000 mA | 30 |
| Frequência da rede | 30 ... 100 Hz | 50 |

**Falhas para ensaiar**

- Ausência de disparo
- Disparo permanente

<a id="f-p3_1_1_6"></a>
### Comando automotivo

**Ensaio sugerido**  
Montar uma tabela de posições e saídas. Testar combinações proibidas e comportamento ao desligar a ignição.

<a id="FS326"></a>
#### FS326 · Configurable switch

**Parcial** · Programar combinações de contatos por posição. A paleta cobre arranjos fixos.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8020` Chave Seletora 3 Posições (I-0-II) · `8021` Chave Seletora 3 Posições (I-II-III) · `8011` Chave Seletora / Interruptor Comutador (CON/COM Switch)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_1.html) · `Automotive.Switch.SwitchConfigurable` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS327"></a>
#### FS327 · Ignition-starter switch

**Falta** · Comutar acessórios, ignição e partida com retorno da chave.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_2.html) · `Automotive.Switch.IgnitionStarterSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0, 1, 2 | 0 |

<a id="FS328"></a>
#### FS328 · Light switch

**Falta** · Interligar as quatro seções do comando das luzes veiculares.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_3.html) · `Automotive.Switch.LightSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0, 1, 2 | 0 |

<a id="FS329"></a>
#### FS329 · Fog light switch

**Falta** · Interligar mecanicamente as posições da chave de neblina.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_4.html) · `Automotive.Switch.FogLightSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0, 1, 2 | 0 |

<a id="FS330"></a>
#### FS330 · Warning light switch

**Falta** · Selecionar a alimentação conjunta das luzes de advertência.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_5.html) · `Automotive.Switch.WarningLightSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0, 1 | 0 |
| Tensão nominal da lâmpada | 0.1 ... 400 V | 12 |
| Potência nominal da lâmpada | 0.1 ... 1000 W | 0.1 |

<a id="FS331"></a>
#### FS331 · Wiper switch

**Falta** · Comandar modos e velocidades do limpador de para-brisa.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_6.html) · `Automotive.Switch.WiperSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Posição | 0, J, 1, 2 | 0 |

<a id="FS332"></a>
#### FS332 · Thermal switch

**Falta** · Comutar contatos por temperatura e histerese. Um estágio.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_7.html) · `ET.Switch.ThermalMakeSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura ambiente | -40 ... 140 °C | 22 |
| Temperatura de disparo | -40 ... 140 °C | 40 |
| Histerese | 0 ... 20 °C | 0 |

<a id="FS333"></a>
#### FS333 · Thermal switch, 2 stages

**Falta** · Comutar contatos por temperatura e histerese. Dois estágios.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_8.html) · `ET.Switch.ThermalSwitch2Stages` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura ambiente | -40 ... 140 °C | 22 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura de disparo | -40 ... 140 °C | 60 |
| Histerese | 0 ... 20 °C | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Temperatura de disparo | -40 ... 140 °C | 100 |
| Histerese | 0 ... 20 °C | 0 |

<a id="FS334"></a>
#### FS334 · Pressure switch, automotive specific

**Parcial** · Adaptar o sinal e o comportamento do pressostato à aplicação automotiva.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7576` Pressostato / Vacuostato Eletrônico NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_9.html) · `ET.Sensor.PseudoPressureSwitch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de entrada | -1 ... 1000 bar | 0 |
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Pressão de comutação 1 | -1 ... 1000 bar | 30 |
| Pressão de comutação 2 | -1 ... 1000 bar | 40 |
| Histerese | 0 ... 1000 bar | 0 |

**Falhas para ensaiar**

- Sem comutação
- Comutação permanente
- Limiar incorreto

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Pressão de comutação 1 | -1 ... 1000 bar | 3 |
| Pressão de comutação 2 | -1 ... 1000 bar | 10 |
| Histerese | 0 ... 1000 bar | 0 |

<a id="FS335"></a>
#### FS335 · Control unit (Pulse Width Modulation)

**Falta** · Gerar e avaliar o comando PWM do módulo automotivo.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_6_10.html) · `Automotive.ControlUnit.PWM_switch` · [Ensaio da família](#f-p3_1_1_6) · [Matriz](Lista.md#p3_1_1_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.01 ... 100000 Hz | 10 |
| Razão cíclica | 0 ... 100 % | 50 |

<a id="f-p3_1_1_7"></a>
### Máquinas

**Ensaio sugerido**  
Conferir partida, perda de alimentação e inversão. Validar rotação e torque somente onde o modelo produzir essas grandezas.

<a id="FS336"></a>
#### FS336 · Capacitor motor

**Falta** · Alimentar um motor com capacitor por dois bornes e obter torque no eixo. O monofásico genérico não identifica o capacitor.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Motor Monofásico. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_1.html) · `ET.Actuator.CapacitorMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 100 kW | 0.25 |
| Rotação | 1 ... 30000 1/min | 1400 |
| Tensão | 1 ... 10000 V | 230 |
| Frequência | 30 ... 100 Hz | 50 |
| Corrente | 0.01 ... 100 A | 1.86 |
| Capacitância de partida | 0.1 ... 100 uF | 25 |
| Capacitância permanente | 0.1 ... 100 uF | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido de giro | Direita, Esquerda | Direita |
| Torque externo | 0 ... 100 N.m | 0 |
| Rotação de comutação | 1 ... 100000 1/min | 1000 |

<a id="FS337"></a>
#### FS337 · Capacitor motor

**Falta** · Separar capacitores de trabalho e de partida e desligar o de partida pela chave centrífuga na rotação de corte.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Motor Monofásico 4 Fios (U1-U2 / Z1-Z2). A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_2.html) · `ET.Actuator.CapacitorMotor2` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 100 kW | 0.25 |
| Rotação | 1 ... 30000 1/min | 1400 |
| Tensão | 1 ... 10000 V | 230 |
| Frequência | 30 ... 100 Hz | 50 |
| Corrente | 0.01 ... 100 A | 1.86 |
| Capacitância de partida | 0.1 ... 100 uF | 25 |
| Capacitância permanente | 0.1 ... 100 uF | 10 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |
| Rotação de comutação | 1 ... 100000 1/min | 1000 |

<a id="FS338"></a>
#### FS338 · Three-phase current squirrel-cage asynchronous motor

**Parcial** · Converter alimentação trifásica em torque no eixo. Validar inversão de fases, escorregamento e resposta à carga.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1000` Motor Assíncrono Trifásico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_3.html) · `ET.Actuator.ThreePhaseSquirrelCageInductionMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação interna | Estrela, Triângulo | Triângulo |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.25 |
| Rotação | 1 ... 10000 1/min | 1350 |
| Fator de potência cos φ | 0.1 ... 0.99 | 0.78 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.77 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão T₀ / T nominal | 0.1 ... 10 | 1.35 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão TB / T nominal | 0.1 ... 10 | 1.58 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS339"></a>
#### FS339 · Three-phase current squirrel-cage asynchronous motor

**Parcial** · Ligar as três fases e acoplar o eixo à carga. Faltam os terminais adicionais da bancada elétrica.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1000` Motor Assíncrono Trifásico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_4.html) · `ET.Actuator.ThreePhaseSquirrelCageInductionMotor2` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação interna | Estrela, Triângulo | Triângulo |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.25 |
| Rotação | 1 ... 10000 1/min | 1350 |
| Fator de potência cos φ | 0.1 ... 0.99 | 0.78 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.77 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão T₀ / T nominal | 0.1 ... 10 | 1.35 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão TB / T nominal | 0.1 ... 10 | 1.58 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS340"></a>
#### FS340 · Three-phase current squirrel-cage asynchronous motor

**Parcial** · Expor os seis terminais dos enrolamentos para estrela ou triângulo. Conferir comutação e efeito da carga no eixo.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1001` Motor Trifásico 6 Terminais (Estrela-Triângulo)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_5.html) · `ET.Actuator.ThreePhaseSquirrelCageInductionMotor3` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação estrela ou triângulo (campo sem título) | Estrela, Triângulo | Triângulo |
| Potência | 0.001 ... 1000 kW | 0.25 |
| Rotação | 1 ... 10000 1/min | 1350 |
| Fator de potência cos φ | 0.1 ... 0.99 | 0.78 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.77 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão T₀ / T nominal | 0.1 ... 10 | 1.35 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão TB / T nominal | 0.1 ... 10 | 1.58 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS341"></a>
#### FS341 · Three-phase current squirrel-cage asynchronous motor

**Parcial** · Ligar o motor de três fases à bancada elétrica. Comparar a disposição das conexões com FS339 antes de criar outra variante.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1000` Motor Assíncrono Trifásico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_6.html) · `ET.Actuator.ThreePhaseSquirrelCageInductionMotor4` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação interna | Estrela, Triângulo | Triângulo |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.25 |
| Rotação | 1 ... 10000 1/min | 1350 |
| Fator de potência cos φ | 0.1 ... 0.99 | 0.78 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.77 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão T₀ / T nominal | 0.1 ... 10 | 1.35 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão TB / T nominal | 0.1 ... 10 | 1.58 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS342"></a>
#### FS342 · Synchronous motor

**Falta** · Sincronizar o rotor após a partida em gaiola. Ajustar a excitação CC e medir a corrente do estator em vazio.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_7.html) · `ET.Actuator.ThreePhaseSynchronousMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação interna | Estrela, Triângulo | Estrela |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 10000 1/min | 1500 |
| Fator de potência cos φ | 0.1 ... 1 | 0.97 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.66 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão máxima | 1 ... 10000 V | 150 |
| Corrente máxima | 0.1 ... 100 A | 0.95 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão If / If máx. | 0.01 ... 1 | 0.5 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS343"></a>
#### FS343 · Synchronous motor

**Falta** · Sincronizar com excitação CC e disponibilizar terminais adicionais para a bancada elétrica de ensaio.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_8.html) · `ET.Actuator.ThreePhaseSynchronousMotor2` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ligação interna | Estrela, Triângulo | Estrela |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 10000 1/min | 1500 |
| Fator de potência cos φ | 0.1 ... 1 | 0.97 |
| Tensão de linha | 1 ... 10000 V | 400 |
| Corrente de fase | 0.1 ... 100 A | 0.66 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão máxima | 1 ... 10000 V | 150 |
| Corrente máxima | 0.1 ... 100 A | 0.95 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão If / If máx. | 0.01 ... 1 | 0.5 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS344"></a>
#### FS344 · Universal motor

**Falta** · Alimentar o motor universal em série por dois bornes CA ou CC e acoplar a carga ao eixo.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_9.html) · `ET.Actuator.UniversalMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Dados característicos | CA, CC | CA |
| Potência | 0.001 ... 1000 kW | 0.2 |
| Rotação | 1 ... 30000 1/min | 3000 |
| Tensão | 1 ... 10000 V | 230 |
| Corrente eficaz | 0.01 ... 100 A | 3 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão U nominal CA / CC | 1 ... 10 | 1.643 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.5 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido de giro | Direita, Esquerda | Direita |
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS345"></a>
#### FS345 · Universal motor

**Falta** · Separar armadura A1–A2 de campo D1–D2 para ligação externa do motor universal. Prever conexão à bancada.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_10.html) · `ET.Actuator.UniversalMotor2` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Dados característicos | CA, CC | CA |
| Potência | 0.001 ... 1000 kW | 0.2 |
| Rotação | 1 ... 30000 1/min | 3000 |
| Tensão | 1 ... 10000 V | 230 |
| Corrente eficaz | 0.01 ... 100 A | 3 |
| Frequência | 30 ... 100 Hz | 50 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão U nominal CA / CC | 1 ... 10 | 1.643 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.5 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS346"></a>
#### FS346 · DC permanet-magnet motor

**Direto** · Acionar motor CC de ímã permanente e inverter o sentido pela polaridade.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `1006` Motor CC de Ímã Permanente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_11.html) · `ET.Actuator.DC_Motor_PermanentMagnet` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 30000 1/min | 2000 |
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.01 ... 100 A | 1.8 |
| Indutância | 0 ... 10 H | 0.01 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.1 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido de giro | Direita, Esquerda | Direita |
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS347"></a>
#### FS347 · DC separately excited motor

**Direto** · Alimentar separadamente campo e armadura e determinar sentido.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `1007` Motor CC de Excitação Independente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_12.html) · `ET.Actuator.DC_Motor_SeparatelyExcited` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Dados característicos | Máquina em derivação, Máquina série | Máquina em derivação |
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 30000 1/min | 2000 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.1 ... 100 A | 1.8 |
| Indutância | 1e-6 ... 10 H | 0.01 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.01 ... 100 A | 0.3 |
| Indutância | 1e-6 ... 10 H | 0.01 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.1 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS348"></a>
#### FS348 · DC series motor

**Parcial** · Adaptar ao campo em série com a armadura e validar o torque.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1007` Motor CC de Excitação Independente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_13.html) · `ET.Actuator.DC_SeriesMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 30000 1/min | 2000 |
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.01 ... 100 A | 1.9 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.7 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido de giro | Direita, Esquerda | Direita |
| Torque externo | 0 ... 100 N.m | 0 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Indutância | 1e-6 ... 10 H | 0.001 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Indutância | 1e-6 ... 10 H | 0.001 |

<a id="FS349"></a>
#### FS349 · DC shunt motor

**Parcial** · Ligar campo em paralelo e avaliar a relação entre velocidade e carga.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1007` Motor CC de Excitação Independente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_14.html) · `ET.Actuator.DC_ShuntMotor` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência | 0.001 ... 1000 kW | 0.3 |
| Rotação | 1 ... 30000 1/min | 2000 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.1 ... 100 A | 1.8 |
| Indutância | 1e-6 ... 10 H | 0.01 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | 1 ... 10000 V | 220 |
| Corrente | 0.01 ... 100 A | 0.3 |
| Indutância | 1e-6 ... 10 H | 0.01 |

**Ajustes de operação · bloco 4**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Razão n₀ / n nominal | 1.001 ... 100 | 1.1 |

**Ajustes de operação · bloco 5**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Sentido de giro | Direita, Esquerda | Direita |
| Torque externo | 0 ... 100 N.m | 0 |

<a id="FS350"></a>
#### FS350 · Engine test bench

**Falta** · Acoplar a carga ao eixo do motor, variar o torque e medir a resposta da máquina.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_15.html) · `ET.Actuator.EngineTestBench` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Variável controlada | Torque de frenagem, Torque motor, Rotação | Torque de frenagem |
| Torque | -100 ... 100 N.m | 0 |
| Rotação | -30000 ... 30000 1/min | 0 |
| Torque máximo | 0.1 ... 100 N.m | 100 |
| Momento de inércia | 1e-6 ... 10 kg.m2 | 0.0001 |

<a id="FS351"></a>
#### FS351 · Engine test bench (electrical part)

**Falta** · Instrumentar o lado elétrico da bancada. Medir potência ativa e aparente da máquina conectada.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_16.html) · `ET.Misc.DistributorPlateMTL1L2L3PE` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Intervalo de tempo | 0.001 ... 100 s | 0.1 |

<a id="FS352"></a>
#### FS352 · Generator

**Falta** · Modelar o alternador veicular, retificação e regulador de carga.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_17.html) · `Automotive.Misc.Generator` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0 ... 20 Hz | 0 |

<a id="FS353"></a>
#### FS353 · Starter motor with engagement relay

**Falta** · Combinar o solenoide de engate com a máquina de partida.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_18.html) · `Automotive.Actuator.Starter` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS354"></a>
#### FS354 · Wiper motor, one-stage

**Parcial** · Incluir a posição de estacionamento e a seleção de velocidade do limpador. Um estágio.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1006` Motor CC de Ímã Permanente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_19.html) · `Automotive.Actuator.WiperMotorOneStage` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS355"></a>
#### FS355 · Wiper motor, two-stage

**Parcial** · Incluir a posição de estacionamento e a seleção de velocidade do limpador. Dois estágios.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `1006` Motor CC de Ímã Permanente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_7_20.html) · `Automotive.Actuator.WiperMotorTwoStage` · [Ensaio da família](#f-p3_1_1_7) · [Matriz](Lista.md#p3_1_1_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p3_1_1_8"></a>
### Controle em circuito

**Ensaio sugerido**  
Excitar com degrau e rampa. Comparar resposta estática e temporal com o modelo matemático.

<a id="FS356"></a>
#### FS356 · Add3 element

**Falta** · Somar três sinais com os coeficientes definidos.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_1.html) · `ET.Controller.Add3Amplifier` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento em y | -5 ... 5 V | 0 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS357"></a>
#### FS357 · Derivation element

**Falta** · Calcular a derivada temporal do sinal de entrada.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_2.html) · `ET.Controller.ControllerDerivator` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho derivativo | 1 ... 1000 ms | 2 |
| Constante de tempo PT1 | 0.01 ... 100 ms | 0.8 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS358"></a>
#### FS358 · Proportional element

**Falta** · Aplicar ganho proporcional ao sinal de entrada.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_3.html) · `ET.Controller.ControllerGain` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho proporcional | 0 ... 1000 | 1 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS359"></a>
#### FS359 · Hysteresis element

**Falta** · Comutar com limiares distintos de subida e descida.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_4.html) · `ET.Controller.ControllerHysteresis` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Histerese | 0 ... 10 V | 0 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS360"></a>
#### FS360 · Integrator element

**Falta** · Integrar a entrada ao longo do tempo, preservando o estado.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_5.html) · `ET.Controller.ControllerIntegrator` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho integral | 1 ... 1000 1/s | 100 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS361"></a>
#### FS361 · PT1 element

**Falta** · Atrasar a resposta conforme ganho e constante de tempo de primeira ordem.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_6.html) · `ET.Controller.ControllerPT1` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Constante de tempo | 0.001 ... 1 s | 0.01 |
| Ganho proporcional | 0 ... 10 | 1 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS362"></a>
#### FS362 · PT2 element

**Falta** · Gerar resposta de segunda ordem com amortecimento.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_7.html) · `ET.Controller.ControllerPT2` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Constante de tempo | 1e-5 ... 1 s | 0.01 |
| Ganho proporcional | 0 ... 10 | 1 |
| Amortecimento | 1e-5 ... 1000 | 1 |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS363"></a>
#### FS363 · Difference amplifier

**Falta** · Amplificar a diferença ponderada de duas entradas.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_8.html) · `ET.Controller.DifferentialAmplifier` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="FS364"></a>
#### FS364 · Limiter

**Falta** · Conter o sinal entre limites inferior e superior.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_8_9.html) · `ET.Controller.ControllerLimiter` · [Ensaio da família](#f-p3_1_1_8) · [Matriz](Lista.md#p3_1_1_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de operação | Entrada \[-10 V..10 V\] —&gt; Saída \[0 V..10 V\], Entrada \[-10 V..10 V\] —&gt; Saída \[-10 V..10 V\], Entrada manual | Entrada \[-10 V..10 V\] —&gt; Saída \[0 V..10 V\] |
| Rendimento | 0 ... 1 | 0.9 |
| Tensão mínima de entrada | -400 ... 400 V | -10 |
| Tensão máxima de entrada | -400 ... 400 V | 10 |
| Tensão mínima de saída | -400 ... 400 V | -10 |
| Tensão máxima de saída | -400 ... 400 V | 10 |
| Tensão mínima | 0 ... 10 V | 1.5 |

<a id="f-p3_1_1_9"></a>
### Controle em blocos

**Ensaio sugerido**  
Repetir o ensaio do circuito equivalente com as mesmas entradas e conferir o sinal em cada porta.

<a id="FS365"></a>
#### FS365 · Add3 element

**Falta** · Em bloco de sinais. Somar três sinais com os coeficientes definidos.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_1.html) · `ET.Blocks.Add3Amplifier` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Deslocamento em y | -5 ... 5 V | 0 |

<a id="FS366"></a>
#### FS366 · Derivation element

**Falta** · Em bloco de sinais. Calcular a derivada temporal do sinal de entrada.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_2.html) · `ET.Blocks.ControllerDerivator` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho derivativo | 1 ... 1000 ms | 2 |
| Constante de tempo PT1 | 0.01 ... 100 ms | 0.8 |

<a id="FS367"></a>
#### FS367 · Proportional element

**Falta** · Em bloco de sinais. Aplicar ganho proporcional ao sinal de entrada.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_3.html) · `ET.Blocks.ControllerGain` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho proporcional | 0 ... 1000 | 1 |

<a id="FS368"></a>
#### FS368 · Hysteresis element

**Falta** · Em bloco de sinais. Comutar com limiares distintos de subida e descida.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_4.html) · `ET.Blocks.ControllerHysteresis` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Histerese | 0 ... 10 V | 0 |
| Tensão mínima na saída | -400 ... 400 V | -1 |
| Tensão máxima na saída | -400 ... 400 V | 1 |

<a id="FS369"></a>
#### FS369 · Integrator element

**Falta** · Em bloco de sinais. Integrar a entrada ao longo do tempo, preservando o estado.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_5.html) · `ET.Blocks.ControllerIntegrator` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Ganho integral | 1 ... 1000 1/s | 100 |

<a id="FS370"></a>
#### FS370 · PT1 element

**Falta** · Em bloco de sinais. Atrasar a resposta conforme ganho e constante de tempo de primeira ordem.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_6.html) · `ET.Blocks.ControllerPT1` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Constante de tempo | 0.001 ... 1 s | 0.01 |
| Ganho proporcional | 0 ... 10 | 1 |

<a id="FS371"></a>
#### FS371 · PT2 element

**Falta** · Em bloco de sinais. Gerar resposta de segunda ordem com amortecimento.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_7.html) · `ET.Blocks.ControllerPT2` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Constante de tempo | 1e-5 ... 1 s | 0.01 |
| Ganho proporcional | 0 ... 10 | 1 |
| Amortecimento | 1e-5 ... 1000 | 1 |

<a id="FS372"></a>
#### FS372 · Difference amplifier

**Falta** · Em bloco de sinais. Amplificar a diferença ponderada de duas entradas.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_8.html) · `ET.Blocks.DifferentialAmplifier` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS373"></a>
#### FS373 · Limiter

**Falta** · Em bloco de sinais. Conter o sinal entre limites inferior e superior.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_1_9_9.html) · `ET.Blocks.ControllerLimiter` · [Ensaio da família](#f-p3_1_1_9) · [Matriz](Lista.md#p3_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de operação | Entrada \[-10 V..10 V\] —&gt; Saída \[0 V..10 V\], Entrada \[-10 V..10 V\] —&gt; Saída \[-10 V..10 V\], Entrada manual | Entrada \[-10 V..10 V\] —&gt; Saída \[0 V..10 V\] |
| Tensão mínima de entrada | -400 ... 400 V | -10 |
| Tensão máxima de entrada | -400 ... 400 V | 10 |
| Tensão mínima de saída | -400 ... 400 V | -10 |
| Tensão máxima de saída | -400 ... 400 V | 10 |

<a id="f-p3_1_2"></a>
## Digital com sinais elétricos

[Voltar ao plano](README.md)

<a id="f-p3_1_2_1"></a>
### Portas e disparo

**Ensaio sugerido**  
Varrer a tabela-verdade e as tensões de transição entre níveis, incluindo histerese quando houver.

<a id="FS374"></a>
#### FS374 · AND

**Falta** · Ativar a saída quando todas as entradas estiverem ativas. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_1.html) · `Digital.Electric_IO.AND` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 60 |

<a id="FS375"></a>
#### FS375 · OR

**Falta** · Ativar a saída quando pelo menos uma entrada estiver ativa. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_2.html) · `Digital.Electric_IO.OR` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="FS376"></a>
#### FS376 · Inverter (NOT)

**Falta** · Inverter o estado lógico da entrada. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_3.html) · `Digital.Electric_IO.Inverter` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="FS377"></a>
#### FS377 · Schmitt trigger

**Falta** · Converter entrada em nível lógico por dois limiares com histerese.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_4.html) · `Digital.Electric_IO.SchmittTriggerInverting` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 2.1 |
| Tensão do nível alto | 0.1 ... 24 V | 2.4 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="FS378"></a>
#### FS378 · NAND

**Falta** · Negar a conjunção das entradas. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_5.html) · `Digital.Electric_IO.NAND` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 40 |

<a id="FS379"></a>
#### FS379 · NOR

**Falta** · Negar a disjunção das entradas. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_6.html) · `Digital.Electric_IO.NOR` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="FS380"></a>
#### FS380 · XOR

**Falta** · Indicar a diferença lógica entre duas entradas. Usar níveis de tensão.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_1_7.html) · `Digital.Electric_IO.XOR` · [Ensaio da família](#f-p3_1_2_1) · [Matriz](Lista.md#p3_1_2_1)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="f-p3_1_2_2"></a>
### Memória e pulsos

**Ensaio sugerido**  
Aplicar bordas distintas e verificar retenção, prioridade, reset e condição inicial.

<a id="FS381"></a>
#### FS381 · RS flip-flop

**Falta** · Memorizar o último comando de set ou reset.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_1.html) · `Digital.Electric_IO.RS_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS382"></a>
#### FS382 · RS flip-flop with inverted inputs

**Falta** · Memorizar com entradas S e R ativas em nível baixo.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_2.html) · `Digital.Electric_IO.RS_FlipflopWithInvertedInputs` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS383"></a>
#### FS383 · Synchronous RS flip-flop

**Falta** · Permitir set e reset somente com habilitação de relógio.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_3.html) · `Digital.Electric_IO.Synchronous_RS_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS384"></a>
#### FS384 · JK flip-flop, edge triggered

**Falta** · Avaliar J e K no flanco e manter ou alternar o estado.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_4.html) · `Digital.Electric_IO.JK_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS385"></a>
#### FS385 · JK flip-flop, edge triggered, K inverted

**Falta** · Avaliar J e K invertido no flanco.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_5.html) · `Digital.Electric_IO.JK_Flipflop_invK` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS386"></a>
#### FS386 · JK flip-flop with SET and RESET inputs, edge triggered

**Falta** · Acrescentar set e reset ao JK por borda.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_6.html) · `Digital.Electric_IO.IC06_74HC109` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 55 |

<a id="FS387"></a>
#### FS387 · JK MS flip-flop

**Falta** · Separar captura e transferência em dois estágios JK.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_7.html) · `Digital.Electric_IO.JK_MS_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS388"></a>
#### FS388 · D flip-flop

**Falta** · Memorizar a entrada D sob habilitação.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_8.html) · `Digital.Electric_IO.D_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS389"></a>
#### FS389 · D flip-flop, edge triggered

**Falta** · Amostrar D somente na borda do relógio.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_9.html) · `Digital.Electric_IO.D_Flipflop_edgeTriggered` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS390"></a>
#### FS390 · D flip-flop with CLR input

**Falta** · Apagar a memória D por CLR.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_10.html) · `Digital.Electric_IO.D_Flipflop_with_CLR` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS391"></a>
#### FS391 · D flip-flop with SET and CLR inputs

**Falta** · Forçar nível alto ou baixo por SET e CLR.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_11.html) · `Digital.Electric_IO.D_Flipflop_invCLR_SET` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS392"></a>
#### FS392 · T flip-flop

**Falta** · Alternar a saída com T habilitado.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_12.html) · `Digital.Electric_IO.T_Flipflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS393"></a>
#### FS393 · T flip-flop with RESET input

**Falta** · Alternar a saída e permitir reset.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_13.html) · `Digital.Electric_IO.T_Flipflop_withReset` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS394"></a>
#### FS394 · T flip-flop with inverted RESET input

**Falta** · Alternar e limpar por reset em nível baixo.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_14.html) · `Digital.Electric_IO.T_Flipflop_withInvertedReset` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS395"></a>
#### FS395 · T flip-flop with inverted SET input

**Falta** · Alternar e ativar por set em nível baixo.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_15.html) · `Digital.Electric_IO.T_Flipflop_withInvertedSet` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS396"></a>
#### FS396 · Positive edge-triggered monoflop

**Falta** · Gerar um pulso na borda de subida.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_16.html) · `Digital.Electric_IO.Monoflop` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0.001 ... 10000 ms | 10 |
| Redisparável | — | Falso |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS397"></a>
#### FS397 · Negative edge-triggered monoflop

**Falta** · Gerar um pulso na borda de descida.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_17.html) · `Digital.Electric_IO.MonoflopInvertedInput` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0.001 ... 10000 ms | 10 |
| Redisparável | — | Falso |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS398"></a>
#### FS398 · D flip-flop with SET and RESET inputs, edge triggered

**Falta** · Capturar D no flanco, com SET e RESET adicionais.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_2_18.html) · `Digital.Electric_IO.IC06_74HC74` · [Ensaio da família](#f-p3_1_2_2) · [Matriz](Lista.md#p3_1_2_2)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="f-p3_1_2_3"></a>
### Outras funções digitais

**Ensaio sugerido**  
Exercitar valores extremos, transporte, pulso, transbordamento e ordem dos bits.

<a id="FS399"></a>
#### FS399 · Bouncing changeover switch

**Parcial** · Simular o repique real de uma tecla comutadora.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8003` Botão Pulsador Comutador (CON)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_1.html) · `ET.Switch.ChangeoverSwitchBouncing` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS400"></a>
#### FS400 · Hex switch

**Falta** · Converter dezesseis posições em quatro bits.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_2.html) · `Digital.Electric_IO.HEX_switch` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Valor hexadecimal 0 a F | 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A, B, C, D, E, F | 0 |
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 1 |

<a id="FS401"></a>
#### FS401 · 7-segment display

**Falta** · Converter sinais de entrada no acionamento dos sete segmentos.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_3.html) · `Digital.Electric_IO.SevenSegmentDisplay` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

<a id="FS402"></a>
#### FS402 · Half adder

**Falta** · Somar dois bits e produzir resultado e transporte.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_4.html) · `Digital.Electric_IO.HalfAdder` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS403"></a>
#### FS403 · Full adder

**Falta** · Somar dois bits e o transporte de entrada.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_5.html) · `Digital.Electric_IO.FullAdder` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 50 |

<a id="FS404"></a>
#### FS404 · 4-bit full adder

**Falta** · Somar duas palavras de quatro bits com transporte.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_6.html) · `Digital.Electric_IO.BinaryFullAdder_4Bit` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 35 |

<a id="FS405"></a>
#### FS405 · 4-bit counter

**Falta** · Contar impulsos em quatro bits com retorno ao início da faixa.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_7.html) · `Digital.Electric_IO.CTR4` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 30 |

<a id="FS406"></a>
#### FS406 · 8-bit shift register, parallel-serial

**Falta** · Carregar oito bits em paralelo e enviá-los em série.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_8.html) · `Digital.Electric_IO.ShiftRegister_PISO_8Bit` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 55 |

<a id="FS407"></a>
#### FS407 · 8-bit shift register, serial-parallel

**Falta** · Receber oito bits em série e disponibilizá-los em paralelo.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p3_1_2_3_9.html) · `Digital.Electric_IO.ShiftRegister_SIPO_8Bit` · [Ensaio da família](#f-p3_1_2_3) · [Matriz](Lista.md#p3_1_2_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0.1 ... 24 V | 0.8 |
| Tensão do nível alto | 0.1 ... 24 V | 2 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão do nível baixo | 0 ... 24 V | 0 |
| Tensão do nível alto | 0.1 ... 24 V | 5 |
| Resistência | 0.1 ... 1000 Ohm | 45 |

<a id="f-p4_1_1"></a>
## Comandos elétricos IEC

[Voltar ao plano](README.md)

<a id="f-p4_1_1_1"></a>
### Alimentações e ligações

**Ensaio sugerido**  
Verificar a referência de 0 V, o positivo e o efeito de abrir um condutor. Nos geradores, conferir forma, frequência e amplitude.

<a id="FS408"></a>
#### FS408 · Electrical connection 0V

**Direto** · Estabelecer o retorno da alimentação CC.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct pol1.

**Peça própria** · `3009` Alimentação CC Negativo (-)

**Compatibilidade .ct** · `pol1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_1.html) · `ET.Source.Pot0V` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | -400 ... 400 V | 0 |

<a id="FS409"></a>
#### FS409 · Electrical connection 24V

**Direto** · Estabelecer o potencial positivo de comando. Conferir a referência de 24 V.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct pol2.

**Peça própria** · `3008` Alimentação CC Positivo (+)

**Compatibilidade .ct** · `pol2`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_2.html) · `ET.Source.Pot24V` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | -400 ... 400 V | 24 |

<a id="FS410"></a>
#### FS410 · Function generator

**Falta** · Gerar sinais contínuos, retangulares, senoidais e outros perfis de teste.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct Generator.

**Compatibilidade .ct** · `Generator`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_3.html) · `ET.Source.WaveformGenerator` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo de sinal | Retangular, Senoidal, Triangular, Constante, Perfil | Senoidal |
| Frequência | 0.01 ... 100000 Hz | 1 |
| Amplitude | 0 ... 400 V | 5 |
| Deslocamento em y | -400 ... 400 V | 0 |
| Tensão mínima | -400 ... 400 V | -400 |
| Tensão máxima | -400 ... 400 V | 400 |

<a id="FS411"></a>
#### FS411 · Function generator

**Falta** · Gerar sinais contínuos, retangulares, senoidais e outros perfis de teste.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct Generator.

**Compatibilidade .ct** · `Generator`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_4.html) · `ET.Source.WaveformGenerator02` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tipo de sinal | Retangular, Senoidal, Triangular, Constante, Perfil | Senoidal |
| Frequência | 0.01 ... 100000 Hz | 1 |
| Amplitude | 0 ... 400 V | 5 |
| Deslocamento em y | -400 ... 400 V | 0 |
| Tensão mínima | -400 ... 400 V | -400 |
| Tensão máxima | -400 ... 400 V | 400 |

<a id="FS412"></a>
#### FS412 · Setpoint value card

**Falta** · Selecionar valores de referência e rampas para um controle de posição.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_5.html) · `ET.Source.SetPointGenerator` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS413"></a>
#### FS413 · Connection (electrical)

**Ferramenta** · Encaixar o condutor elétrico no borne.

**O que falta fazer** · Lote C. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Terminal da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_6.html) · `ET.Connection` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS414"></a>
#### FS414 · Line (electrical)

**Ferramenta** · Distribuir o potencial por uma ligação elétrica.

**O que falta fazer** · Lote C. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Condutor elétrico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_7.html) · `ET.Line` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS415"></a>
#### FS415 · Electrical T-connection

**Ferramenta** · Unir condutores na junção identificada da folha.

**O que falta fazer** · Lote C. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Derivação ou junção da folha

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_8.html) · `ET.Interface.MultiPin` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS416"></a>
#### FS416 · Plug socket with ground contact

**Direto** · Disponibilizar fase, neutro e terra na tomada.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `3020` Tomada de Corrente (Schuko 2P+T)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_1_9.html) · `ET.Source.ProtectiveContactSocket` · [Ensaio da família](#f-p4_1_1_1) · [Matriz](Lista.md#p4_1_1_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_1_2"></a>
### Atuadores

**Ensaio sugerido**  
Energizar e desenergizar, verificar retorno e conferir se o estado visual acompanha o estado elétrico ou mecânico.

<a id="FS417"></a>
#### FS417 · DC Motor

**Direto** · Alimentar o motor CC e indicar o sentido de giro.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `1006` Motor CC de Ímã Permanente

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_2_1.html) · `ET.Actuator.DCMotorSimple` · [Ensaio da família](#f-p4_1_1_2) · [Matriz](Lista.md#p4_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Torque externo | 0 ... 20 N.m | 0 |
| Rotação em vazio | 10 ... 20000 1/min | 75 |

<a id="FS418"></a>
#### FS418 · Solenoid

**Parcial** · Converter força da bobina em deslocamento do núcleo móvel e retorno.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9003` Bobina de Solenoide / Eletroválvula · `10550` Atuador Linear Elétrico (Husillo)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_2_2.html) · `ET.Actuator.LinearSolenoid` · [Ensaio da família](#f-p4_1_1_2) · [Matriz](Lista.md#p4_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1 ... 10000 Ohm | 20 |

<a id="FS419"></a>
#### FS419 · Injector

**Falta** · Acionar o injetor por impulso e relacionar abertura à alimentação.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_2_3.html) · `ET.Relay.Injector` · [Ensaio da família](#f-p4_1_1_2) · [Matriz](Lista.md#p4_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Corrente nominal | 0.001 ... 100 A | 0.125 |
| Constante de tempo da bobina | 0.01 ... 1000 ms | 2.5 |

<a id="FS420"></a>
#### FS420 · Proportional adjustment unit

**Falta** · Representar visualmente o curso de uma válvula proporcional.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_2_4.html) · `Automotive.Actuator.ProportionalSolenoid` · [Ensaio da família](#f-p4_1_1_2) · [Matriz](Lista.md#p4_1_1_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Corrente nominal | 0.001 ... 100 A | 0.125 |
| Constante de tempo da bobina | 0.01 ... 1000 ms | 2.5 |

<a id="f-p4_1_1_3"></a>
### Instrumentos e sensores

**Ensaio sugerido**  
Testar dois pontos da escala e uma falha de sinal. Conferir se as duas metades do sensor usam o mesmo identificador.

<a id="FS421"></a>
#### FS421 · Voltmeter

**Falta** · Medir a diferença de potencial entre dois pontos.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct VMeter.

**Compatibilidade .ct** · `VMeter`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_1.html) · `ET.Sensor.Voltmeter` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de medição | Valor instantâneo, Tensão eficaz sem parcela CC, Tensão eficaz | Valor instantâneo |
| Intervalo de tempo | 0.001 ... 100 s | 0.1 |
| Resistência | 1E-3 ... 10 MOhm | 1 |

<a id="FS422"></a>
#### FS422 · Ammeter

**Falta** · Medir corrente pela inserção em série no ramo.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_2.html) · `ET.Sensor.AmpereMeter` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modo de medição | Valor instantâneo, Corrente eficaz sem parcela CC, Corrente eficaz | Valor instantâneo |
| Intervalo de tempo | 0.001 ... 100 s | 0.1 |
| Resistência | 1e-6 ... 10 Ohm | 1e-3 |

<a id="FS423"></a>
#### FS423 · Indicator light

**Direto** · Indicar a energização do circuito de comando.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct lampe.

**Peça própria** · `9008` Sinaleiro Luminoso (Piloto)

**Compatibilidade .ct** · `lampe`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_3.html) · `ET.Sensor.IndicatorLight` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 0.01 ... 1E4 Ohm | 193.5 |
| Tensão mínima | 0.1 ... 300 V | 5 |

<a id="FS424"></a>
#### FS424 · Lamp

**Parcial** · Acender sob tensão. Modelar separadamente potência e comportamento da lâmpada.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9008` Sinaleiro Luminoso (Piloto)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_4.html) · `ET.Sensor.UniversalLamp` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modelo físico | Resistência constante, Resistência dependente da temperatura | Resistência constante |
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 5 |
| Razão R fria / R quente | 0.001 ... 1000 | 0.1 |

**Falhas para ensaiar**

- Filamento rompido
- Curto-circuito
- Tensão incorreta
- Potência alterada
- Mau contato

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 30 |
| Potência nominal | 0.1 ... 10000 W | 1 |
| Resistência em série | 0.001 ... 1000 Ohm | 50 |

<a id="FS425"></a>
#### FS425 · Lamp

**Parcial** · Acender sob tensão. Modelar separadamente potência e comportamento da lâmpada.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9008` Sinaleiro Luminoso (Piloto)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_5.html) · `ET.Sensor.UniversalLamp2` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 230 |
| Potência nominal | 0.1 ... 10000 W | 50 |

**Falhas para ensaiar**

- Filamento rompido
- Curto-circuito
- Tensão incorreta
- Potência alterada
- Mau contato
- Fuga pelo borne PE

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 30 |
| Potência nominal | 0.1 ... 10000 W | 1 |
| Resistência em série | 0.001 ... 1000 Ohm | 50 |
| Resistência para a fuga de corrente | 0.0001 ... 1000 Ohm | 1 |

<a id="FS426"></a>
#### FS426 · Two-filament lamp

**Parcial** · Modelar dois filamentos com alimentações e falhas independentes.

**O que falta fazer** · Lote C. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9008` Sinaleiro Luminoso (Piloto)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_6.html) · `ET.Sensor.TwoFilamentLamp` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Modelo físico | Resistência constante, Resistência dependente da temperatura | Resistência dependente da temperatura |
| Tensão nominal | 0.1 ... 400 V | 12 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência nominal | 0.1 ... 10000 W | 21 |
| Razão R fria / R quente | 0.001 ... 1000 | 0.1 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência nominal | 0.1 ... 10000 W | 5 |
| Razão R fria / R quente | 0.001 ... 1000 | 0.1 |

**Falhas para ensaiar**

- Filamento 1 rompido
- Filamento 2 rompido
- Potência 1 alterada
- Potência 2 alterada
- Curto no circuito 1
- Curto no circuito 2

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Potência nominal 1 | 0.1 ... 10000 W | 1 |
| Potência nominal 2 | 0.1 ... 10000 W | 1 |

<a id="FS427"></a>
#### FS427 · Buzzer

**Direto** · Indicar sonoramente a presença de alimentação.

**O que falta fazer** · Lote C. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct hupe.

**Peça própria** · `9011` Zumbador (Buzzer) · `9013` Sirene / Alarme Sonoro (Buzzer)

**Compatibilidade .ct** · `hupe`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_7.html) · `ET.Sensor.IndicatorBuzzer` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 0.01 ... 1E4 Ohm | 100 |
| Tensão mínima | 0.1 ... 300 V | 5 |

<a id="FS428"></a>
#### FS428 · Displacement encoder

**Falta** · Representar deslocamento no circuito elétrico. Conferir se a interface é analógica ou incremental.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct DispEncProp.

**Compatibilidade .ct** · `DispEncProp`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_8.html) · `ET.Sensor.PositionSensor` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão com cilindro recuado | -10 ... 10 V | 0 |
| Tensão com cilindro avançado | -10 ... 10 V | 10 |
| Tensão mínima | 0.1 ... 300 V | 13 |
| Resistência | 1 ... 10000 Ohm | 100 |

<a id="FS429"></a>
#### FS429 · Pneumatic analog pressure sensor (electrical part)

**Falta** · Receber a leitura pneumática das fichas 117 e 118 e gerar sinal elétrico contínuo.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct ESenseProp.

**Compatibilidade .ct** · `ESenseProp`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_9.html) · `ET.Sensor.PressureSensorPneu` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS430"></a>
#### FS430 · Hydraulic analog pressure sensor (electrical part)

**Falta** · Receber a leitura hidráulica da ficha 254 e converter a grandeza em tensão.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_10.html) · `ET.Sensor.PressureSensorHyd` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS431"></a>
#### FS431 · Pressure switch, electronic (electrical part)

**Parcial** · Fornecer os canais do pressostato eletrônico da ficha 255.

**O que falta fazer** · Lote E. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7576` Pressostato / Vacuostato Eletrônico NA · `7588` Pressostato / Vacuostato Eletrônico NF

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_11.html) · `ET.Sensor.PressureSensor1A2D_Hyd` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS432"></a>
#### FS432 · Pneumatic analog flow meter (electrical part)

**Falta** · Converter a vazão em sinal de saída contínuo. Associar à ficha 121 de ar.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_12.html) · `ET.Sensor.FlowSensorPneu` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS433"></a>
#### FS433 · Hydraulic analog flow meter (electrical part)

**Falta** · Converter a vazão em sinal de saída contínuo. Associar à ficha 258 de óleo.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_13.html) · `ET.Sensor.FlowSensorHyd` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS434"></a>
#### FS434 · Pressure sensor with switching outputs and display (electrical part)

**Parcial** · Tratar as saídas comutadas do sensor associado, incluindo o ajuste de limiar.

**O que falta fazer** · Lote E. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7576` Pressostato / Vacuostato Eletrônico NA · `7588` Pressostato / Vacuostato Eletrônico NF

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_14.html) · `ET.Sensor.PressureSensor2D_Pneu` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS435"></a>
#### FS435 · Pressure sensor with display (electrical part)

**Falta** · Converter pressão em sinal de saída e alimentar o mostrador de FS123. Falta a versão elétrica do sensor.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct 152841.

**Compatibilidade .ct** · `152841`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_15.html) · `ET.Sensor.PressureSensor1A1D_Pneu` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS436"></a>
#### FS436 · Flow sensor (electrical part)

**Falta** · Vincular o sensor da ficha 124 a saídas elétricas de vazão e de volume.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_16.html) · `ET.Sensor.FlowSensor1A2D_Pneu` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS437"></a>
#### FS437 · Position transmitter

**Falta** · Converter posição da haste em grandeza elétrica contínua.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_17.html) · `ET.Sensor.PositionTransmitter` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão com cilindro recuado | -100 ... 100 V | 2 |
| Tensão com cilindro avançado | -100 ... 100 V | 10 |
| Corrente com cilindro recuado | -10000 ... 10000 mA | 4 |
| Corrente com cilindro avançado | -10000 ... 10000 mA | 20 |
| Tensão mínima | 1 ... 300 V | 15 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS438"></a>
#### FS438 · Signal converter

**Falta** · Converter sinal analógico em saídas por limiares com polaridade selecionável.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct Comparator.

**Compatibilidade .ct** · `Comparator`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_18.html) · `ET.Switch.SignalConverter` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Limite de comutação 1 | -100 ... 100 V | 1 |
| Limite de comutação 2 | -100 ... 100 V | 8 |
| Histerese | 0 ... 100 V | 0 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Função de saída | NA, NF | NA |
| Função de comutação | Limiar, Comparador de janela | Limiar |
| Limite de comutação 1 | -100 ... 100 V | 1 |
| Limite de comutação 2 | -100 ... 100 V | 8 |
| Histerese | 0 ... 100 V | 0 |

**Ajustes de operação · bloco 3**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 15 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS439"></a>
#### FS439 · Stopwatch

**Falta** · Medir e reter o tempo decorrido entre eventos de início e parada.

**O que falta fazer** · Lote C. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_3_19.html) · `ET.Sensor.Stopwatch` · [Ensaio da família](#f-p4_1_1_3) · [Matriz](Lista.md#p4_1_1_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão mínima | 0.1 ... 30 V | 15 |

<a id="f-p4_1_1_4"></a>
### Contatos gerais

**Ensaio sugerido**  
Conferir continuidade em repouso e atuação, comum isolado do contato não selecionado e vínculo pela TAG.

<a id="FS440"></a>
#### FS440 · Break switch

**Direto** · Abrir o contato NF quando o comando associado atuar.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S002.

**Peça própria** · `7001` Contato Auxiliar NF (NC)

**Compatibilidade .ct** · `E_S002`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_4_1.html) · `ET.Switch.BreakSwitch` · [Ensaio da família](#f-p4_1_1_4) · [Matriz](Lista.md#p4_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS441"></a>
#### FS441 · Make switch

**Direto** · Fechar o contato NA quando o comando associado atuar.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S001.

**Peça própria** · `7000` Contato Auxiliar NA (NO)

**Compatibilidade .ct** · `E_S001`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_4_2.html) · `ET.Switch.MakeSwitch` · [Ensaio da família](#f-p4_1_1_4) · [Matriz](Lista.md#p4_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS442"></a>
#### FS442 · Changeover switch

**Direto** · Transferir o comum entre NF e NA. Verificar o vínculo da importação.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `7003` Contato Auxiliar Comutador (CON)

**Compatibilidade .ct** · `E_S003`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_4_3.html) · `ET.Switch.ChangeoverSwitch` · [Ensaio da família](#f-p4_1_1_4) · [Matriz](Lista.md#p4_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS443"></a>
#### FS443 · Make contact, 3x

**Direto** · Fechar três polos NA pelo mesmo comando.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `2001` Contator Trifásico 3P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_4_4.html) · `ET.Switch.MakeContact3x` · [Ensaio da família](#f-p4_1_1_4) · [Matriz](Lista.md#p4_1_1_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_1_5"></a>
### Contatos temporizados

**Ensaio sugerido**  
Medir imediatamente antes, no instante e depois do ajuste. Repetir com sinal curto e novo disparo.

<a id="FS444"></a>
#### FS444 · Break switch (switch-on delayed)

**Direto** · Abrir o contato NF após o tempo de energização.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7005` Contato Temporizado NF (On-Delay) · `9004` Temporizador ao Trabalho (On-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_1.html) · `ET.Switch.BreakSwitch_on` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS445"></a>
#### FS445 · Make switch (switch-on delayed)

**Direto** · Fechar o contato NA após o tempo de energização.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7004` Contato Temporizado NA (On-Delay) · `9004` Temporizador ao Trabalho (On-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_2.html) · `ET.Switch.MakeSwitch_on` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS446"></a>
#### FS446 · Changeover switch (switch-on delayed)

**Direto** · Transferir o comum após o atraso na ligação.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7007` Contato Temporizado Comutador (On-Delay CON) · `9004` Temporizador ao Trabalho (On-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_3.html) · `ET.Switch.ChangeoverSwitch_on` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS447"></a>
#### FS447 · Break switch (switch-off delayed)

**Direto** · Retardar o retorno do NF ao retirar o comando.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7009` Contato Temporizado NF (Off-Delay) · `9005` Temporizador à Desconexão (Off-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_4.html) · `ET.Switch.BreakSwitch_off` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS448"></a>
#### FS448 · Make switch (switch-off delayed)

**Direto** · Manter o NA fechado até terminar o atraso de desligamento.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7008` Contato Temporizado NA (Off-Delay) · `9005` Temporizador à Desconexão (Off-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_5.html) · `ET.Switch.MakeSwitch_off` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS449"></a>
#### FS449 · Changeover switch (switch-off delayed)

**Direto** · Retardar o retorno do comutador ao retirar o comando.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `7011` Contato Temporizado Comutador CON (Off-Delay) · `9005` Temporizador à Desconexão (Off-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_5_6.html) · `ET.Switch.ChangeoverSwitch_off` · [Ensaio da família](#f-p4_1_1_5) · [Matriz](Lista.md#p4_1_1_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_1_6"></a>
### Fins de curso

**Ensaio sugerido**  
Percorrer o curso nos dois sentidos e verificar ponto de atuação e liberação de cada contato.

<a id="FS450"></a>
#### FS450 · Limit switch (break)

**Direto** · Abrir o circuito quando o atuador atingir o limite.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8013` Sensor Fim de Curso NF (Limit Switch NC)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_1.html) · `ET.Switch.BreakSwitch_limit` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS451"></a>
#### FS451 · Switch with roll (break)

**Parcial** · Abrir por contato com rolete. Conferir o símbolo do acionador.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8013` Sensor Fim de Curso NF (Limit Switch NC)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_2.html) · `ET.Switch.BreakSwitch_roll` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS452"></a>
#### FS452 · Reed contact (break)

**Parcial** · Abrir o contato magnético passivo. Conferir versão de dois fios.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7532` Detector Magnético (Reed) NF · `7600` Detector Final de Curso 2 Fios NF

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_3.html) · `ET.Switch.BreakSwitch_reed` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS453"></a>
#### FS453 · Limit switch (make)

**Direto** · Fechar o circuito ao atingir o fim do curso.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8012` Sensor Fim de Curso NA (Limit Switch NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_4.html) · `ET.Switch.MakeSwitch_limit` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS454"></a>
#### FS454 · Switch with roll (make)

**Parcial** · Fechar por contato com rolete. Conferir o símbolo do acionador.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8012` Sensor Fim de Curso NA (Limit Switch NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_5.html) · `ET.Switch.MakeSwitch_roll` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS455"></a>
#### FS455 · Reed contact (make)

**Parcial** · Fechar o contato magnético passivo. Conferir versão de dois fios.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `7512` Detector Magnético (Reed) NA · `7594` Detector Final de Curso 2 Fios NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_6.html) · `ET.Switch.MakeSwitch_reed` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS456"></a>
#### FS456 · Limit switch (changeover)

**Direto** · Mudar o caminho do comum ao atingir a posição final.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8015` Sensor Fim de Curso Comutador (Limit Switch CON/COM)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_7.html) · `ET.Switch.ChangeoverSwitch_limit` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS457"></a>
#### FS457 · Switch with roll (changeover)

**Parcial** · Comutar por rolete solidário à came do cilindro.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8015` Sensor Fim de Curso Comutador (Limit Switch CON/COM)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_8.html) · `ET.Switch.ChangeoverSwitch_roll` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS458"></a>
#### FS458 · Reed contact (changeover)

**Parcial** · Transferir o comum pela passagem do campo magnético.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `8015` Sensor Fim de Curso Comutador (Limit Switch CON/COM) · `7512` Detector Magnético (Reed) NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_6_9.html) · `ET.Switch.ChangeoverSwitch_reed` · [Ensaio da família](#f-p4_1_1_6) · [Matriz](Lista.md#p4_1_1_6)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_1_7"></a>
### Comandos manuais

**Ensaio sugerido**  
Pressionar, soltar e rearmar. Distinguir pulso, retenção e trava. Verificar os dois caminhos do comutador.

<a id="FS459"></a>
#### FS459 · Pushbutton (break)

**Direto** · Abrir enquanto o botão estiver pressionado.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S012.

**Peça própria** · `8001` Botão Pulsador NF (NC)

**Compatibilidade .ct** · `E_S012`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_1.html) · `ET.Switch.BreakSwitchManualNoDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS460"></a>
#### FS460 · Pushbutton (make)

**Direto** · Fechar enquanto o botão estiver pressionado.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S011.

**Peça própria** · `8000` Botão Pulsador NA (NO)

**Compatibilidade .ct** · `E_S011`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_2.html) · `ET.Switch.MakeSwitchManualNoDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS461"></a>
#### FS461 · Pushbutton (changeover)

**Direto** · Transferir o contato enquanto pressionado e retornar ao soltar.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S013.

**Peça própria** · `8003` Botão Pulsador Comutador (CON)

**Compatibilidade .ct** · `E_S013`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_3.html) · `ET.Switch.ChangeoverSwitchManualNoDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS462"></a>
#### FS462 · Detent switch (break)

**Direto** · Abrir e manter o estado até nova manobra.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S032.

**Peça própria** · `8009` Chave Seletora / Interruptor NF (NC Switch)

**Compatibilidade .ct** · `E_S032`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_4.html) · `ET.Switch.BreakSwitchManualDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS463"></a>
#### FS463 · Detent switch (make)

**Direto** · Fechar e manter o estado até nova manobra.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S031.

**Peça própria** · `8008` Chave Seletora / Interruptor NA (NO Switch)

**Compatibilidade .ct** · `E_S031`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_5.html) · `ET.Switch.MakeSwitchManualDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS464"></a>
#### FS464 · Detent switch (changeover)

**Direto** · Selecionar uma de duas saídas com retenção.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_S033.

**Peça própria** · `8011` Chave Seletora / Interruptor Comutador (CON/COM Switch)

**Compatibilidade .ct** · `E_S033`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_6.html) · `ET.Switch.ChangeoverSwitchManualDetent` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS465"></a>
#### FS465 · Mushroom-head safety switch (make)

**Direto** · Fechar o NA e travar até destravamento manual.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8031` Botão de Emergência com Trava NA (Emergency Stop Latch NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_7.html) · `ET.Switch.MushroomHeadSafetyMakeSwitchManual` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS466"></a>
#### FS466 · Mushroom-head safety switch (break)

**Direto** · Abrir o NF e manter a parada até destravar.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8030` Botão de Emergência com Trava NF (Emergency Stop Latch NC) · `8033` Botão de Emergência Girar para Destravar NF (Emergency Turn-to-Release) · `8034` Botão de Emergência com Chave NF (Emergency Key-Release)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_8.html) · `ET.Switch.MushroomHeadSafetyBreakSwitchManual` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS467"></a>
#### FS467 · Crossover switch

**Direto** · Alternar os dois caminhos entre ligação direta e cruzada.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `8022` Chave Inversora / Cruzamento (Crossover Switch)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_9.html) · `ET.Switch.CrossoverSwitch` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS468"></a>
#### FS468 · Series switch

**Configurável** · Montar dois interruptores independentes com uma alimentação comum.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `8008` Chave Seletora / Interruptor NA (NO Switch)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_7_10.html) · `ET.Switch.SeriesSwitch` · [Ensaio da família](#f-p4_1_1_7) · [Matriz](Lista.md#p4_1_1_7)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado à esquerda | 0 ... 1 | Inativo |
| Estado à direita | 0 ... 1 | Inativo |

<a id="f-p4_1_1_8"></a>
### Contatos de pressão

**Ensaio sugerido**  
Variar pressão ou vácuo, conferir o contato vinculado e repetir sem vínculo para detectar acionamento indevido.

<a id="FS469"></a>
#### FS469 · Pneumatic to electric converter (electrical part)

**Parcial** · Associar o sinal do conversor pneumático da ficha 78. Conferir o diferencial.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PEW` Conversor pressão → elétrico

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_1.html) · `ET.Switch.PressureSwitchPneu02` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS470"></a>
#### FS470 · Pressure switch (break)

**Configurável** · Vincular por TAG e abrir o contato por pressão.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `PSW1` Pressostato · `HPRES` Pressostato hidráulico · `7001` Contato Auxiliar NF (NC)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_2.html) · `ET.Switch.BreakSwitch_pressure` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS471"></a>
#### FS471 · Pressure switch (make)

**Configurável** · Vincular por TAG e fechar o contato por pressão.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `PSW1` Pressostato · `HPRES` Pressostato hidráulico · `7000` Contato Auxiliar NA (NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_3.html) · `ET.Switch.MakeSwitch_pressure` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS472"></a>
#### FS472 · Pressure switch (changeover)

**Configurável** · Transferir o comum ao atingir o limiar do pressostato.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `PSW1` Pressostato · `HPRES` Pressostato hidráulico · `7003` Contato Auxiliar Comutador (CON)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_4.html) · `ET.Switch.ChangeoverSwitch_pressure` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS473"></a>
#### FS473 · Pneumatic pressure sensor (electrical part)

**Configurável** · Comandar a parte elétrica pela pressão de ar da ficha 76.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `PSW1` Pressostato · `7576` Pressostato / Vacuostato Eletrônico NA

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_5.html) · `ET.Switch.PressureSwitchPneu` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS474"></a>
#### FS474 · Hydraulic pressure sensor (electrical part)

**Configurável** · Comandar a parte elétrica pela pressão de óleo da ficha 219.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `HPRES` Pressostato hidráulico · `7000` Contato Auxiliar NA (NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_8_6.html) · `ET.Switch.PressureSwitchHyd` · [Ensaio da família](#f-p4_1_1_8) · [Matriz](Lista.md#p4_1_1_8)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_1_9"></a>
### Proximidade

**Ensaio sugerido**  
Comparar saída NA e NF com alvo presente, ausente e sensor sem alimentação.

<a id="FS475"></a>
#### FS475 · Magnetic proximity switch

**Direto** · Detectar campo magnético e comutar a saída.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `7512` Detector Magnético (Reed) NA · `7532` Detector Magnético (Reed) NF

**Compatibilidade .ct** · `E_B001`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_9_1.html) · `ET.Switch.ProximitySwitch_mag2` · [Ensaio da família](#f-p4_1_1_9) · [Matriz](Lista.md#p4_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS476"></a>
#### FS476 · Inductive proximity switch

**Direto** · Detectar alvo metálico por indução.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `7500` Detector Indutivo NA (Proximidade) · `7520` Detector Indutivo NF (Proximidade)

**Compatibilidade .ct** · `E_B002`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_9_2.html) · `ET.Switch.ProximitySwitch_ind2` · [Ensaio da família](#f-p4_1_1_9) · [Matriz](Lista.md#p4_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS477"></a>
#### FS477 · Capacitive proximity switch

**Direto** · Detectar mudança de capacitância na face sensora.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `7506` Detector Capacitivo NA · `7526` Detector Capacitivo NF

**Compatibilidade .ct** · `E_B003`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_9_3.html) · `ET.Switch.ProximitySwitch_cap2` · [Ensaio da família](#f-p4_1_1_9) · [Matriz](Lista.md#p4_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS478"></a>
#### FS478 · Optical proximity switch

**Direto** · Comutar pela luz recebida em modo difuso, barreira ou reflexivo.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `7550` Detector Fotoelétrico Difuso NA · `7551` Detector Fotoelétrico Barreira (Emissor) · `7553` Detector Fotoelétrico Barreira (Receptor) · `7559` Detector Fotoelétrico Reflexivo (Espelho)

**Compatibilidade .ct** · `E_B008`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_9_4.html) · `ET.Switch.ProximitySwitch_opt2` · [Ensaio da família](#f-p4_1_1_9) · [Matriz](Lista.md#p4_1_1_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="f-p4_1_1_10"></a>
### Relés

**Ensaio sugerido**  
Ensaiar tensão, retenção, temporização ou contagem e verificar contatos da mesma TAG em outra folha.

<a id="FS479"></a>
#### FS479 · Relay

**Direto** · Atuar os contatos de mesma TAG enquanto a bobina recebe alimentação.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_K001.

**Peça própria** · `9000` Bobina de Contator / Relé

**Compatibilidade .ct** · `E_K001`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_1.html) · `ET.Relay.Relay` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Atraso na ligação | 0.01 ... 10000 ms | 10 |
| Atraso na desconexão | 0.01 ... 10000 ms | 8 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS480"></a>
#### FS480 · Relay

**Parcial** · Diferenciar tensão de atração e de queda da bobina.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9000` Bobina de Contator / Relé

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_2.html) · `ET.Relay.RelayCoil` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 24 |
| Atraso na ligação | 0.01 ... 10000 ms | 10 |
| Atraso na desconexão | 0.01 ... 10000 ms | 8 |
| Potência nominal | 0.1 ... 10000 W | 1.5 |
| Tensão de atração | 0 ... 100 % | 70 |
| Tensão de queda | 0 ... 100 % | 30 |

**Falhas para ensaiar**

- Bobina do relé interrompida
- Curto na bobina do relé
- Relé permanentemente atraído
- Relé sem atração
- Relé não libera

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 1 |

<a id="FS481"></a>
#### FS481 · Relay with switch-on delay

**Direto** · Retardar a atuação da bobina e verificar o tempo importado.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `9004` Temporizador ao Trabalho (On-Delay)

**Compatibilidade .ct** · `E_K008`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_3.html) · `ET.Relay.RelayDelayOn` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS482"></a>
#### FS482 · Relay with switch-off delay

**Direto** · Retardar a liberação da bobina.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_K007.

**Peça própria** · `9005` Temporizador à Desconexão (Off-Delay)

**Compatibilidade .ct** · `E_K007`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_4.html) · `ET.Relay.RelayDelayOff` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS483"></a>
#### FS483 · Relay counter

**Direto** · Comutar ao atingir a contagem e verificar o valor N importado.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Corrigir primeiro o que a importação perde.

**Peça própria** · `9016` Contador de Pulsos Eletromecânico

**Compatibilidade .ct** · `E_P010`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_5.html) · `ET.Relay.RelayCounter` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Contagem | 0 ... 9999 | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS484"></a>
#### FS484 · Starting current limiter

**Parcial** · Limitar o pico inicial e derivar o limitador após a partida.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9000` Bobina de Contator / Relé · `1050` Resistência de Potência (1P) · `2006` Contator de Potência 1P

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_6.html) · `ET.Relay.StartingCurrentLimiter` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Duração | 1 ... 10000 ms | 0.05 |
| Limite de corrente | 0.01 ... 100 A | 2 |

<a id="FS485"></a>
#### FS485 · Relay with make contact

**Configurável** · Associar bobina e NA pela mesma TAG.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `9000` Bobina de Contator / Relé · `7000` Contato Auxiliar NA (NO)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_7.html) · `ET.Relay.RelayWithMakeContact` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 1.5 |
| Constante de tempo da bobina | 0.01 ... 1000 ms | 2.5 |

**Falhas para ensaiar**

- Bobina do relé interrompida
- Curto na bobina do relé
- Relé permanentemente atraído
- Relé sem atração
- Relé não libera

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 1 |

<a id="FS486"></a>
#### FS486 · Relay with break contact

**Configurável** · Associar bobina e NF pela mesma TAG.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `9000` Bobina de Contator / Relé · `7001` Contato Auxiliar NF (NC)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_8.html) · `ET.Relay.RelayWithBreakContact` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 1.5 |
| Constante de tempo da bobina | 0.01 ... 1000 ms | 2.5 |

**Falhas para ensaiar**

- Bobina do relé interrompida
- Curto na bobina do relé
- Relé permanentemente atraído
- Relé sem atração
- Relé não libera

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 1 |

<a id="FS487"></a>
#### FS487 · Relay with changeover contact

**Configurável** · Associar bobina e comutador pela mesma TAG.

**O que falta fazer** · Lote D. Dar-lhe entrada própria na biblioteca, já configurada, com desenho e nome próprios, e provar.

**Peças para composição** · `9000` Bobina de Contator / Relé · `7003` Contato Auxiliar Comutador (CON)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_9.html) · `ET.Relay.RelayWithChangeoverContact` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 1.5 |
| Constante de tempo da bobina | 0.01 ... 1000 ms | 2.5 |

**Falhas para ensaiar**

- Bobina do relé interrompida
- Curto na bobina do relé
- Relé permanentemente atraído
- Relé sem atração
- Relé não libera

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1e-3 ... 1E8 Ohm | 1 |

<a id="FS488"></a>
#### FS488 · Relay coil (AC)

**Parcial** · Acionar em CA. Conferir seletividade e tensão mínima.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9000` Bobina de Contator / Relé

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_10.html) · `ET.Relay.RelayCoil_AC` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0.1 ... 600 V | 230 |
| Potência aparente | 0.1 ... 10000 VA | 15 |
| Fator de potência cos φ | 0.001 ... 1 | 0.35 |
| Frequência | 30 ... 100 Hz | 50 |

<a id="FS489"></a>
#### FS489 · Relay coil with switch-on delay (AC)

**Parcial** · Temporizar a atração de bobina específica para CA.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9004` Temporizador ao Trabalho (On-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_11.html) · `ET.Relay.RelayCoilDelayOn_AC` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0.1 ... 600 V | 230 |
| Potência aparente | 0.1 ... 10000 VA | 15 |
| Fator de potência cos φ | 0.001 ... 1 | 0.35 |
| Frequência | 30 ... 100 Hz | 50 |

<a id="FS490"></a>
#### FS490 · Relay coil with switch-off delay (AC)

**Parcial** · Temporizar a liberação da versão em corrente alternada.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9005` Temporizador à Desconexão (Off-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_12.html) · `ET.Relay.RelayCoilDelayOff_AC` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0.1 ... 600 V | 230 |
| Frequência | 30 ... 100 Hz | 50 |
| Potência aparente | 0.1 ... 10000 VA | 15 |
| Fator de potência cos φ | 0.001 ... 1 | 0.35 |

<a id="FS491"></a>
#### FS491 · Flasher relay

**Direto** · Alternar os contatos nos intervalos configurados.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha.

**Peça própria** · `9007` Relé Intermitente (Pisca-Pisca)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_13.html) · `ET.Relay.FlasherUnit` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.1 ... 100 Hz | 1.5 |
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.01 ... 100 W | 1 |

**Falhas para ensaiar**

- Componente inoperante
- Frequência alterada

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.1 ... 100 Hz | 3 |

<a id="FS492"></a>
#### FS492 · Windshield wiper interval relay

**Parcial** · Implementar ciclos intermitentes com retorno à posição de estacionamento.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9007` Relé Intermitente (Pisca-Pisca)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_14.html) · `ET.Relay.WindshieldWiperRelay` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.01 ... 10 Hz | 0.2 |
| Tensão nominal | 0.1 ... 400 V | 12 |
| Potência nominal | 0.1 ... 10000 W | 1 |

**Falhas para ensaiar**

- Relé sem atração
- Relé permanentemente atraído
- Frequência alterada

**Ajustes de falha**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência | 0.01 ... 10 Hz | 1 |

<a id="FS493"></a>
#### FS493 · Relay with switch-off delay (Alternating current)

**Parcial** · Temporizar a liberação da versão em corrente alternada.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9005` Temporizador à Desconexão (Off-Delay)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_15.html) · `ET.Relay.RelayDelayOff_AC` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação · bloco 1**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0.1 ... 10000 s | 5 |

**Ajustes de operação · bloco 2**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0.1 ... 600 V | 230 |
| Frequência | 30 ... 100 Hz | 50 |
| Potência aparente | 0.1 ... 10000 VA | 15 |
| Fator de potência cos φ | 0.001 ... 1 | 0.35 |

<a id="FS494"></a>
#### FS494 · Impulse relay (Alternating current)

**Parcial** · Alternar o estado por pulsos. Conferir alimentação exclusiva em CA.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9002` Bobina de Telerruptor (Pulso Alternado)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_10_16.html) · `ET.Relay.PulseRelayAC` · [Ensaio da família](#f-p4_1_1_10) · [Matriz](Lista.md#p4_1_1_10)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão eficaz | 0.1 ... 600 V | 230 |
| Potência aparente | 0.1 ... 10000 VA | 15 |
| Fator de potência cos φ | 0.001 ... 1 | 0.35 |
| Frequência | 30 ... 100 Hz | 50 |

<a id="f-p4_1_1_11"></a>
### Controle

**Ensaio sugerido**  
Aplicar degrau de referência e perturbação. Verificar saturação, erro estacionário e resposta transitória.

<a id="FS495"></a>
#### FS495 · Comparator

**Falta** · Comparar dois níveis analógicos e gerar sinal discreto.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct Comparator.

**Compatibilidade .ct** · `Comparator`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_11_1.html) · `ET.Controller.ComparatorCard` · [Ensaio da família](#f-p4_1_1_11) · [Matriz](Lista.md#p4_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão de referência | -300 ... 300 V | 5 |
| Histerese | 0 ... 100 V | 0 |
| Tensão mínima | 0.1 ... 300 V | 13 |
| Resistência | 1 ... 10000 Ohm | 100 |

<a id="FS496"></a>
#### FS496 · PID controller

**Falta** · Calcular correção por ação proporcional, integral e derivativa.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct LoopControllerPID.

**Compatibilidade .ct** · `LoopControllerPID`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_11_2.html) · `ET.Controller.ControllerPID` · [Ensaio da família](#f-p4_1_1_11) · [Matriz](Lista.md#p4_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Seleção de faixa | -10 .. 10 V, 0 .. 10 V | -10 .. 10 V |
| Ganho proporcional | 0 ... 1000 | 1 |
| Ganho integral | 0 ... 1000 1/s | 0 |
| Ganho derivativo | 0 ... 1000 ms | 0 |
| Desvio da grandeza de controle | -7 ... 7 V | 0 |
| Tensão mínima | 0.1 ... 300 V | 21.6 |

<a id="FS497"></a>
#### FS497 · Loop controller

**Falta** · Combinar estados e realimentação para corrigir o processo.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct LoopController.

**Compatibilidade .ct** · `LoopController`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_11_3.html) · `ET.Controller.ControllerS` · [Ensaio da família](#f-p4_1_1_11) · [Matriz](Lista.md#p4_1_1_11)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Seleção de faixa | -10 .. 10 V, 0 .. 10 V | -10 .. 10 V |
| Ganho do erro | 0 ... 10 | 1 |
| Amortecimento por velocidade | 0 ... 100 ms | 0 |
| Amortecimento por aceleração | 0 ... 10 ms2 | 0 |
| Ganho total | 0 ... 1000 | 1 |
| Desvio da grandeza de controle | -7 ... 7 V | 0 |
| Tensão mínima | 0.1 ... 300 V | 21.6 |

<a id="f-p4_1_1_12"></a>
### Interfaces externas

**Ensaio sugerido**  
Usar um dispositivo de teste ou interface simulada e provar o sentido dos canais, a faixa e a perda de comunicação.

<a id="FS498"></a>
#### FS498 · FluidSIM Output Port

**Falta** · Enviar saídas digitais pela interface externa. Testar conexão e perda de sinal.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct DDEOutput.

**Compatibilidade .ct** · `DDEOutput`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_1.html) · `ET.IO.DDEOut` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS499"></a>
#### FS499 · FluidSIM Input Port

**Falta** · Receber entradas digitais pela interface externa. Testar conexão e perda de sinal.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct DDEInput.

**Compatibilidade .ct** · `DDEInput`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_2.html) · `ET.IO.DDEIn` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS500"></a>
#### FS500 · FluidSIM Output Port (analog)

**Falta** · Enviar saídas analógicas pela interface externa. Testar conexão e perda de sinal.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_3.html) · `ET.IO.FluidsimOutAnalog` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS501"></a>
#### FS501 · FluidSIM Input Port (analog)

**Falta** · Receber entradas analógicas pela interface externa. Testar conexão e perda de sinal.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_4.html) · `ET.IO.FluidsimInAnalog` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS502"></a>
#### FS502 · Multi-pin plug distributor

**Parcial** · Distribuir sinais de conector multipolar entre canais de E/S.

**O que falta fazer** · Lote I. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `4017` Régua de Bornes (4P)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_5.html) · `ET.IO.MultiPin` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS503"></a>
#### FS503 · Universal I/O

**Falta** · Mapear canais universais de entrada e saída ao distribuidor externo.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_1_12_6.html) · `ET.IO.MultiIO_Out` · [Ensaio da família](#f-p4_1_1_12) · [Matriz](Lista.md#p4_1_1_12)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_2"></a>
## Comandos ANSI/NEMA

[Voltar ao plano](README.md)

<a id="f-p4_1_2_1"></a>
### Alimentação

**Ensaio sugerido**  
Conferir os potenciais contra a referência IEC e verificar a convenção gráfica ANSI.

<a id="FS504"></a>
#### FS504 · Electrical connection 0V

**Variante** · IEC FS408 (direto). Estabelecer o retorno da alimentação CC.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS408](Fichas.md#FS408).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_1_1.html) · `ET.Source.Pot0V_ladder` · [Ensaio da família](#f-p4_1_2_1) · [Matriz](Lista.md#p4_1_2_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | -400 ... 400 V | 0 |

<a id="FS505"></a>
#### FS505 · Electrical connection 24V

**Variante** · IEC FS409 (direto). Estabelecer o potencial positivo de comando. Conferir a referência de 24 V.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS409](Fichas.md#FS409).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_1_2.html) · `ET.Source.Pot24V_ladder` · [Ensaio da família](#f-p4_1_2_1) · [Matriz](Lista.md#p4_1_2_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tensão | -400 ... 400 V | 24 |

<a id="f-p4_1_2_2"></a>
### Sinalização

**Ensaio sugerido**  
Testar lâmpada ligada, desligada e sem retorno.

<a id="FS506"></a>
#### FS506 · Indicator light

**Variante** · IEC FS423 (direto). Indicar a energização do circuito de comando.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS423](Fichas.md#FS423).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_2_1.html) · `ET.Sensor.IndicatorLight_NEMA` · [Ensaio da família](#f-p4_1_2_2) · [Matriz](Lista.md#p4_1_2_2)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 0.01 ... 1E4 Ohm | 193.5 |
| Tensão mínima | 0.1 ... 300 V | 5 |

<a id="f-p4_1_2_3"></a>
### Contatos gerais

**Ensaio sugerido**  
Conferir a mesma continuidade do equivalente IEC em ambos os estados.

<a id="FS507"></a>
#### FS507 · Break switch

**Variante** · IEC FS440 (direto). Abrir o contato NF quando o comando associado atuar.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS440](Fichas.md#FS440).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_3_1.html) · `ET.Switch.BreakSwitchLadder_l2` · [Ensaio da família](#f-p4_1_2_3) · [Matriz](Lista.md#p4_1_2_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS508"></a>
#### FS508 · Make switch

**Variante** · IEC FS441 (direto). Fechar o contato NA quando o comando associado atuar.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS441](Fichas.md#FS441).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_3_2.html) · `ET.Switch.MakeSwitchLadder_l1` · [Ensaio da família](#f-p4_1_2_3) · [Matriz](Lista.md#p4_1_2_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS509"></a>
#### FS509 · Changeover switch

**Variante** · IEC FS442 (direto). Transferir o comum entre NF e NA. Verificar o vínculo da importação.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_S003.

**Compatibilidade .ct** · `E_S003`

Ver também a base IEC em [FS442](Fichas.md#FS442).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_3_3.html) · `ET.Switch.ChangeoverContact_NEMA_l3` · [Ensaio da família](#f-p4_1_2_3) · [Matriz](Lista.md#p4_1_2_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_2_4"></a>
### Temporização

**Ensaio sugerido**  
Aplicar o mesmo pulso aos modelos ANSI e IEC. Medir a troca de estado na borda correta.

<a id="FS510"></a>
#### FS510 · Break switch (switch-on delayed)

**Variante** · IEC FS444 (direto). Abrir o contato NF após o tempo de energização.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS444](Fichas.md#FS444).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_1.html) · `ET.Switch.BreakSwitchLadder_l2On` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS511"></a>
#### FS511 · Make switch (switch-on delayed)

**Variante** · IEC FS445 (direto). Fechar o contato NA após o tempo de energização.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS445](Fichas.md#FS445).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_2.html) · `ET.Switch.MakeSwitchLadder_l1On` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS512"></a>
#### FS512 · Changeover switch (switch-on delayed)

**Variante** · IEC FS446 (direto). Transferir o comum após o atraso na ligação.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS446](Fichas.md#FS446).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_3.html) · `ET.Switch.ChangeoverContact_NEMA_l3On` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS513"></a>
#### FS513 · Break switch (switch-off delayed)

**Variante** · IEC FS447 (direto). Retardar o retorno do NF ao retirar o comando.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS447](Fichas.md#FS447).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_4.html) · `ET.Switch.BreakSwitchLadder_l2Off` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS514"></a>
#### FS514 · Make switch (switch-off delayed)

**Variante** · IEC FS448 (direto). Manter o NA fechado até terminar o atraso de desligamento.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS448](Fichas.md#FS448).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_5.html) · `ET.Switch.MakeSwitchLadder_l1Off` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS515"></a>
#### FS515 · Changeover switch (switch-off delayed)

**Variante** · IEC FS449 (direto). Retardar o retorno do comutador ao retirar o comando.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS449](Fichas.md#FS449).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_4_6.html) · `ET.Switch.ChangeoverContact_NEMA_l3Off` · [Ensaio da família](#f-p4_1_2_4) · [Matriz](Lista.md#p4_1_2_4)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_2_5"></a>
### Fins de curso

**Ensaio sugerido**  
Verificar tipo de acionador e retorno ao liberar a came ou o campo.

<a id="FS516"></a>
#### FS516 · Limit switch (break)

**Variante** · IEC FS450 (direto). Abrir o circuito quando o atuador atingir o limite.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS450](Fichas.md#FS450).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_1.html) · `ET.Switch.BreakSwitchLadder_l2Limit` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS517"></a>
#### FS517 · Switch with roll (break)

**Variante** · IEC FS451 (parcial). Abrir por contato com rolete. Conferir o símbolo do acionador.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS451](Fichas.md#FS451).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_2.html) · `ET.Switch.BreakSwitchLadder_l2Roll` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS518"></a>
#### FS518 · Reed contact (break)

**Variante** · IEC FS452 (parcial). Abrir o contato magnético passivo. Conferir versão de dois fios.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS452](Fichas.md#FS452).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_3.html) · `ET.Switch.BreakSwitchLadder_l2Reed` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS519"></a>
#### FS519 · Limit switch (make)

**Variante** · IEC FS453 (direto). Fechar o circuito ao atingir o fim do curso.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS453](Fichas.md#FS453).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_4.html) · `ET.Switch.MakeSwitchLadder_l1Limit` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS520"></a>
#### FS520 · Switch with roll (make)

**Variante** · IEC FS454 (parcial). Fechar por contato com rolete. Conferir o símbolo do acionador.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS454](Fichas.md#FS454).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_5.html) · `ET.Switch.MakeSwitchLadder_l1Roll` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS521"></a>
#### FS521 · Reed contact (make)

**Variante** · IEC FS455 (parcial). Fechar o contato magnético passivo. Conferir versão de dois fios.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS455](Fichas.md#FS455).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_6.html) · `ET.Switch.MakeSwitchLadder_l1Reed` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS522"></a>
#### FS522 · Limit switch (changeover)

**Variante** · IEC FS456 (direto). Mudar o caminho do comum ao atingir a posição final.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS456](Fichas.md#FS456).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_7.html) · `ET.Switch.ChangeoverContact_NEMA_l3Limit` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS523"></a>
#### FS523 · Switch with roll (changeover)

**Variante** · IEC FS457 (parcial). Comutar por rolete solidário à came do cilindro.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS457](Fichas.md#FS457).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_8.html) · `ET.Switch.ChangeoverContact_NEMA_l3Roll` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS524"></a>
#### FS524 · Reed contact (changeover)

**Variante** · IEC FS458 (parcial). Transferir o comum pela passagem do campo magnético.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS458](Fichas.md#FS458).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_5_9.html) · `ET.Switch.ChangeoverContact_NEMA_l3Reed` · [Ensaio da família](#f-p4_1_2_5) · [Matriz](Lista.md#p4_1_2_5)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_2_6"></a>
### Acionamento manual

**Ensaio sugerido**  
Diferenciar pulso e trava, inclusive nas fichas com títulos parecidos.

<a id="FS525"></a>
#### FS525 · Pushbutton (break)

**Variante** · IEC FS459 (direto). Abrir enquanto o botão estiver pressionado.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS459](Fichas.md#FS459).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_1.html) · `ET.Switch.BreakSwitchManualNoDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS526"></a>
#### FS526 · Pushbutton (make)

**Variante** · IEC FS460 (direto). Fechar enquanto o botão estiver pressionado.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS460](Fichas.md#FS460).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_2.html) · `ET.Switch.MakeSwitchManualNoDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS527"></a>
#### FS527 · Pushbutton (changeover)

**Variante** · IEC FS461 (direto). Transferir o contato enquanto pressionado e retornar ao soltar.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS461](Fichas.md#FS461).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_3.html) · `ET.Switch.ChangeoverSwitchManualLadder_l6` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS528"></a>
#### FS528 · Pushbutton (changeover)

**Variante** · IEC FS461 (direto). Transferir o contato enquanto pressionado e retornar ao soltar.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS461](Fichas.md#FS461).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_4.html) · `ET.Switch.ChangeoverSwitchManualNoDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS529"></a>
#### FS529 · Detent switch (break)

**Variante** · IEC FS462 (direto). Abrir e manter o estado até nova manobra.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS462](Fichas.md#FS462).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_5.html) · `ET.Switch.BreakSwitchManualDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS530"></a>
#### FS530 · Pushbutton (make)

**Variante** · O identificador e a descrição indicam retenção apesar do título. Correspondência IEC FS463, posição mantida.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS463](Fichas.md#FS463).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_6.html) · `ET.Switch.MakeSwitchManualDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

**Falhas para ensaiar**

- Curto-circuito
- Interrupção da corrente

<a id="FS531"></a>
#### FS531 · Detent switch (changeover)

**Variante** · IEC FS464 (direto). Selecionar uma de duas saídas com retenção.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS464](Fichas.md#FS464).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_7.html) · `ET.Switch.ChangeoverSwitchManualDetent_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS532"></a>
#### FS532 · Mushroom-head safety switch (make)

**Variante** · IEC FS465 (direto). Fechar o NA e travar até destravamento manual.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS465](Fichas.md#FS465).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_8.html) · `ET.Switch.MushroomHeadSafetyMakeSwitchManual_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="FS533"></a>
#### FS533 · Mushroom-head safety switch (break)

**Variante** · IEC FS466 (direto). Abrir o NF e manter a parada até destravar.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS466](Fichas.md#FS466).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_6_9.html) · `ET.Switch.MushroomHeadSafetyBreakSwitchManual_NEMA` · [Ensaio da família](#f-p4_1_2_6) · [Matriz](Lista.md#p4_1_2_6)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado | 0 ... 1 | Inativo |

<a id="f-p4_1_2_7"></a>
### Pressão

**Ensaio sugerido**  
Conferir limiar e transferência dos contatos com pressão crescente e decrescente.

<a id="FS534"></a>
#### FS534 · Pressure switch (break)

**Variante** · IEC FS470 (configurável). Vincular por TAG e abrir o contato por pressão.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS470](Fichas.md#FS470).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_7_1.html) · `ET.Switch.BreakSwitchLadder_l2Pressure` · [Ensaio da família](#f-p4_1_2_7) · [Matriz](Lista.md#p4_1_2_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS535"></a>
#### FS535 · Pressure switch (make)

**Variante** · IEC FS471 (configurável). Vincular por TAG e fechar o contato por pressão.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS471](Fichas.md#FS471).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_7_2.html) · `ET.Switch.MakeSwitchLadder_l1Pressure` · [Ensaio da família](#f-p4_1_2_7) · [Matriz](Lista.md#p4_1_2_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS536"></a>
#### FS536 · Pressure switch (changeover)

**Variante** · IEC FS472 (configurável). Transferir o comum ao atingir o limiar do pressostato.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS472](Fichas.md#FS472).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_7_3.html) · `ET.Switch.ChangeoverContact_NEMA_l3Pressure` · [Ensaio da família](#f-p4_1_2_7) · [Matriz](Lista.md#p4_1_2_7)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_2_8"></a>
### Proximidade

**Ensaio sugerido**  
Validar alimentação, alvo e função de saída antes de trocar a representação.

<a id="FS537"></a>
#### FS537 · Magnetic proximity switch

**Variante** · IEC FS475 (direto). Detectar campo magnético e comutar a saída.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_B001.

**Compatibilidade .ct** · `E_B001`

Ver também a base IEC em [FS475](Fichas.md#FS475).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_8_1.html) · `ET.Switch.ProximitySwitch_mag_NEMA` · [Ensaio da família](#f-p4_1_2_8) · [Matriz](Lista.md#p4_1_2_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS538"></a>
#### FS538 · Inductive proximity switch

**Variante** · IEC FS476 (direto). Detectar alvo metálico por indução.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_B002.

**Compatibilidade .ct** · `E_B002`

Ver também a base IEC em [FS476](Fichas.md#FS476).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_8_2.html) · `ET.Switch.ProximitySwitch_ind_NEMA` · [Ensaio da família](#f-p4_1_2_8) · [Matriz](Lista.md#p4_1_2_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS539"></a>
#### FS539 · Capacitive proximity switch

**Variante** · IEC FS477 (direto). Detectar mudança de capacitância na face sensora.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_B003.

**Compatibilidade .ct** · `E_B003`

Ver também a base IEC em [FS477](Fichas.md#FS477).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_8_3.html) · `ET.Switch.ProximitySwitch_cap_NEMA` · [Ensaio da família](#f-p4_1_2_8) · [Matriz](Lista.md#p4_1_2_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="FS540"></a>
#### FS540 · Optical proximity switch

**Variante** · IEC FS478 (direto). Comutar pela luz recebida em modo difuso, barreira ou reflexivo.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_B008.

**Compatibilidade .ct** · `E_B008`

Ver também a base IEC em [FS478](Fichas.md#FS478).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_8_4.html) · `ET.Switch.ProximitySwitch_opt_NEMA` · [Ensaio da família](#f-p4_1_2_8) · [Matriz](Lista.md#p4_1_2_8)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Saída de comutação | PNP, NPN | PNP |
| Função de saída | NA, NF | NA |
| Estado manual | 0 ... 1 | Inativo |
| Tempo de comutação | 1e-5 ... 10 s | 0.001 |
| Tensão mínima | 1 ... 300 V | 10 |
| Corrente de repouso a 24 V | 1 ... 10000 mA | 32 |

<a id="f-p4_1_2_9"></a>
### Relés

**Ensaio sugerido**  
Conferir bobina, contatos vinculados e valores de tempo ou contagem após a troca de representação.

<a id="FS541"></a>
#### FS541 · Relay

**Variante** · IEC FS479 (direto). Atuar os contatos de mesma TAG enquanto a bobina recebe alimentação.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS479](Fichas.md#FS479).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_9_1.html) · `ET.Relay.RelayLadder` · [Ensaio da família](#f-p4_1_2_9) · [Matriz](Lista.md#p4_1_2_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Atraso na ligação | 0.01 ... 10000 ms | 10 |
| Atraso na desconexão | 0.01 ... 10000 ms | 8 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS542"></a>
#### FS542 · Relay with switch-on delay

**Variante** · IEC FS481 (direto). Retardar a atuação da bobina e verificar o tempo importado.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_K008.

**Compatibilidade .ct** · `E_K008`

Ver também a base IEC em [FS481](Fichas.md#FS481).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_9_2.html) · `ET.Relay.RelayDelayOnLadder` · [Ensaio da família](#f-p4_1_2_9) · [Matriz](Lista.md#p4_1_2_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS543"></a>
#### FS543 · Relay with switch-off delay

**Variante** · IEC FS482 (direto). Retardar a liberação da bobina.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar.

Ver também a base IEC em [FS482](Fichas.md#FS482).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_9_3.html) · `ET.Relay.RelayDelayOffLadder` · [Ensaio da família](#f-p4_1_2_9) · [Matriz](Lista.md#p4_1_2_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 999 s | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS544"></a>
#### FS544 · Relay counter

**Variante** · IEC FS483 (direto). Comutar ao atingir a contagem e verificar o valor N importado.

**O que falta fazer** · Lote H. Desenhar a variante ANSI/NEMA sobre a peça IEC, com a mesma simulação, e provar. Ligar à classe .ct E_P010.

**Compatibilidade .ct** · `E_P010`

Ver também a base IEC em [FS483](Fichas.md#FS483).

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_2_9_4.html) · `ET.Relay.RelayCounter_NEMA` · [Ensaio da família](#f-p4_1_2_9) · [Matriz](Lista.md#p4_1_2_9)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Contagem | 0 ... 9999 | 5 |
| Resistência | 1 ... 10000 Ohm | 550 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="f-p4_1_3"></a>
## Tecnologia digital

[Voltar ao plano](README.md)

<a id="f-p4_1_3_1"></a>
### Constantes e terminais

**Ensaio sugerido**  
Verificar nível inicial e distribuição do sinal. Impedir que a linha lógica seja tratada como fio de potência.

<a id="FS545"></a>
#### FS545 · Input

**Falta** · Levar a entrada elétrica ao domínio lógico digital.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct SwitchD.

**Compatibilidade .ct** · `SwitchD`

**Legado inativo** · `10200` · Tabela de Entradas (I). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_1.html) · `Digital.Logo.Switch` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS546"></a>
#### FS546 · Output

**Falta** · Aplicar o estado lógico da saída Q no circuito associado.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct OutputQD1.

**Compatibilidade .ct** · `OutputQD1`

**Legado inativo** · `10201` · Tabela de Saídas (Q). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_2.html) · `Digital.Logo.OutputQ` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS547"></a>
#### FS547 · Buffer

**Falta** · Guardar uma marca lógica e inicializar seu valor.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct BufferD.

**Compatibilidade .ct** · `BufferD`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_3.html) · `Digital.Logo.BufferD` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Estado inicial alto | — | Falso |

<a id="FS548"></a>
#### FS548 · Hi Level

**Falta** · Disponibilizar o nível lógico alto.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct SourceTrueD.

**Compatibilidade .ct** · `SourceTrueD`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_4.html) · `Digital.Logo.Hi` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS549"></a>
#### FS549 · Lo level

**Falta** · Disponibilizar o nível lógico baixo.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct SourceFalseD.

**Compatibilidade .ct** · `SourceFalseD`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_5.html) · `Digital.Logo.Lo` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS550"></a>
#### FS550 · Connection (digital)

**Falta** · Adaptar entrada ou saída a uma conexão lógica.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_6.html) · `Digital.Connection` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS551"></a>
#### FS551 · Line (digital)

**Falta** · Transportar estados binários entre componentes digitais.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_7.html) · `Digital.Line` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS552"></a>
#### FS552 · T-junction (digital)

**Falta** · Distribuir o sinal digital sem alterar seu valor.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_1_8.html) · `Digital.MultiPin` · [Ensaio da família](#f-p4_1_3_1) · [Matriz](Lista.md#p4_1_3_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_3_2"></a>
### Funções básicas

**Ensaio sugerido**  
Aplicar todas as combinações e repetir com entradas mantidas. Nas portas por flanco, observar um único ciclo.

<a id="FS553"></a>
#### FS553 · AND

**Falta** · Ativar a saída quando todas as entradas estiverem ativas.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct AndD1.

**Compatibilidade .ct** · `AndD1`

**Legado inativo** · `10000` · Porta Lógica AND (&). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_1.html) · `Digital.Logo.AndThreeInputs` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS554"></a>
#### FS554 · AND with edge triggering

**Falta** · Emitir pulso na transição de entrada da conjunção.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct AndRampD1.

**Compatibilidade .ct** · `AndRampD1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_2.html) · `Digital.Logo.AndThreeInputsWithRamp` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS555"></a>
#### FS555 · NAND

**Falta** · Negar a conjunção das entradas.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct NandD1.

**Compatibilidade .ct** · `NandD1`

**Legado inativo** · `10020` · Porta Lógica NAND. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_3.html) · `Digital.Logo.NandThreeInputs` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS556"></a>
#### FS556 · NAND with edge triggering

**Falta** · Emitir pulso conforme a borda da função NAND.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_4.html) · `Digital.Logo.NandThreeInputsWithRamp` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS557"></a>
#### FS557 · OR

**Falta** · Ativar a saída quando pelo menos uma entrada estiver ativa.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct OrD1.

**Compatibilidade .ct** · `OrD1`

**Legado inativo** · `10010` · Porta Lógica OR (>=1). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_5.html) · `Digital.Logo.OrThreeInputs` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS558"></a>
#### FS558 · NOR

**Falta** · Negar a disjunção das entradas.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct NorD1.

**Compatibilidade .ct** · `NorD1`

**Legado inativo** · `10030` · Porta Lógica NOR. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_6.html) · `Digital.Logo.NorThreeInputs` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS559"></a>
#### FS559 · XOR

**Falta** · Indicar a diferença lógica entre duas entradas.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct XorD1.

**Compatibilidade .ct** · `XorD1`

**Legado inativo** · `10057` · Porta Lógica XOR (=1). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_7.html) · `Digital.Logo.Xor` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS560"></a>
#### FS560 · NOT

**Falta** · Inverter o estado lógico da entrada.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct NotD1.

**Compatibilidade .ct** · `NotD1`

**Legado inativo** · `10056` · Porta Lógica Inversora (NOT). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_2_8.html) · `Digital.Logo.Not` · [Ensaio da família](#f-p4_1_3_2) · [Matriz](Lista.md#p4_1_3_2)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_3_3"></a>
### Funções especiais

**Ensaio sugerido**  
Comparar uma sequência de entradas e instantes com um registro esperado de memória, relógio, saída e reset.

<a id="FS561"></a>
#### FS561 · Logic module

**Falta** · Encapsular a rede lógica, seus estados e o vínculo das entradas e saídas.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct LogoBox.

**Compatibilidade .ct** · `LogoBox`

**Legado inativo** · `10202` · CLP Siemens LOGO! 8 (24RCE). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_1.html) · `Digital.Logo.Logobox` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS562"></a>
#### FS562 · On delay

**Parcial** · Adaptar o atraso ao ligar à entrada binária e ao ciclo lógico.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct SwitchOnDelayD1.

**Base própria parcial** · `9004` Temporizador ao Trabalho (On-Delay)

**Compatibilidade .ct** · `SwitchOnDelayD1`

**Legado inativo** · `10082` · Temporizador Lógico ao Trabalho (TON). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_2.html) · `Digital.Logo.SwitchOnDelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 100 s | 3 |

<a id="FS563"></a>
#### FS563 · Off delay

**Parcial** · Adaptar o atraso ao desligar à entrada binária e ao ciclo lógico.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct SwitchOffDelayD1.

**Base própria parcial** · `9005` Temporizador à Desconexão (Off-Delay)

**Compatibilidade .ct** · `SwitchOffDelayD1`

**Legado inativo** · `10083` · Temporizador Lógico ao Desligar (TOF). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_3.html) · `Digital.Logo.SwitchOffDelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 100 s | 3 |

<a id="FS564"></a>
#### FS564 · On/off delay

**Parcial** · Aplicar atrasos de ligação e desligamento independentes em um bloco digital.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9006` Temporizador Conexão-Desconexão (TON+TOF)

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_4.html) · `Digital.Logo.SwitchOnOffDelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso na ligação | 0 ... 100 s | 3 |
| Tempo de atraso no desligamento | 0 ... 100 s | 6 |

<a id="FS565"></a>
#### FS565 · Retentive on delay

**Parcial** · Memorizar o disparo do temporizador até o reset.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct SwitchSaveOnDelayD1.

**Base própria parcial** · `9004` Temporizador ao Trabalho (On-Delay)

**Compatibilidade .ct** · `SwitchSaveOnDelayD1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_5.html) · `Digital.Logo.SwitchSaveOnDelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 100 s | 3 |

<a id="FS566"></a>
#### FS566 · Latching relay

**Parcial** · Implementar memória RS digital com prioridade definida.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct SelfMaintainingRelayD1.

**Base própria parcial** · `9001` Bobina Biestável (Set / Reset)

**Compatibilidade .ct** · `SelfMaintainingRelayD1`

**Legado inativo** · `10080` · Flip-Flop Biestável RS. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_6.html) · `Digital.Logo.SelfMaintainingRelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS567"></a>
#### FS567 · Pulse relay

**Parcial** · Alternar a memória a cada borda de disparo, com reset.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct ImpulseRelayD1.

**Base própria parcial** · `9002` Bobina de Telerruptor (Pulso Alternado)

**Compatibilidade .ct** · `ImpulseRelayD1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_7.html) · `Digital.Logo.ImpulseRelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS568"></a>
#### FS568 · Wiping Relay - Pulse Output

**Parcial** · Produzir um único pulso de duração programada.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct WipingRelayD1.

**Base própria parcial** · `9015` Gerador de Pulsos

**Compatibilidade .ct** · `WipingRelayD1`

**Legado inativo** · `10097` · Temporizador Lógico Pulso Conexão (TP). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_8.html) · `Digital.Logo.WipingRelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 100 s | 3 |

<a id="FS569"></a>
#### FS569 · Edge-triggered wiping relay

**Parcial** · Lançar pulso temporizado por flanco mesmo se a entrada voltar ao repouso.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9015` Gerador de Pulsos

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_9.html) · `Digital.Logo.EdgeWipingRelay` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo de atraso | 0 ... 100 s | 3 |

<a id="FS570"></a>
#### FS570 · Timer switch

**Parcial** · Comparar o relógio de simulação com a agenda. Falta a interface digital e o calendário completo.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct TimeSwitchD.

**Base própria parcial** · `9014` Interruptor Horário Semanal

**Compatibilidade .ct** · `TimeSwitchD`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_10.html) · `Digital.Logo.TimeSwitch` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Tempo ligado | 0 ... 1000 s | 10 |
| Tempo desligado | 0.1 ... 1000 s | 30 |
| Intervalo de repetição | 0.1 ... 1000 s | 60 |

<a id="FS571"></a>
#### FS571 · Up and down counter

**Parcial** · Contar em ambos os sentidos por entrada de direção e comparar com o ajuste.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct ForAndBackCounterD1.

**Base própria parcial** · `9016` Contador de Pulsos Eletromecânico

**Compatibilidade .ct** · `ForAndBackCounterD1`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_11.html) · `Digital.Logo.ForAndBackCounter` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Contagem | 0 ... 9999 | 5 |

<a id="FS572"></a>
#### FS572 · Symmetric clock generator

**Parcial** · Alternar períodos iguais a partir da habilitação lógica.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct ImpulseGeneratorD1.

**Base própria parcial** · `9007` Relé Intermitente (Pisca-Pisca)

**Compatibilidade .ct** · `ImpulseGeneratorD1`

**Legado inativo** · `10084` · Temporizador Intermitente Lógico. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_12.html) · `Digital.Logo.ImpulseGenerator` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Duração do impulso | 0.0005 ... 100 s | 0.5 |

<a id="FS573"></a>
#### FS573 · Asynchronous pulse generator

**Parcial** · Alternar tempos distintos de saída ligada e desligada.

**O que falta fazer** · Lote F. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar. Ligar à classe .ct AsynchronousImpulseGeneratorD1.

**Base própria parcial** · `9007` Relé Intermitente (Pisca-Pisca)

**Compatibilidade .ct** · `AsynchronousImpulseGeneratorD1`

**Legado inativo** · `10085` · Gerador de Pulsos / Clock Lógico. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_13.html) · `Digital.Logo.AsynchronousImpulseGenerator` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Duração do impulso | 0.01 ... 100 s | 3 |
| Pausa entre impulsos | 0.01 ... 100 s | 1 |

<a id="FS574"></a>
#### FS574 · Frequency trigger

**Falta** · Medir pulsos por intervalo e comutar por frequência.

**O que falta fazer** · Lote F. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_3_3_14.html) · `Digital.Logo.FrequencySwitch` · [Ensaio da família](#f-p4_1_3_3) · [Matriz](Lista.md#p4_1_3_3)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Frequência de ligação | 0.01 ... 9999 Hz | 6 |
| Frequência de desligamento | 0.01 ... 9999 Hz | 2 |
| Intervalo de tempo | 0.001 ... 100 s | 5 |

<a id="f-p4_1_4"></a>
## GRAFCET

[Voltar ao plano](README.md)

<a id="f-p4_1_4_1"></a>
### Etapas, transições e execução

**Ensaio sugerido**  
Verificar marcação inicial, receptividades, disparos simultâneos, sincronização e mapeamento de entradas e saídas.

<a id="FS575"></a>
#### FS575 · Step

**Falta** · Ativar uma etapa e manter seu estado até a transição.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHRECT.

**Compatibilidade .ct** · `GRAPHRECT`

**Legado inativo** · `10101` · GRAFCET Etapa. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_1.html) · `Grafcet.Step` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS576"></a>
#### FS576 · Transition

**Falta** · Avaliar a receptividade e autorizar a evolução das etapas.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHRECT.

**Compatibilidade .ct** · `GRAPHRECT`

**Legado inativo** · `10102` · GRAFCET Transição. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_2.html) · `Grafcet.Transition` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS577"></a>
#### FS577 · Action

**Falta** · Associar ações às etapas ativas e às condições.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHRECT.

**Compatibilidade .ct** · `GRAPHRECT`

**Legado inativo** · `10103` · GRAFCET Ação Associada. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_3.html) · `Grafcet.Action` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS578"></a>
#### FS578 · Synchronization

**Falta** · Sincronizar ramos simultâneos na divergência ou convergência.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHRECT.

**Compatibilidade .ct** · `GRAPHRECT`

**Legado inativo** · `10104` · GRAFCET Divergência em E (=). Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_4.html) · `Grafcet.SyncRule` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS579"></a>
#### FS579 · Partial GRAFCET

**Falta** · Agrupar uma parte do gráfico e manter sua hierarquia.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHRECT.

**Compatibilidade .ct** · `GRAPHRECT`

**Legado inativo** · `10111` · GRAFCET Macro Etapa. Preserva arquivos antigos.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_5.html) · `Grafcet.SubGrafcet` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS580"></a>
#### FS580 · GRAFCET PLC

**Falta** · Executar etapas e transições com 8 entradas e 8 saídas.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_6.html) · `ET.PLC.GrafcetPLC_8I8Q` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS581"></a>
#### FS581 · GRAFCET PLC

**Falta** · Executar etapas e transições com 16 entradas e 16 saídas.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_7.html) · `ET.PLC.GrafcetPLC_16I16Q` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS582"></a>
#### FS582 · GRAFCET PLC

**Falta** · Executar etapas e transições com 32 entradas e 32 saídas.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_8.html) · `ET.PLC.GrafcetPLC_32I32Q` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS583"></a>
#### FS583 · GRAFCET I/O

**Falta** · Ligar variáveis do gráfico aos sinais do circuito.

**O que falta fazer** · Lote G. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct GRAPHIO.

**Compatibilidade .ct** · `GRAPHIO`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_4_1_9.html) · `ET.PLC.GrafcetIO_FS4` · [Ensaio da família](#f-p4_1_4_1) · [Matriz](Lista.md#p4_1_4_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="f-p4_1_5"></a>
## Recursos diversos

[Voltar ao plano](README.md)

<a id="f-p4_1_5_1"></a>
### Elementos auxiliares e de folha

**Ensaio sugerido**  
Salvar e reabrir, comparar o desenho e a exportação. Para elementos ativos, conferir também o vínculo com o dispositivo comandado.

<a id="FS584"></a>
#### FS584 · Connection (mechanical)

**Falta** · Conectar dois eixos e transferir movimento e torque. A associação por TAG não representa esse acoplamento.

**O que falta fazer** · Lote D. Criar a peça própria: desenho, simulação, ajustes e ensaio.

**Para comparar** · Vínculos por TAG. A função desta ficha exige uma solução específica.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_1.html) · `compMechanicalConnection` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS585"></a>
#### FS585 · Valve solenoid

**Direto** · Acionar a válvula associada pela TAG do solenoide.

**O que falta fazer** · Lote D. Provar a peça própria com todos os ajustes e falhas da ficha. Ligar à classe .ct E_Y001.

**Peça própria** · `9003` Bobina de Solenoide / Eletroválvula

**Compatibilidade .ct** · `E_Y001`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_2.html) · `ET.Relay.ValveSolenoid` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1 ... 10000 Ohm | 90 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS586"></a>
#### FS586 · Proportional valve solenoid, position controlled

**Falta** · Converter corrente em deslocamento controlado do carretel.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct VSolProp.

**Compatibilidade .ct** · `VSolProp`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_3.html) · `ET.Relay.ValveContSolenoid` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente máxima | 0.01 ... 10 A | 0.1 |
| Resistência | 1 ... 10000 Ohm | 128 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS587"></a>
#### FS587 · Proportional amplifier, 1-channel

**Falta** · Converter a referência em corrente de comando para um canal.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_4.html) · `ET.Controller.PropAmplifier1Ch` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente máxima | 0.01 ... 30 A | 0.1 |
| Degrau de corrente | 0 ... 25 % | 0 |
| Resistência | 1 ... 10000 Ohm | 100 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS588"></a>
#### FS588 · Proportional amplifier, 2-channel

**Falta** · Converter a referência em corrente de comando para dois canais.

**O que falta fazer** · Lote E. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_5.html) · `ET.Controller.PropAmplifier2Ch` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Corrente máxima | 0.01 ... 30 A | 0.1 |
| Degrau de corrente | 0 ... 25 % | 0 |
| Resistência | 1 ... 10000 Ohm | 100 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS589"></a>
#### FS589 · Valve solenoid

**Parcial** · Acionar a válvula pelo solenoide na representação em escada.

**O que falta fazer** · Lote H. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `9003` Bobina de Solenoide / Eletroválvula

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_6.html) · `ET.Relay.ValveSolenoidLadder` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

**Ajustes de operação**

| Parâmetro | Faixa ou opções | Padrão |
|---|---|---|
| Resistência | 1 ... 10000 Ohm | 90 |
| Tensão mínima | 0.1 ... 300 V | 20 |

<a id="FS590"></a>
#### FS590 · Distance rule

**Falta** · Posicionar sensores ao longo do curso do cilindro. Conferir a classe importada e a escala intermediária.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct R_SCHALT.

**Compatibilidade .ct** · `R_SCHALT`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_7.html) · `Mech.FS3.DistanceRule` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS591"></a>
#### FS591 · Status indicator

**Ferramenta** · Mostrar o estado inicial e o estado durante a simulação.

**O que falta fazer** · Lote I. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Visualização de estados

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_8.html) · `compStatusIndicator` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS592"></a>
#### FS592 · Cam switch

**Parcial** · Acionar por came e indicar a condição inicial do rolete.

**O que falta fazer** · Lote D. Completar a peça própria: o que falta à função, aos ajustes e ao desenho, e provar.

**Base própria parcial** · `PSG1` Fim de curso pneumático 3/2 · `PVWM3` Válvula 3/2 rolete

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_9.html) · `compCamSwitch` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS593"></a>
#### FS593 · Text

**Ferramenta** · Inserir anotação livre na folha.

**O que falta fazer** · Lote I. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Texto

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_10.html) · `compText` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS594"></a>
#### FS594 · State diagram

**Falta** · Registrar o estado das peças ao longo do tempo ou do curso.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio. Ligar à classe .ct DIAGRAM.

**Compatibilidade .ct** · `DIAGRAM`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_11.html) · `compSimDiagram` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS595"></a>
#### FS595 · Functional diagram

**Falta** · Traçar a sequência funcional dos movimentos e sinais.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_12.html) · `compFunctionalDiagram` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS596"></a>
#### FS596 · Parts list

**Ferramenta** · Gerar a tabela na folha. Falta importar o objeto PART_LIST e conferir as colunas.

**O que falta fazer** · Lote I. Provar a ferramenta da folha: gravar, exportar e importar. Ligar à classe .ct PART_LIST.

**Configuração ou ferramenta** · Lista de peças

**Compatibilidade .ct** · `PART_LIST`

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_13.html) · `compPartsList` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS597"></a>
#### FS597 · Rectangle

**Ferramenta** · Desenhar contornos retangulares na folha.

**O que falta fazer** · Lote I. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Retângulo

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_14.html) · `compRectangle` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS598"></a>
#### FS598 · Ellipse

**Ferramenta** · Desenhar círculos e elipses na folha.

**O que falta fazer** · Lote I. Provar a ferramenta da folha: gravar, exportar e importar.

**Configuração ou ferramenta** · Elipse

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_15.html) · `compEllipse` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.

<a id="FS599"></a>
#### FS599 · Bitmap

**Falta** · Posicionar imagem raster no esquema. Conferir persistência, escala e exportação.

**O que falta fazer** · Lote I. Criar a peça própria: desenho, simulação, ajustes e ensaio.

[Ficha e ilustrações da Art Systems](https://www.art-systems.de/www/site/en/fluidsim/comp-lib/html/p4_1_5_1_16.html) · `compBitmap` · [Ensaio da família](#f-p4_1_5_1) · [Matriz](Lista.md#p4_1_5_1)

Sem tabela específica de ajustes ou falhas na ficha consultada.
