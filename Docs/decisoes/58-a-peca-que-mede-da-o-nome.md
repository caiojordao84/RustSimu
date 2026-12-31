# A peça que mede dá o nome ao sensor

**Decidido em** 30/12/2026, ao pôr os vinte sensores do lote E na folha. Completa a [decisão 53](53-uma-medida-traz-a-qualidade.md). As peças foram aprovadas a trabalhar no mesmo dia.

## O que se decidiu

- **Os ajustes estão na peça de ar ou de óleo.** A parte elétrica só tem os bornes e a TAG, e lê a peça com a mesma TAG. No encoder, no transmissor de posição e no conversor, que não têm par, os ajustes estão neles. Os dois primeiros leem o cilindro com a TAG deles.
- **Mudar a TAG da peça que mede leva as partes elétricas atrás,** num só passo que se desfaz. Mudar a TAG da parte elétrica só diz que outra peça ela passa a ler.
- **Copiar as duas partes faz um sensor novo.** Copiar só a elétrica dá outra saída do mesmo sensor.
- **Entre folhas,** vale o âmbito da legenda (função e local). Para ler noutro âmbito escreve-se a TAG inteira.
- **Sem leitura, as saídas ficam soltas.** A verificação do projeto avisa em «Sensores sem leitura» e diz onde estão as peças que servem ou que se confundem.
- **Comutação por limite:** liga no limite 1 e desliga abaixo dele menos a histerese. Por janela, liga entre os dois limites e sai com a histerese de cada lado. O contacto fechado em repouso inverte.
- **O medidor de caudal de ar vai de −5000 a 5000 l/min.** O valor inicial da ficha, 1000, está fora da gama que ela mesma dá, −500 a 500.

## O que ficou de fora

- **Escolher a peça mais próxima** quando há duas com a mesma TAG: mudar uma peça de sítio mudava a leitura.
- **Pôr zero nas saídas sem leitura:** zero volts é uma medida como as outras.
- **Trazer `Comparator` e `PressureSwitchE` de um `.ct`:** o primeiro manda contactos pela TAG, como o relé comparador (FS495), e não como o conversor (FS438). O segundo está ligado a um pressostato de ar e tem uma saída, não duas. Em 31/12/2026 passou a ser uma peça própria, a `7577`, que comuta com o pressostato de ar da mesma TAG.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/sensors/`; as provas em `tests/pecas/sensores.rs` e `ligacao_sensores.rs`; a folha em `tests/pecas/folha_dos_sensores.rs`.
