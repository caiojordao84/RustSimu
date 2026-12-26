# As peças de ar e de óleo

O desenho de cada uma em cada estado, as vias, os dados técnicos e a válvula configurável.

Todas as vias são sempre desenhadas. O teste `todas_as_pecas_de_ar_e_oleo_mostram_as_vias` vigia isto.

Não calcula pressões: isso é da crate `fluidos`, chamada por `sim/fluids.rs`.

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | Peças de ar com dados técnicos ou desenho próprios: reguladora de caudal e válvulas 5/3 |
| `atuadores.rs` | Atuadores com a eletroválvula embutida (`10500` a `10509`), no estilo dos cilindros de ar |
| `bornes_v3.rs` | Onde as válvulas tinham os bornes até à versão 3 da grelha, para religar projetos antigos |
| `cilindro.rs` | Cilindros de ar e de óleo, com o desenho feito pelo utilizador (as peças-base do novo estilo) |
| `classe.rs` | A peça de ar ou de óleo que uma peça da folha é, e os nomes das vias dela |
| `hidraulica.rs` | Peças hidráulicas simuláveis: classes, dados técnicos e símbolos ISO 1219 |
| `instrumentos.rs` | Gerador de sinal, voltímetro e controladores de malha: os instrumentos dos circuitos com sensores analógicos |
| `motores.rs` | Motores de ar e de óleo |
| `palette.rs` | As peças de ar e de óleo que a biblioteca mostra, com os desenhos prontos a usar na folha |
| `pecas_valvula.rs` | Partes das válvulas direcionais, com as medidas de `desenhos/`: setas, vias fechadas, escapes e acionamentos |
| `pressao.rs` | Cor e leitura de um tubo durante a simulação, a partir da pressão do seu troço |
| `qet_hidraulico.rs` | Símbolos hidráulicos do QElectroTech que entram na simulação |
| `qet_map.rs` | Que peça de ar nossa é cada símbolo pneumático do QElectroTech |
| `svg_editaveis.rs` | Central hidráulica, válvulas de óleo e medição desenhadas em SVG editável (`desenhos/hidraulica` e `sensores-medicao`) |
| `symbols.rs` e [`symbols/`](symbols/README.md) | O SVG de cada peça de ar ou de óleo, com os bornes na nossa grelha |
| `valvula.rs` e [`valvula/`](valvula/README.md) | A válvula direcional configurável, no modelo da janela "Configure Way Valve" do FluidSIM |
| `valvulas_ar.rs` | As outras válvulas de ar, as fontes e o tratamento do ar |
| `valvulas_fixas.rs` | As válvulas direcionais que já vêm feitas na biblioteca |
