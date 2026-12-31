# Um bloco, em circuito ou em diagrama

**Decidido em** 30/12/2026, na segunda etapa do lote E. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-E-criterios.md) são do utilizador; as provas desta página são E09 e E21 a E40. As peças da folha usam-na desde o mesmo dia ([decisão 59](59-os-blocos-na-folha.md)).

## O que se decidiu

- **O bloco é o mesmo nas duas vistas.** Em diagrama recebe sinais; em circuito recebe tensões, e à volta dele há a alimentação e uma saída com resistência. Cada ensaio corre nas duas e compara-as.
- **Os blocos trabalham por amostras,** com um relógio que conta do instante zero. Em cada uma acontecem, por esta ordem: os acontecimentos desse instante, a leitura das entradas, o cálculo de todas as saídas, e só depois o avanço dos estados, com as entradas paradas até à amostra seguinte.
- **A ordem em que os blocos foram colocados não conta.** Em diagrama ordenam-se pelo que cada um precisa. Em circuito, a rede é resolvida tantas vezes quantas forem precisas para a saída de um chegar ao seguinte, sem gastar tempo.
- **Um anel sem estado é recusado nas duas vistas.** O diagrama diz que blocos são. O programa não resolve a equação nem mete um atraso às escondidas: é a segunda saída que os critérios admitem na E72.
- **Integrador, atrasos e derivada fazem a conta exata** para uma entrada parada. Com outro relógio, a resposta a um degrau é a mesma.
- **A alimentação `A1` e `A2` limita a saída** à menor das duas tensões, vezes o rendimento, como nas fichas. Abaixo do mínimo não há saída; com um só borne ligado, passa a tensão dele. A corrente que vai para a carga sai da alimentação.
- **Um integrador no limite da alimentação não acumula para lá dele.**
- **Uma conta sem resultado fica no bloco onde aconteceu.** Uma divisão por zero dá zero, marcado como inválido, e os estados à frente esperam.
- **O PID** tem a derivada na medida, a integral parada enquanto a saída está cortada para fora, e a passagem de manual a automático sem salto. Sem medida vai para o comando neutro, e só volta quando alguém confirma.
- **Os estados vão pelo nome e pela unidade,** nunca pela posição numa lista.

## Onde não chega

- Um valor sem qualidade não atravessa um fio: em circuito, uma falha só se vê pela tensão ou pela corrente. É a E76.
- A entrada de um bloco pede 10 MΩ e a saída tem 1 Ω. Não vêm nas fichas; são valores nossos.
- Um circuito onde uma saída corta no limite dentro do próprio anel pode ser recusado mesmo tendo solução.

## O que ficou de fora

- **Resolver o anel por iteração:** `y = 0,5·(2 − y)` dava certo e outro parecido não, sem se perceber porquê.
- **Um atraso de uma amostra em cada fio do circuito:** era mais simples, mas quatro blocos em fila respondiam três amostras depois do diagrama.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/blocks.rs` e a pasta `blocks/`; os ensaios em `tests/simulacao/blocos.rs` e `controladores.rs`.
