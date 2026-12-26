# Todos os bornes na grelha

**Decidido em** 09/11/2026 e 17/12/2026.

## O que se decidiu

O módulo é de 48 px, 6 unidades da folha ou 4 mm no papel. Um borne fica num múltiplo do módulo ou, se o desenho não o permitir, de meio módulo (3 unidades).

Uma peça de outro programa é ajustada ao ser lida. Quando uma peça nossa muda de medida, os projetos antigos **religam os fios ao abrir**, uma só vez.

## Porquê

Um fio só liga se acabar exatamente no borne. Metade dos símbolos de fora tinha bornes fora da grelha, e os fios pareciam ligados sem o estarem.

## O que ficou de fora

Mudar os bornes de uma peça para acertar com um desenho. Corrige-se o desenho, nunca o borne.

## Onde se vê

As medidas estão em [Padronizacao-Grid-Bornes-SVG.md](../normas/Padronizacao-Grid-Bornes-SVG.md). No código, `symbols/grid_fit.rs` e `files/grid_migration.rs`; o teste `simbolos/grelha.rs` percorre o catálogo inteiro.
