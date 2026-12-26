# As válvulas direcionais configuram-se

**Decidido em** 18/12/2026.

## O que se decidiu

A biblioteca tem as válvulas mais comuns; as outras fazem-se nas propriedades: vias, posições, centro, acionamento de cada lado e sinal dominante. A configuração é um texto (`VALV:…`) guardado na peça, e o desenho e a simulação saem dele.

## Porquê

As combinações são centenas. Uma peça por modelo não chegava a todas, e cada uma tinha de ser desenhada e simulada à parte. Num texto só, o formato do projeto não muda.

## O que ficou de fora

Tirar as válvulas antigas: a importação de `.ct` e os projetos antigos usam-nas.

O caudal nominal e a marca «reversível» guardam-se e desenham-se, mas ainda não mudam a simulação.

## Onde se vê

`symbols/pneu/valvula.rs` e `valvulas_fixas.rs`; o teste `fluidos/valvula_configuravel.rs`.
