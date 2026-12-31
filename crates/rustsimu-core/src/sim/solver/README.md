# Um passo da simulação

Por ordem: a tensão das alimentações, os caminhos que as peças deixam, as cargas e os contactos. Repete até nada mudar.

Não decide o que é cada peça: pergunta a [`rules/`](../rules/README.md).

| Ficheiro | O que tem |
|---|---|
| `blocks.rs` e [`blocks/`](blocks/README.md) | Os blocos de controlo, o comparador, o PID e a realimentação de estado, em diagrama e na rede. A folha usa-os por `grid/controls.rs` |
| `cascade.rs` | Que peças ficam atuadas: repete o cálculo até nada mudar. Uma volta que deixa as peças como estavam não se repete |
| `contacts.rs` | Que contactos ficam atuados: à mão, pela bobina, pelo tempo, por um cilindro ou por um disparo |
| `comparator.rs` | O comparador com histerese: liga a saída aos 24 V e atua os contactos com a TAG dele |
| `control.rs` e [`control/`](control/README.md) | O comando e a proteção no tempo: bobinas, temporizadores, disparos, segurança, acionamentos e automóvel. Por agora só na bancada |
| `control_parts.rs` | O que cada peça de controlo mostra na folha: a marca na régua e a tensão na saída |
| `grid.rs` e [`grid/`](grid/README.md) | As tensões e as correntes da folha, pelas propriedades das peças |
| `impulses.rs` | As bobinas que se lembram: retenção, telerruptor, contador e interruptor horário |
| `interlocks.rs` | Pares de contactores com encravamento mecânico |
| `loads.rs` | O que fica ligado com a tensão que chega: bobinas, lâmpadas, fontes e cargas de fora |
| `mains.rs` | As alimentações com vários condutores, a ponte, o transformador trifásico e o que as fontes pedem à entrada |
| `pages.rs` | Um projeto com várias folhas, em que uma bobina comanda os contactos das outras. Uma folha só elétrica que não recebe nada de novo fica como está |
| `paths.rs` | Que bornes cada peça liga entre si, com os contactos no estado em que estão |
| `proportional.rs` e [`proportional/`](proportional/README.md) | A parte elétrica das válvulas proporcionais: o cartão, o amplificador e os solenoides. Por agora só na bancada |
| `sensors.rs` e [`sensors/`](sensors/README.md) | A parte elétrica dos sensores de medida (1124 a 1134): de quem recebe a leitura, quando está alimentada e o que põe nas saídas |
| `groups.rs` | Num projeto com malhas, que folhas têm de dar o passo juntas |
| `shares.rs` | Em quantas partes se faz um passo: numa malha com uma válvula proporcional, em partes de 5 ms no máximo |
| `signals.rs` e [`signals/`](signals/README.md) | Os sinais analógicos: a ligação de um sensor pela TAG, a escala, as saídas em tensão e em corrente e a leitura por períodos. Na folha usam-se a ligação pela TAG e a saída em corrente; o resto, por agora, só na bancada |
| `sources.rs` | As tensões das fontes da folha e a amostra dos geradores no instante pedido |
| `supply.rs` | A tensão em cada nó: das alimentações, pelos fios e contactos, e através de transformadores e fontes |
| `unwired.rs` | O estado das peças de uma folha sem um único fio: nada recebe tensão |
| `values.rs` e [`values/`](values/README.md) | Tensões e correntes instantâneas nos ramos da folha e na bancada, com bobinas, condensadores e transformadores |

## Medir um circuito

O [ensaio da rede](../../../tests/simulacao/valores.rs) corre com
`cargo test -p rustsimu-core --test simulacao valores:: -- --include-ignored --nocapture`.
Inclui a LE01 inteira com cargas de ensaio de 1 kΩ; esse projeto não vai no repositório, e sem ele o ensaio fica por correr (tirar o `--include-ignored`). O tempo impresso mede uma amostra em todas as folhas, sem desenho.

- `values::Circuit` liga ramos entre nós. Uma fonte num nó fixa o seu potencial. Uma fonte entre dois nós fixa a diferença e também dá a corrente que fornece. Numa ilha isolada, um nó serve de referência local.
- `values::Meter` lê os fios e os contactos da folha depois de assentar o comando. A bancada indica os ramos pelo identificador da peça e os índices dos bornes a partir de zero. Indicar todos os polos de cada peça medida. O medidor conserva a carga e a corrente entre amostras. Usar um por folha e criar outro ao reiniciar a simulação.
- A tensão e a corrente são instantâneas, do primeiro borne para o segundo. O passo é em segundos. Em alternada é preciso amostrar dentro do período, por exemplo de 0,2 em 0,2 ms a 50 Hz. As alimentações antigas usam 24 V em contínua e 230 V eficazes por fase a 50 Hz. A terra de proteção não fixa o zero.
- O cálculo usa Radau IIA, de ordem 3. A 100 passos por período, uma ressonância fica a menos de 0,5% e 1°. `charge` dá a carga ou a corrente inicial, `transformer` junta dois enrolamentos ideais, `replace` abre ou fecha um contacto, e `stored` diz a energia guardada. O díodo de ensaio tem limiar, resistência direta e 1 TΩ em bloqueio. Um curto numa fonte ideal não tem corrente finita determinada. Se a conta falhar, mantém-se a última amostra válida.

A folha usa `Circuit` só nas malhas em que os fasores não chegam ([`grid/timed.rs`](grid/README.md)): o que ela mostra e decide vem de `grid/`. O `Meter` é só da bancada. Não altera os comandos, as proteções nem as cores. As impedâncias de ensaio não são dados de catálogo. As fontes ajustáveis, o conversor CC/CC e a fonte CA/CC monofásica dão a tensão de saída à bancada. A corrente entre folhas, as perdas nos cabos e as saídas dos variadores ficam de fora. A opção Perfil usa uma onda trapezoidal de ensaio. Na simulação de comando, um gerador de 10 Hz ou mais conta pelo valor médio e eficaz, seja qual for o passo. Abaixo disso é amostrado no fim do passo, e vê-se piscar.
