# As peças de ar e de óleo

O desenho de cada uma em cada estado, as vias, os dados técnicos e a válvula configurável.

Todas as vias são sempre desenhadas. O teste `todas_as_pecas_de_ar_e_oleo_mostram_as_vias` vigia isto.

Não calcula pressões: isso é da crate `fluidos`, chamada por `sim/fluids.rs`.

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | Peças de ar com dados técnicos ou desenho próprios: reguladora de caudal e válvulas 5/3 |
| `alimentacao_oleo.rs` | O que dá, guarda e trata o óleo: unidades, bombas, centrais, direções, acumuladores, filtros, permutadores e distribuidores |
| `atuadores_oleo.rs` e [`atuadores_oleo/`](atuadores_oleo/README.md) | Os atuadores de óleo que não são cilindros: simuladores de carga e o atuador rotativo |
| `atuadores.rs` | Atuadores com a eletroválvula embutida (`10500` a `10509`), no estilo dos cilindros de ar |
| `blocos.rs` | Os blocos de válvulas de ar: as peças, as vias e o desenho de cada estado |
| `bloqueio.rs` | Bloqueio, caudal, pressão e comutação do ar: as peças, as vias e o desenho de cada estado |
| `bloqueio_oleo.rs` e [`bloqueio_oleo/`](bloqueio_oleo/README.md) | O bloqueio e a pressão do óleo: retenções, limitadoras, contrabalanço, sequência, prioridade, redutoras, compensadores e cartuchos |
| `bornes_v3.rs` | Onde as válvulas tinham os bornes até à versão 3 da grelha, para religar projetos antigos |
| `caudal_oleo.rs` e [`caudal_oleo/`](caudal_oleo/README.md) | O caudal do óleo: bocais, orifícios, reguladoras compensadas, divisores e a válvula de lavagem |
| `cilindro.rs` e [`cilindro/`](cilindro/README.md) | Cilindros de ar e de óleo: as peças, a posição do êmbolo e o que as câmaras têm |
| `classe.rs` | A peça de ar ou de óleo que uma peça da folha é, e os nomes das vias dela |
| `estados.rs` | O que é comum às peças de ar desenhadas em ficheiros: o conceito e o desenho a meio caminho entre dois estados |
| `giratorios.rs` | Os motores de ar e os atuadores rotativos, também o desenho do de óleo |
| `hidraulica.rs` | Peças hidráulicas simuláveis: classes, dados técnicos e símbolos ISO 1219 |
| `instrumentos.rs` | Gerador de sinal, voltímetro e controladores de malha: os instrumentos dos circuitos com sensores analógicos |
| `medida_oleo.rs` e [`medida_oleo/`](medida_oleo/README.md) | Os medidores de óleo: manómetro diferencial, indicador de pressão e medidores de vazão |
| `medidores.rs` | Os medidores de ar: manómetro diferencial, indicador de pressão e medidores de vazão |
| `motores.rs` | O motor de óleo e o do atuador `10509` |
| `musculos.rs` | Os músculos pneumáticos, sozinhos ou com cilindros ao lado |
| `palette.rs` | As peças de ar e de óleo que a biblioteca mostra, com os desenhos prontos a usar na folha |
| `pecas_valvula.rs` | Partes das válvulas direcionais, com as medidas de `desenhos/`: setas, vias fechadas, escapes e acionamentos |
| `pressao.rs` | Cor e leitura de um tubo durante a simulação, a partir da pressão do seu troço |
| `qet_hidraulico.rs` | Símbolos hidráulicos do QElectroTech que entram na simulação |
| `qet_map.rs` | Que peça de ar nossa é cada símbolo pneumático do QElectroTech |
| `svg_editaveis.rs` | Central hidráulica, válvulas de óleo e medição desenhadas em SVG editável (`desenhos/hidraulica` e `sensores-medicao`) |
| `proporcionais.rs` | Válvulas, reguladores e bomba proporcionais, e as de alavanca: a régua mostra o carretel ou o comando |
| `sensores.rs` | Os sensores de medida: a parte de ar ou de óleo, que lê a pressão ou a vazão e a passa à parte elétrica |
| `symbols.rs` e [`symbols/`](symbols/README.md) | O SVG de cada peça de ar ou de óleo, com os bornes na nossa grelha |
| `tela.rs` | O papel em que se desenham os atuadores de ar: as formas por camadas e as vias com o nome |
| `tratamento.rs` | Compressores, reservatórios e o tratamento do ar: as peças, as vias e o desenho de cada estado |
| `vacuo.rs` | Os geradores de vácuo, a ventosa e a economizadora: as vias e o desenho de cada estado |
| `valvula.rs` e [`valvula/`](valvula/README.md) | A válvula direcional configurável, no modelo da janela "Configure Way Valve" do FluidSIM |
| `valvulas_ar.rs` | A fonte de ar |
| `valvulas_fixas.rs` | As válvulas direcionais que já vêm feitas na biblioteca |
| `regua.rs` e [`regua/`](regua/README.md) | A régua de distâncias: as marcas dos sensores ao longo do curso de um cilindro |
