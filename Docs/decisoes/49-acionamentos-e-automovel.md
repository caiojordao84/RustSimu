# O que se manda e o que o motor faz são coisas separadas

**Decidido em** 30/12/2026, na quarta parte do lote D. As provas desta página são D51 a D70 dos [critérios do lote](../Estilo-Valvulas-SVG/Lote-D-criterios.md). Vale por agora na bancada: as peças da folha ainda não usam este cálculo.

## O que se decidiu

- **O variador manda frequência e tensão; a velocidade sai do motor.** Na subida o rotor vem atrás do campo, e na travagem vai à frente e devolve energia. Nenhuma das duas é escrita à mão.
- **O controlador de passo conta impulsos; o rotor é outro número.** Com o eixo preso, a posição mandada segue e a do rotor fica. O controlador não acusa o erro, porque sem sensor não o conhece.
- **O motor de passo é a máquina de campo girante da [decisão 47](47-campo-girante-em-dois-eixos.md),** com um íman de muitos polos e dois enrolamentos a 90°. Perde passos por excesso de carga ou de velocidade sem regra à parte.
- **Uma falha do arrancador suave corta a saída e o contacto de passagem,** e fica até ao rearme. O contacto só fecha com a rampa acabada e com autorização.
- **O relé de estado sólido só decide quando disparar.** Quem corta é o tirístor, no zero da corrente. Com uma bobina, é depois do zero da tensão.
- **A roda livre do arranque é um díodo entre dois veios:** passa binário num só sentido.
- **O limpa-vidros desligado a meio segue até ao parque,** e aí a armadura fica em curto-circuito, que o trava. Sem bateria para onde estiver. A pausa do intermitente conta a partir do parque.
- **A tabela da chave de ignição é um dado, e não código:** outra variante leva outra tabela.
- **Uma leitura de temperatura só é uma temperatura dentro da gama do sensor.** Fora dela, é fio partido ou curto-circuito.

## O que mudou no cálculo do lote C

Um tirístor ou um TRIAC larga abaixo da corrente de manutenção. Cortar esse resto numa bobina dava, na conta, um pico de mais de 1000 V, com o tamanho a depender do passo, e a peça voltava a disparar. Agora o pico do bocado de passo em que ela larga não conta para o disparo por excesso de tensão. A tensão que venha a seguir conta como antes. O D59 vigia isto.

## Onde não chega

- O arrancador e o variador dão a componente fundamental: não há recorte dos tirístores nem dos transístores, nem harmónicas.
- A energia que volta ao variador é medida, mas não há barramento contínuo que suba de tensão nem resistência de travagem.
- As correntes do motor de passo são impostas: não há limite de tensão, por isso a perda de binário a alta velocidade é menor do que a real.
- O TRIAC não tem o disparo por subida rápida da tensão, que nos relés verdadeiros se evita com um filtro.
- O sensor indutivo dá uma onda com a velocidade certa, mas a forma é uma escolha nossa.

## O que ficou de fora

- **Dizer que o motor está à velocidade pedida quando a rampa acaba.** Escondia o escorregamento, a sobrecarga e a perda de passos.
- **Um filtro no ensaio do D59 para fugir ao pico:** passava a prova e deixava o erro na folha.

## Onde se vê

`drives.rs`, `stepper.rs` e `vehicle.rs` em `crates/rustsimu-core/src/sim/solver/control/`, e `Motor::stepper` em `values/windings.rs`; os ensaios em `tests/simulacao/acionamentos.rs` e `automovel.rs`.
