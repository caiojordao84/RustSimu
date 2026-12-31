# As peças

O catálogo, o desenho de cada peça em cada estado, os bornes, o papel que tem no esquema e as TAGs.

Não calcula tensões nem pressões: isso é de `sim`. Os desenhos não estão aqui, mas em [`simbolos/`](../../../../simbolos/README.md) e em [`desenhos/`](../../desenhos/README.md).

**Usa:** `text`, `base`, `model`.

| Ficheiro | O que tem |
|---|---|
| `bands.rs` | O código de cores de uma resistência: quatro, cinco ou seis faixas |
| `canonical.rs` e [`canonical/`](canonical/README.md) | As duas bibliotecas com que o programa vem: `IEC`, a nossa, e `QET`, a do QElectroTech |
| `config.rs` | O que as propriedades de uma peça querem dizer: a válvula de um atuador, a saída de um detetor, a posição de uma seletora… |
| `contacts.rs` | A numeração dos contactos (13-14, 21-22…) e os que uma TAG já tem ocupados |
| `dictionary.rs` e [`dictionary/`](dictionary/README.md) | O dicionário das peças: o conceito de cada uma, igual venha ela do nosso catálogo ou de outro programa |
| `drawing.rs` | Qual é o desenho de uma peça: o ficheiro de cada estado, os bornes no sítio e os textos |
| `fluidsim_kb.rs` e [`fluidsim_kb/`](fluidsim_kb/README.md) | Catálogo FluidSIM `ep.kb` (72 classes) → conceitos do RustSimu |
| `grid_fit.rs` | Ajuste dos símbolos SVG à grade: todo borne cai num múltiplo de 6 u ou, quando o espaçamento do desenho não o permite, de 3 u |
| `grid_norm.rs` | Pôr na grelha o que vem de fora: as peças de um `.cad` e as imagens |
| `identity.rs` | Que peça é e quanto ocupa: o nome, o código, se é uma peça que se compra, e a caixa dela |
| `params.rs` e [`params/`](params/README.md) | Os ajustes e as falhas de cada peça: o nome, a unidade, a faixa e o valor inicial, declarados uma só vez |
| `pins.rs` | Os bornes das peças do catálogo, nas medidas do ficheiro |
| `primitives.rs` | As linhas, elipses, arcos e textos com que se desenha uma peça sem SVG |
| `role.rs` | O papel de uma peça no esquema: aparelho com TAG própria ou contacto de outro |
| `proportional.rs` | O cartão de valores pedidos, os solenoides e os amplificadores proporcionais (1156 a 1160): a régua, o valor escolhido e a borboleta |
| `control.rs` | As peças de controlo (1135 a 1155): que bornes tem cada uma, e a marca que corre pela régua do desenho |
| `sensors.rs` | O que um sensor de medida mostra no desenho: a marca que corre pela rampa, o ponteiro, a seta da haste e as lâmpadas das saídas |
| `shafts.rs` | Os encaixes do veio de uma máquina, que não são bornes |
| `state.rs` | O que o estado da simulação muda no desenho: lâminas, núcleos, losangos e triângulos cheios |
| `svg_symbol.rs` e [`svg_symbol/`](svg_symbol/README.md) | O desenho de uma peça a partir do SVG dela: lê-se uma vez, na nossa escala, e guarda-se |
| `svg_text.rs` | O SVG de uma peça como texto, para as miniaturas: cores do tema e peças sem ficheiro |
| `symbols_retired.rs` | Peças retiradas do programa: lógica digital, Ladder, GRAFCET, CLP e Arduino |
| `tags.rs` | A próxima TAG livre de cada tipo de aparelho |
| [`catalog/`](catalog/README.md) | O catálogo elétrico |
| [`pneu/`](pneu/README.md) | As peças de ar e de óleo |
| `held.rs` | O indicador de estado: com a simulação parada, a peça que o circuito já deixa atuada desenha-se atuada, com a seta |
