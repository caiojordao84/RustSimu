# Referência do Modelica

Resultados dos exemplos `IMC_DOL` (arranque direto) e `IMC_YD` (estrela–triângulo) de `Modelica.Electrical.Machines.Examples.InductionMachines`, com que [`modelica.rs`](../../simulacao/modelica.rs) compara o nosso motor de indução.

- **Origem:** biblioteca Modelica 4.1.0+maint.om, corrida em 30/12/2026 no simulador da [documentação do OpenModelica](https://build.openmodelica.org/Documentation/Modelica.Electrical.Machines.Examples.InductionMachines.html), com os valores de origem: tolerância 1e-6 e um resultado a cada 0,1 ms. Aqui ficou uma linha a cada 10 ms (40 ms durante a estrela).
- **Fonte:** 50 Hz, 100/√3 V eficazes por fase, com a fase de L1 a zero em t = 0. Liga aos 0,1 s, por contactos de 1e-5 Ω fechados e 1e-5 S abertos.
- **Máquina:** 2 pares de polos; por fase, Rs = 0,03 Ω, Rr = 0,04 Ω, fugas de 0,32396436255 mH no estator e no rotor, magnetização de 9,22533222296 mH. Sem perdas no ferro nem atrito. Começa parada.
- **Carga:** inércia total de 0,58 kg·m² (0,29 do motor e 0,29 da carga) e binário de 161,4 N·m a 1440,45 rpm, com o quadrado da velocidade.
- **Troca:** em `IMC_YD`, a estrela abre e o triângulo fecha aos 2,0 s, sem intervalo. A linha dos 2,00 s é a de depois da troca.

| Ficheiro | O que tem |
|---|---|
| `imc_dol.csv` | De 0,1 a 1,0 s |
| `imc_yd.csv` | De 0,1 a 2,5 s |

As colunas são o tempo, a velocidade do veio, o binário elétrico, a corrente em L1 e o valor eficaz equivalente das três correntes. O primeiro ciclo, os picos e o tempo até 90 % foram tirados dos resultados completos, e estão escritos no ensaio.
