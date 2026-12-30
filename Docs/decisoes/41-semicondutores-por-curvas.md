# Os semicondutores calculam-se pela curva, e entram quatro peças a mais

**Decidido em** 29/12/2026. O cálculo está provado na bancada, e as peças de C21 a C30 e C35 estão na folha. Os desenhos estão em [`revisao-lote-c.html`](../Estilo-Valvulas-SVG/revisao-lote-c.html#semicondutores), aprovados no mesmo dia.

## O que se decidiu

- **Quatro peças que não têm ficha entram na 0.0.4A:** fonte de corrente, multímetro, IGBT e optoacoplador.
- **Schottky e TVS são tipos do díodo,** e não peças à parte. O capacímetro é um modo do multímetro, e a energia (Wh) uma leitura do wattímetro.
- **Cada semicondutor é uma curva entre os bornes dele,** com os dados da folha de características: a junção pelo ponto de referência, o MOSFET pela resistência ligado, o IGBT pela queda à corrente nominal.
- **O ponto de funcionamento acha-se por Newton,** dentro do passo no tempo da [decisão 40](40-rede-no-tempo.md). Uma rede sem curvas faz a mesma conta de antes.
- **O MOSFET leva sempre o díodo de corpo;** no IGBT, o díodo em antiparalelo é uma opção.
- **Uma porta no ar não conduz.** Uma fuga de 1 nS puxa-a para a fonte.
- **Os desenhos seguem as referências do utilizador:** o fio nunca atravessa o triângulo de um díodo, vazio está bloqueado e cheio conduz, como na eletrónica de potência. Os transístores têm invólucro, barra mais grossa e seta cheia; o IGBT não tem invólucro.

## Na folha

- **O díodo antigo passou a ter a curva da ficha,** em vez de 0,7 V fixos. Os estados dos projetos antigos ficam iguais; as leituras depois de um díodo mudam umas décimas: uma ponte com filtro lê 310,8 V, e antes 311 V.
- **O brilho de um LED segue a corrente,** em quatro passos em relação à de referência. Escolher a cor escreve os valores típicos dela, que se podem mudar a seguir.
- **Escolher Schottky ou TVS** faz o mesmo com os valores do díodo.
- **O IGBT gasta no máximo 0,9 V na junção;** o resto da queda está no canal, para uma queda nominal alta não o impedir de conduzir com pouca corrente.

## Onde não chega

- Um biestável com os dois lados iguais arranca a meio, com os dois transístores a conduzir, até se carregar num botão. Na bancada real o acaso desempata.

- A temperatura é sempre 300 K, e as capacidades internas não contam: não há tempo de comutação.
- O transístor saturado do ensaio C29 fica a 0,12 V, pela curva dele, e não aos 0,2 V fixos do critério. A corrente do coletor fica dentro de 1 %.
- Em 20 000 circuitos tirados ao acaso, um não assentou. Nesse caso mantém-se a última leitura válida.

## O que ficou de fora

- **Para uma versão 0.0.x a seguir:** fontes dependentes, condensador variável, extensómetro, transformador com tomada central, Darlington, fototransístor, regulador linear, frequencímetro, medidor LCR e traçador de curvas. Estão no fim do [ROADMAP](../ROADMAP.md#fica-para-depois).
- **Travar o passo ou baixar uma condutância fixa,** para as curvas assentarem: falhavam mais num circuito com dois estados estáveis.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/values/curves.rs`, `devices.rs` e `circuit.rs`; os ensaios C07, C21 a C30 e C35 em `tests/simulacao/semicondutores.rs`. Na folha, `sim/solver/grid/chips.rs` e `symbols/params/semiconductors.rs`; as provas em `tests/pecas/semicondutores.rs` e `transistores.rs`.
