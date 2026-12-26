# O ecrã e o papel mostram o mesmo

**Decidido em** 08/11/2026, 23/12/2026 e 25/12/2026.

## O que se decidiu

- O núcleo diz que formas a folha tem, e a aplicação só as pinta. As exportações usam as mesmas medidas.
- A folha do ecrã tem o tamanho do papel (A4 deitado: 330 × 233,3 unidades).
- Os textos medem-se em **unidades da folha**, nunca em píxeis.
- O PDF e o SVG são vetoriais, com o tipo de letra incluído.

## Porquê

Quando cada saída tinha as suas contas, a moldura saía cortada no papel e, ao afastar, os textos saltavam para fora das caixas.

## O que ficou de fora

Um tamanho mínimo ou máximo de letra no ecrã.

## Onde se vê

`sheet/sheet_view.rs`, `base/scene.rs` e `sheet/title_block/layout.rs`; o teste `folha/medida.rs`.
