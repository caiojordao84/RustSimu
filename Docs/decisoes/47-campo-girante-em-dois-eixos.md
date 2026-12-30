# As máquinas de alternada calculam-se no tempo, em dois eixos

**Decidido em** 30/12/2026, na segunda parte do lote D. As provas desta página são D21 a D30 dos [critérios do lote](../Estilo-Valvulas-SVG/Lote-D-criterios.md). Vale por agora na bancada: os motores da folha ainda não a usam.

## O que se decidiu

- **Uma só máquina para indução, síncrona e monofásica.** Os enrolamentos, com o ângulo e as espiras de cada um, passam a dois eixos parados. Em cada eixo há a indutância que magnetiza e um rotor como o de um motor com escovas, em que o fluxo é o do outro eixo.
- **Na mesma conta da rede e do [veio](46-veio-na-mesma-conta.md).** A corrente de arranque, as oscilações do binário, a travagem por inversão e a volta da energia à rede saem do cálculo, sem regras à parte.
- **Um síncrono é a mesma máquina com uma corrente presa ao rotor,** e a gaiola serve para arrancar. O sincronismo dá-se por perdido quando o rotor se afasta mais de 180° elétricos do ângulo em que estava; um excesso curto, de que ele recupera, não conta.
- **O esquema equivalente por fase fica ao lado,** para o regime: escorregamento, corrente, potência e binário. Serve para conferir a conta no tempo e, mais tarde, para tirar os valores de uma chapa de características.
- **O interruptor centrífugo tem duas velocidades,** uma a abrir e outra a fechar. Entre as duas fica como está.
- **A referência é o Modelica.** Os exemplos `IMC_DOL` e `IMC_YD` foram corridos na página do OpenModelica, com a versão, os valores e as condições guardados em `tests/fixtures/modelica`. A diferença não chega a 0,1 % em nenhum dos instantes comparados: os critérios deixam 2 %, e 5 % no pico.
- **O motor A400 dos critérios só existe nos ensaios.** É um binário e uma corrente dados pela tensão de cada enrolamento até 120 rad/s, e não uma máquina: passada essa janela, o ensaio acaba.

## Onde não chega

- Sem saturação, perdas no ferro nem atrito próprio, e sem a resistência do rotor a subir com o escorregamento. Com a chapa do motor FS338, o binário de arranque dá 1,22 vezes o nominal, em vez de 1,35: tem de se resolver antes de a máquina ir para a folha.
- O rotor do síncrono é liso: não há binário de relutância.
- Com pouca inércia, um motor de indução pode oscilar muito antes de acertar a rotação. É da máquina e não da conta: outra, feita à parte por outro método, dá o mesmo.
- O passo tem de ser curto para o tempo da rede: os ensaios usam de 0,1 a 1 ms.

## O que ficou de fora

- **Só o esquema equivalente, a cada velocidade:** não mostra os picos da ligação nem os da passagem de estrela a triângulo.
- **Eixos que rodam com o campo:** só servem com três fases iguais, e aqui há motores monofásicos, fases em falta e inversores.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/values/windings.rs`; os ensaios em `tests/simulacao/maquinas_ca.rs` e `modelica.rs`.
