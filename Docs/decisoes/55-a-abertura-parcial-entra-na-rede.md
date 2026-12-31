# A abertura parcial entra na rede que já existe

**Decidido em** 30/12/2026, na terceira etapa do lote E. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-E-criterios.md) são do utilizador; as provas desta página são E41 a E60. As peças da folha usam-na desde o mesmo dia ([decisão 60](60-os-proporcionais-na-folha.md)).

## O que se decidiu

- **Uma válvula proporcional é um carretel com uma posição de −1 a 1 e uma lista de arestas.** Cada aresta liga duas vias, abre para um dos lados e tem o seu perfil: a sobreposição, positiva ou negativa, e a ranhura, a direito ou com o quadrado. A 4/3 e a 5/3 são duas listas diferentes, não duas contas.
- **O caudal sai da rede de ar e óleo de sempre.** O carretel só muda a condutância das passagens dele. Uma aresta fechada é uma passagem sem condutância, e não conta como saída para a atmosfera.
- **As leis novas são regras novas, ao lado das antigas.** O bocal ideal, com a área, só o usa quem o pedir: as válvulas de ar que já existem continuam na curva da ISO 6358, com o caudal nominal da ficha. No óleo, a área e a resistência das fichas dão a mesma lei.
- **Pedido, corrente, posição e caudal são quatro valores.** O cartão dá uma tensão, o amplificador uma corrente, os solenoides uma força contra a mola, e o carretel persegue a posição. Cortar a alimentação zera o pedido logo; a corrente cai com a bobina e o carretel volta depois dela.
- **Sem alimentação não é um pedido de zero.** A saída é zero nos dois casos, e a qualidade distingue-os ([decisão 53](53-uma-medida-traz-a-qualidade.md)).
- **O que não se consegue diz-se:** o corte da corrente no amplificador, a alimentação que não chega para a bobina, a pressão pedida acima da entrada, e a reguladora de caudal sem queda para compensar. Nesta, passa o que a abertura deixar.
- **O aviso do carretel compara a posição medida com a pedida** e fica disparado até alguém o repor.

## Onde não chega

- O solenoide é uma força por ampere e uma mola: não há saturação, histerese nem força do caudal no carretel.
- O carretel persegue a posição com um só tempo, sem massa.
- O bocal supõe a temperatura do ar a montante igual dos dois lados, sem coeficiente que mude com a pressão.

## O que ficou de fora

- **Uma conta de caudal só para as proporcionais:** ligada a um cilindro ou a uma válvula das antigas, teria outra pressão no mesmo nó.
- **Passar todas as válvulas de ar para o bocal ideal:** mudava os tempos de projetos que já estão certos.

## Onde se vê

`crates/fluidos/src/rede/proporcional.rs`, com as leis em `caudal.rs` e `liquido.rs`; a parte elétrica em `crates/rustsimu-core/src/sim/solver/proportional/` e o aviso em `control/position.rs`. Os ensaios estão em `crates/fluidos/tests/calculo/proporcionais.rs` e em `crates/rustsimu-core/tests/simulacao/proporcionais.rs`.
