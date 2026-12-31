# A malha fechada do cilindro

**Decidido em** 30/12/2026, na quarta etapa do lote E. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-E-criterios.md) são do utilizador; as provas desta página são E61 a E70. Vale na bancada; com as peças da folha, está na [decisão 61](61-uma-malha-na-folha.md).

## O que se decidiu

- **Duas bancadas, com o mesmo PID.** Na reduzida (B50) a planta é uma conta simples, para se ver só o controlador. Na completa, a medida sai do cilindro pela TAG, passa a corrente no laço, e volta pela válvula, pelas câmaras e pela carga, tudo com o cálculo do programa.
- **Em cada amostra,** por esta ordem: o pedido e a carga, a leitura da posição, o laço elétrico, o PID, o comando, e só depois a rede de ar ou de óleo, em quatro passos de 0,5 ms.
- **Os ganhos fixam-se antes, numa conta à parte.** Em óleo servem os da B50: Kp 50, Ki 60 e Kd 1. Em ar esses oscilam; ficaram Kp 25, Ki 10 e Kd 2. O filtro da derivada é de 20 ms nos dois.
- **O módulo de compressibilidade é da rede,** e pode mudar-se. Sem se dizer nada, é o do óleo mineral, 1400 MPa; a E70 usa 100 MPa, que já contam com o que as mangueiras cedem.
- **O fim da escala ainda é uma medida.** Encostado ao batente, o laço dá 20 mA mais um resto da conta, e o PID tomava-o por uma avaria. A entrada aceita agora 0,01 % da gama a mais ou a menos.
- **O programa não corrige um sensor ligado ao contrário.** O cilindro foge do pedido até ao batente, com o comando no limite.

## O que se mediu

| Circuito completo | Sobre-elevação | Acomodação | Desvio com a carga | Recuperação | Erro final |
|---|---|---|---|---|---|
| Limite proposto | 5 mm | 2,5 s | 20 mm | 2 s | 0,5 mm |
| Óleo, PID | 2,12 mm | 1,35 s | 0,12 mm | não sai de ±1 mm | menos de 0,01 mm |
| Óleo, sem integral | 0 mm | 0,50 s | 0,16 mm | não sai de ±1 mm | menos de 0,01 mm |
| Ar, PID | 3,16 mm | 1,87 s | 11,42 mm | 0,89 s | 0,30 mm |
| Ar, sem integral | 1,64 mm | 0,70 s | 11,90 mm | 0,47 s | menos de 0,01 mm |

Sem integral a resposta é melhor. Com o centro fechado e sem fugas, a válvula parada já segura a carga, e a integral só acrescenta movimento. Na B50, onde a válvula perde caudal com a pressão, sem ela ficam 2 mm de erro no óleo e 5 mm no ar.

## Onde não chega

- Com quatro passos por amostra, os picos em ar saem até 0,15 mm abaixo da referência. Com quarenta, a diferença é de 0,02 mm.
- Não há atrito seco, sobreposição nem fuga: é o perfil ideal do contrato. Com as peças do catálogo os ganhos serão outros.

## O que ficou de fora

- **Os mesmos ganhos para o ar e para o óleo:** no ar, os nominais dão 21 mm de sobre-elevação e a resposta não assenta.

## Onde se vê

`crates/rustsimu-core/tests/simulacao/malha.rs` (as bancadas) e `cilindro.rs` (os ensaios, e as curvas em CSV); o módulo em `crates/fluidos/src/rede.rs` e a folga da escala em `sim/solver/signals/output.rs`.
