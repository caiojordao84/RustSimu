# A alimentação de óleo segue a ficha de cada peça

**Decidido em** 27/12/2026. O utilizador aprovou os 23 desenhos no mesmo dia.

## O que se decidiu

- **Uma bomba dá rotação vezes cilindrada,** menos a fuga. Perto da pressão máxima deixa de dar.
- **Uma bomba com motor só trabalha com ele a rodar.** Sem a ligação escrita, roda sempre, para se poder ensinar só o óleo.
- **A de caudal variável e a bomba-motor** regulam-se com a simulação a correr, na janela que os variadores já tinham. A bomba-motor muda de sentido com o sinal da rotação, e sem motor passa a ser rodada pelo óleo.
- **A bomba movida a ar é um pistão de verdade:** cada curso suga e empurra uma quantidade de óleo, e a pressão que alcança é a do ar vezes a relação das áreas.
- **Uma central com sensor de carga** dá o óleo que a carga pede, com a pressão dela mais a da mola. A que tem corte encolhe a bomba na pressão máxima; a outra tem uma limitadora no sinal.
- **A unidade de direção** dá óleo conforme o binário no volante, de −10 a 10 N·m, e guia-se à mão se faltar a pressão.
- **Um acumulador segue o gás dele:** `p·Vⁿ` não muda. O bloco de segurança tem três posições na alavanca (isolado, ligado e a esvaziar), pela ordem dos toques.
- **A temperatura só se calcula com um permutador na folha.** O arrefecedor só baixa e o aquecedor só sobe. A pressão perdida aquece o óleo: 1 °C por cada 17,4 bar.
- **O multiplicador** passa o óleo direto até à pressão de início, e daí para cima troca caudal por pressão.
- **Cada peça tem uma ficha e um nome.** O distribuidor em T é uma peça; a derivação do tubo continua a ser uma ferramenta da folha.
- **Um projeto antigo dá o que dava.** A bomba e o acumulador tinham os números no valor (`10 l/min`, `1 l 30 bar`), que continua a valer até se mudar um ajuste. Os que nada diziam ficam com os 10 l/min e com 1 l a 30 bar de então, em vez dos valores da ficha.

## O que se assumiu

| | |
|---|---|
| Temperatura ambiente e do óleo no arranque | 25 °C |
| Óleo num reservatório, para a temperatura | 20 l |
| Volante de uma direção | Atrito de 0,2 N·m e inércia de 0,01 kg·m² |
| Mola do pistão da bomba movida a ar | 0,2 bar recolhida, 0,3 bar no fim do curso |
| Retenções dentro das peças | Abrem com 0,2 bar |

## O que ficou de fora

- **A viscosidade não muda com a temperatura.** As fichas também não a pedem.
- **A bomba proporcional** (FS130) precisa de sinais analógicos, e é do lote E.
- Cavitação: uma bomba sem óleo na sucção não dá nada, mas não se estraga.

## Onde se vê

`symbols/pneu/alimentacao_oleo.rs`, `symbols/params/oil_supply.rs` e `sim/fluids/oil_supply/`, no núcleo; `oleo/alimentacao.rs` e `oleo/calor.rs`, na crate `fluidos`. As provas estão em `tests/pecas/bombas.rs`, `centrais.rs` e `armazenamento.rs`, e o exemplo em `Projetos/Central de Óleo com Acumulador.toml`.
