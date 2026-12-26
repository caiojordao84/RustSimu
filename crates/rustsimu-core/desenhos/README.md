# Os desenhos do ar e do óleo

Um `*.svg` por peça e por estado: `_rest` em repouso, `_act` acionada. Seguem o estilo de
[Pecas-Fluidos-Novo-Estilo.md](../../../Docs/normas/Pecas-Fluidos-Novo-Estilo.md).

| Pasta | O que tem |
|---|---|
| `atuadores-eletrovalvula/` | Cilindros, pinça e motores de ar com a eletroválvula embutida |
| `cilindros-motores/` | Cilindros e motores de ar e de óleo |
| `fontes-ar/` | Compressor, tratamento do ar, gerador de vácuo e ventosas |
| `hidraulica/` | Bomba, reservatório, acumulador e válvulas de óleo |
| `outras-valvulas-ar/` | Válvulas de ar que não são direcionais |
| `sensores-medicao/` | Pressostatos, vacuostatos, manómetros e conversor |

Nem todos são lidos pelo programa; os que são vão dentro dele ao compilar. As válvulas direcionais, os cilindros e outras peças que mudam com as
propriedades são desenhados em código, em [`src/symbols/pneu/`](../src/symbols/pneu/README.md), com as medidas
destes ficheiros: os da raiz (`actuators.svg` e `valve_…`) são o modelo delas. Quem muda um, muda o outro.

As peças elétricas estão em [`simbolos/`](../../../simbolos/README.md).
