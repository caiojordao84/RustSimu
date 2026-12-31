# Os desenhos do ar e do óleo

Um `*.svg` por peça e por estado: `_rest` em repouso, `_act` acionada, `_left` e `_right` com ar só
de um lado, `_reverse` a girar ao contrário, `_total` a mostrar litros, `_closed` com a passagem fechada,
`_open` com um engate solto, `_relief` e `_discharge` a deitar óleo ao reservatório, `_refill` a ir buscá-lo lá, `_free` com a retenção aberta, `_limited` com o curso no limitador, `_reduced` com a bomba a dar menos, `_clogged` entupido e, nos copos, `_water` com condensado. Seguem o estilo de
[Pecas-Fluidos-Novo-Estilo.md](../../../Docs/normas/Pecas-Fluidos-Novo-Estilo.md).

| Pasta | O que tem |
|---|---|
| `atuadores-eletrovalvula/` | Cilindros, pinça e motores de ar com a eletroválvula embutida |
| `cilindros-motores/` | Cilindros de óleo, simuladores de carga e motores de ar e de óleo; os que são cilindros, os rotativos e os músculos são desenhados em código |
| `fontes-ar/` | Compressores, reservatórios, e tratamento do ar |
| `hidraulica/` | Unidades, bombas, centrais, direções, reservatório, acumuladores, filtro, permutadores, distribuidores, válvulas, reguladoras e divisores de óleo |
| `outras-valvulas-ar/` | Válvulas de ar que não são direcionais: retenções, reguladoras de caudal e de pressão, compensadores, contador e temporizadores |
| `proporcionais/` | As peças que abrem à medida do comando. Além do repouso e do fim: `_mid` a meio, e `_start` o princípio do curso de uma alavanca |
| `sensores-medicao/` | Pressostatos, vacuostatos, manómetros, indicador, caudalímetros, conversor de pressão e os sensores de medida |
| `vacuo-blocos-ar/` | Geradores de vácuo, ventosa e economizadora; válvulas que a pressão comuta, temporizadores com reservatório, módulos de passo, sequenciador, comando bimanual e blocos redundantes |

Nem todos são lidos pelo programa; os que são vão dentro dele ao compilar. As válvulas direcionais, os cilindros e outras peças que mudam com as
propriedades são desenhados em código, em [`src/symbols/pneu/`](../src/symbols/pneu/README.md), com as medidas
destes ficheiros: os da raiz (`actuators.svg` e `valve_…`) são o modelo delas. Quem muda um, muda o outro.

As peças elétricas estão em [`simbolos/`](../../../simbolos/README.md).
