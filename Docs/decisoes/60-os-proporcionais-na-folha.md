# Os proporcionais na folha

**Decidido em** 30/12/2026, ao pôr na folha as dezoito peças proporcionais do lote E. Completa a [decisão 55](55-a-abertura-parcial-entra-na-rede.md). São escolhas nossas, aprovadas com as peças no mesmo dia.

## O que se decidiu

- **O desenho não desliza: há uma régua.** O carretel fica nas casas de sempre e uma marca, na régua por baixo, mostra onde ele está. Um carretel a meio de duas casas não se lia.
- **O amplificador comanda pela TAG,** como uma bobina e os contactos dela, na mesma folha ou noutra. A 5/3 de ar e a 4/3 de resposta rápida pedem o que controla a posição (FS586); as outras pedem um de um ou de dois canais (FS587 e FS588). Trocados, não comandam nada, e a verificação do projeto diz qual falta.
- **Duas válvulas têm alavanca** (FS240 e FS241). Puxa-se com a simulação a correr e fica onde se deixa. A FS241 também aceita os pilotos: ao centro com menos de 5 bar, no fim com 25.
- **«Resistência» num amplificador é a do cartão com o solenoide.** Se a alimentação não der para a corrente pedida, a corrente fica no que ela der.
- **O cartão conta o tempo de cada valor com a rampa incluída,** e depois do último volta ao primeiro. As três entradas escolhem um valor pelo número binário.
- **Sem pedido ou sem alimentação, a peça volta ao repouso,** e uma TAG sem amplificador di-lo na verificação.
- **Valores nossos, que não vêm nas fichas:** o carretel leva 5 ms na de ar, 4 ms na de resposta rápida e 20 ms nas outras; o compensador da FS241 mantém 7 bar na abertura; o cartão gasta 1 kΩ, precisa de 20 V, e uma entrada liga com 15 V.

## Onde não chega

- O solenoide não tem saturação nem histerese.
- Entre a parte elétrica e a de ar ou de óleo há um passo da simulação de atraso. Numa malha fechada o passo parte-se, e o atraso é de 5 ms no máximo ([decisão 61](61-uma-malha-na-folha.md)).

## O que ficou de fora

- **Ligar o amplificador à válvula com um fio:** a bobina está na válvula, e nas eletroválvulas também é a TAG que as une.
- **Pôr a bomba e as reguladoras a responder a uma tensão direta:** só a FS095 tem esse borne na ficha.

## Onde se vê

`crates/rustsimu-core/src/sim/fluids/proportional.rs` e `src/sim/solver/proportional/sheet.rs`; as provas em `tests/pecas/proporcionais.rs`, `proporcionais_ar.rs`, `proporcionais_oleo.rs` e `ligacao_proporcionais.rs`; a folha em `tests/pecas/folha_dos_proporcionais.rs`.
