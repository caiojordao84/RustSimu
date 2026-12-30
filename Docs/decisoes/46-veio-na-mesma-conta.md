# O veio entra na mesma conta da corrente

**Decidido em** 30/12/2026, no começo do lote D. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-D-criterios.md) são do utilizador; as provas desta página são D01 a D20 e D75. Vale por agora na bancada: os motores da folha ainda não a usam.

## O que se decidiu

- **Um veio é um nó da rede.** A velocidade faz de tensão, o binário de corrente, e a inércia é um condensador até à carcaça. A corrente do motor e a velocidade saem da mesma conta, em cada passo, e não uma depois da outra: travar o veio faz subir a corrente logo, e a energia de um lado é a do outro.
- **Um motor com escovas é uma só peça de curvas,** com ímanes ou com campo enrolado. O mesmo valor dá o binário por ampere e a força contraeletromotriz por rad/s. Um motor série, universal ou em derivação é essa peça com o campo ligado de outra maneira.
- **Sem corrente no campo, não há fluxo.** A armadura fica só com a resistência dela, o binário desaparece, e a máquina avisa quando o campo está abaixo de 10 % do nominal.
- **Uma carga soma quatro partes:** atrito seco, atrito viscoso, ventilador (com o quadrado da velocidade) e potência constante, esta com um binário máximo. Uma carga acionada por uma força, como um peso, é um binário imposto.
- **Parada, uma carga segura o que for preciso até ao binário de arranque.** Numa carga de potência constante, segura até ao binário máximo dela. É a regra que os critérios pedem que se declare.
- **O passo parte-se à volta de quem arranca ou para,** como nas [peças com memória](42-pecas-com-memoria.md). O veio para em zero, e não oscila.
- **Um redutor é um transformador de velocidades.** Pode trocar o sentido, e o rendimento conta para o lado por onde a potência sai, nos dois sentidos.

## Onde não chega

- Sem saturação do ferro, queda nas escovas nem reação da armadura.
- Uma carga presa escorrega 1e-7 rad/s ao binário de arranque, cerca de 0,02° por hora.
- Dois veios já a rodar a velocidades diferentes não se podem ligar um ao outro a meio de um ensaio: não há choque nem embraiagem.
- Duas velocidades impostas ao mesmo veio não têm conta. Dizer quais são as duas peças, e parar só esse conjunto, fica para a D78.

## O que ficou de fora

- **Um cálculo do veio à parte, depois da rede:** cada passo usava a velocidade do anterior, e com passos de 100 ms o erro via-se. Na mesma conta, o arranque do motor de referência fica a menos de 0,01 rad/s com esse passo.
- **Atrito com uma rampa junto de zero,** em vez de preso ou a rodar: um veio parado com carga ia andando.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/values/shaft.rs` e `circuit/shafts.rs`; os ensaios em `tests/simulacao/veios.rs` e `maquinas_cc.rs`.
