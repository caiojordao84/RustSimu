# Um atuador de óleo anda com as forças, e um divisor mede para repartir

**Decidido em** 28/12/2026. O utilizador aprovou os desenhos e as 26 peças a funcionar no mesmo dia.

## O que se decidiu

- **Um cilindro anda com as forças que tem:** as pressões nas duas câmaras, a massa e o ângulo, o atrito, a mola e a carga de cada sentido. Dantes a carga era uma pressão escrita no valor.
- **Um cilindro acabado de colocar tem as medidas da ficha:** 16 mm de êmbolo, 10 de haste e nenhuma carga. Eram 40 e 25, com 30 bar.
- **Uma reguladora compensada segura o caudal** com um êmbolo que mantém a diferença de pressão numa medida. A de 3 vias manda o que sobra para o reservatório, e a bomba trabalha só um pouco acima da carga.
- **A reguladora simples tem os dois modos:** pela abertura, como na ficha, ou com um caudal certo, como trabalhava até à 0.0.3.
- **Um divisor mede os dois ramais e fecha o que leva a mais.** Não os obriga a ser iguais: quanto mais estreita a medida para o caudal que passa, melhor acerta.
- **Os simuladores de carga têm as vias `A1` e `B1` no primeiro cilindro e `A2` e `B2` no segundo.** `A` é o lado do êmbolo, `B` o da haste.
- **O medidor com motor e tacómetro só tem as vias do óleo.** Calcula a tensão e os impulsos, e um contacto com a TAG dele segue os impulsos. A parte elétrica é uma peça à parte, do lote E.
- **Um projeto antigo dá o que dava.** Ao abrir, o cilindro fica com as medidas e a carga em newtons, o motor com o travão em N·m, e a reguladora com o caudal certo.

## O que muda na conta

Ao arrancar, uma válvula que compara duas pressões podia misturar uma de agora com uma de antes, e fechar pressão num ramal que nunca a teve. A passagem da válvula de lavagem escreve-se da câmara para o ramal, e as duas comparam-se no mesmo instante.

## Até onde vai

- **Um divisor com a medida larga reparte mal um caudal pequeno.** Com os valores da ficha, um divisor e somador com 6 l/min e cargas de 14 e 16 bar dá 3,7 e 2,3 l/min. Com 0,3 na medida, a diferença quase desaparece. O exemplo e a folha de prova usam 0,3.
- **Quando um ramal para, o outro ainda anda devagar.** O carretel fecha-se quase todo, e passa até `√((faixa/2)/R)`: 3,5 l/min com os valores da ficha. A versão com sincronismo tem ainda uma ligação estreita entre os dois ramais, para o que ficou para trás chegar ao fim.

## O que ficou de fora

- **As massas dos carretéis** dos divisores e das reguladoras.
- **As peças proporcionais** e os sensores elétricos de caudal, que são do lote E.

## Onde se vê

- O cálculo: `crates/fluidos/src/oleo/atuadores.rs`. As peças: `sim/fluids/oil_regulators.rs`, `oil_actuators.rs` e `oil_meters.rs`, e os ajustes nos ficheiros com os mesmos nomes em `symbols/params`.
- As provas: `tests/pecas/caudal_oleo.rs`, `atuadores_oleo.rs`, `cargas_oleo.rs` e `medida_oleo.rs`. O valor esperado vem de contas à parte.
- O exemplo: `Projetos/Dois Cilindros a Par.toml`.
