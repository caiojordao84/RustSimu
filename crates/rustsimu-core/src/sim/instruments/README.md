# Os aparelhos de medida

O que cada aparelho faz às tensões e às correntes da rede, e como os da folha as recebem no fim de cada passo. O que cada um guarda está em [`model/instruments`](../../model/instruments/README.md).

**Usa:** `model`, `symbols::params` e [`solver`](../solver/README.md).

| Ficheiro | O que tem |
|---|---|
| `panel.rs` | A janela de um aparelho: as leituras uma a uma, os botões que se rodam, as posições do seletor e a tabela em CSV |
| `screen.rs` | O gráfico de uma grandeza, o ecrã do osciloscópio e os cursores |
| `sensors.rs` | A resistência que depende da força e a roda dentada do sensor Hall |
| `settings.rs` | O que os ajustes de cada aparelho pedem, o que ele mostra no visor e os avisos dele |
| `sheet.rs` | O fim de um passo: cada aparelho da folha junta o que a rede lhe deu |
| `tester.rs` | A corrente de ensaio do ohmímetro, da continuidade, do ensaio de díodos e do capacímetro |

As contas provam-se em [`tests/simulacao/instrumentos.rs`](../../../tests/simulacao/instrumentos.rs), com os valores de C36 a C48, e na folha em [`tests/pecas/aparelhos.rs`](../../../tests/pecas/aparelhos.rs), `multimetro.rs`, `osciloscopio.rs` e `janela.rs`, na mesma pasta.
