# O que não muda o resultado da malha, e o que a falha faz

**Decidido em** 30/12/2026, na quinta etapa do lote E. Os [critérios do lote](../Estilo-Valvulas-SVG/Lote-E-criterios.md) são do utilizador; as provas desta página são E71 a E77. Vale na bancada; com as peças da folha, está na [decisão 61](61-uma-malha-na-folha.md).

## O que se decidiu

- **A planta anda em passos sempre iguais, e o ecrã não os escolhe.** Em cada quadro fazem-se os passos que já são devidos. A 30, 60 ou 120 Hz, ou com o ecrã preso 0,3 s, a resposta é a mesma até ao último algarismo, com 4001 leituras em 8 s.
- **Uma pausa pára o relógio simulado,** e mais nada. Um instantâneo do circuito, da rede e do controlador continua igual à corrida seguida.
- **Circuito e diagrama dão a mesma malha,** com os mesmos cortes nas mesmas amostras. Uma carga de verdade na saída baixa o que chega à válvula, e a integral compensa.
- **Um anel sem estado continua recusado** nas duas vistas, tenha ou não solução ([decisão 54](54-um-bloco-duas-vistas.md)).
- **Sem alimentação no transmissor,** o laço fica a zero, a medida passa a laço aberto e o comando vai ao neutro na mesma amostra. A integral fica como estava. Quando a medida volta, só se retoma depois de alguém confirmar.
- **O programa não prende o cilindro.** Com a válvula fechada, a carga de 100 N ainda o faz recuar 0,10 mm no óleo e 21,6 mm no ar, até as câmaras fechadas a aguentarem.
- **A pressão do óleo chega ao motor pelo eixo.** Com a carga hidráulica a dobro, um motor sem velocidade imposta abranda, passa menos óleo, e a pressão fica abaixo do dobro.

## Onde não chega

- O programa ainda não guarda instantâneos num ficheiro: um projeto reaberto começa nas condições iniciais dele.

## Onde se vê

`crates/rustsimu-core/tests/simulacao/robustez.rs`, com as bancadas em `malha.rs`; a E72 está em `blocos.rs`.
