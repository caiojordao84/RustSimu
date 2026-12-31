# O painel de propriedades

O que o painel mostra de cada família de peças.

O que cada propriedade muda na peça está em `rustsimu_core::editing::properties`.

| Ficheiro | O que tem |
|---|---|
| `details.rs` | O que é igual em todas: a biblioteca, os bornes, os artigos e as ligações |
| `drawing.rs` | Fios, cabos, textos, imagens, tabelas e formas |
| `electric.rs` | Peças elétricas: contactos, bobinas, detetores, atuadores, fontes e lâmpadas |
| `fluids.rs` | Peças de ar e de óleo, e as válvulas configuráveis |
| `params.rs` | Os ajustes e as falhas que a peça declara: saem da declaração, sem janelas escritas à mão |
| `ruler.rs` | A régua de distâncias: o cilindro dela, o lugar e o sensor de cada marca |
