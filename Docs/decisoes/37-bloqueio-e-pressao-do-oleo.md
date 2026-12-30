# Uma válvula de óleo é um conjunto de passagens que a pressão abre

**Decidido em** 28/12/2026. O utilizador aprovou os desenhos e as 43 peças a funcionar no mesmo dia.

## O que se decidiu

- **As 43 fazem-se da mesma maneira.** Cada uma é uma ou mais passagens, com `Q = abertura · √(Δp/R)`. A abertura vai de 0 a 1 conforme a soma das pressões que empurram, com as áreas de cada uma, contra a mola. Uma peça nova diz só quais são as passagens e o que as empurra.
- **Nenhuma abre de repente.** Entre começar a abrir e estar toda aberta há uma faixa de pressão, que é um ajuste da ficha. Uma limitadora a 30 bar com 6 l/min fica por isso a 44 bar.
- **As que reduzem fecham ao chegar ao ajuste** e estão todas abertas uma faixa abaixo dele. A pressão à saída fica sempre um pouco abaixo da regulada.
- **A de duas pressões deixa passar a mais baixa** das duas entradas, e nada se só uma tiver pressão.
- **Regulam-se com a simulação a correr,** com um cursor. As que têm duas molas, e as duas alavancas do comando manual, regulam-se uma de cada vez.
- **Uma limitadora acabada de colocar começa a abrir a 30 bar,** como na ficha. Eram 50.
- **Um projeto antigo dá o que dava.** Ao abrir, a limitadora fica com a pressão, a faixa de meio bar e a perda de então; a retenção, com a perda de 0,0005; o pressostato solta 15 % abaixo do ajuste.

## O que muda na conta

A procura das pressões podia parar a meio de um salto e dar, no primeiro passo, mais do que a máxima da bomba. Agora nenhum salto passa a maior das máximas, e um passo encurtado não conta como resultado.

## Onde nos afastamos da ficha

- **O orifício do sinal de carga da válvula de prioridade (FS197)** vai até 10 000. A referência dá 1450 de início e 1000 de máximo, que não podem ser os dois verdade.

## O que ficou de fora

- **As massas das peças móveis.** Abrem e fecham com a pressão do momento, sem inércia.
- **As reguladoras de caudal** e os divisores são da família seguinte.

## Onde se vê

- O cálculo: `crates/fluidos/src/oleo.rs` e `rede/sistema.rs`. As peças: `sim/fluids/oil_flow.rs`, e os ajustes em `symbols/params/oil_flow.rs`.
- As provas: `tests/pecas/bloqueio_oleo.rs`, `pressao_oleo.rs`, `reguladas_oleo.rs` e `cursores_oleo.rs`. O valor esperado vem de uma conta à parte, em `bloqueio_oleo/conta.rs`.
- O exemplo: `Projetos/Fixar com Pressão Reduzida.toml`.
