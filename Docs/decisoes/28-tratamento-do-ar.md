# O ar traz água, e o tratamento tira-a

**Decidido em** 27/12/2026. O utilizador aprovou os desenhos no mesmo dia, com as vias da `PPE2` a passarem de 240 para 96 px.

## O que se decidiu

- **O ar leva consigo temperatura, água e óleo**, além da pressão. Um filtro ou um separador fica com a água que o ar já não consegue levar àquela pressão e temperatura; um secador, um arrefecedor e um lubrificador mudam o que segue para diante.
- **A água junta-se num copo** e sai pelo dreno: à mão, com o botão premido, ou sozinha quando o copo chega ao nível. Depois da água sai ar.
- **Um compressor tem ciclo:** para na pressão do ajuste, volta a arrancar quando ela cai um décimo, e parado não deixa o ar voltar.
- **As reguladoras aliviam:** com pressão a mais na saída, deitam-na fora.
- **As unidades de conservação e a válvula de partida começam em 0,4 MPa**, o valor da ficha. Um projeto antigo fica com a pressão que tinha.
- **Uma saída solta do distribuidor fica fechada**, como um engate rápido.
- **O filtro entupido** deixa passar o caudal que se escolher, zero incluído.
- **O tubo, a via e a derivação** (FS018 a FS020) são ferramentas da folha: provam-se, mas não são peças da biblioteca.

## O que se assumiu

As fichas não dão estes números:

| | |
|---|---|
| Ar que se aspira | 25 °C, com 16,1 g de água por m³ |
| Copo | 10 ml; o dreno automático abre aos 5 ml e fecha aos 0,5 |
| Dreno aberto | 5 ml de água por segundo a 6 bar; depois, 100 l/min de ar |
| Arrefecedor | Sai a 35 °C |
| Secador | Orvalho a 3 °C, à pressão da rede |
| Lubrificador | 50 mg de óleo por m³ |
| Reguladora | Fecha ao longo de 0,5 bar |

## O que ficou de fora

- A temperatura não muda a pressão: um depósito não arrefece nem baixa por isso.
- O óleo e a água não gastam nem travam os cilindros.
- O consumo elétrico do compressor, que vem com as máquinas (lote D).

## Onde se vê

`crates/fluidos/src/motor/{tratamento,qualidade}.rs`; `sim/fluids/treatment.rs`, `symbols/pneu/tratamento.rs` e `symbols/params/supply.rs` no núcleo; as provas em `tests/pecas/tratamento.rs`, contra uma conta feita à parte.
