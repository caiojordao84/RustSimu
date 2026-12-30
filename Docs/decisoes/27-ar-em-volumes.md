# O ar enche volumes, e o estado lê-se da pressão

**Decidido em** 27/12/2026. O utilizador aprovou o ritmo dos cilindros no mesmo dia.

## O que se decidiu

- **Cada troço de tubo é um volume de ar com uma pressão**, e as peças abrem e fecham passagens entre eles. «Com pressão», «escape», «sem pressão» e «vácuo» deixam de se espalhar pelos tubos: leem-se da pressão com que cada troço ficou.
- **O caudal é o da ISO 6358**, com a vazão nominal da ficha de cada peça (6 para 5 bar).
- **O êmbolo anda ao ritmo do ar** que entra numa câmara e sai da outra, contra a mola e o atrito. Com as vias fechadas, para onde as forças se equilibram.
- **O vácuo é a mesma conta**, abaixo da pressão atmosférica.
- **Uma via solta está aberta à atmosfera.** Só a tomada de uma fonte se fecha ao desligar.
- **O escape de uma válvula com um tubo até outra peça descarrega por ela**; sem tubo, descarrega logo ali.
- **Uma válvula pilotada comuta aos 1,5 bar**: a mola (20 N) sobre a área do piloto (1,3 cm²) da ficha.
- O passo interior nunca passa de 10 ms, para o resultado não depender da velocidade da simulação.

## O que se assumiu

- **Cada troço de tubo tem 10 ml**, seja qual for o comprimento do desenho.
- **Os cilindros têm 32 mm de êmbolo e 12 de haste**, e não os 20 e 8 da ficha: com uma válvula de 60 l/min, um curso de 200 mm demora perto de um segundo e segue-se com a vista. O diâmetro passa a ajuste com a prova dos cilindros.
- **Todas as válvulas direcionais têm 60 l/min**, até cada uma trazer a sua vazão.
- **O motor de ar tem 5 l/min nominais**: roda ou não roda, ainda sem rotações.

## Porquê

A conta antiga propagava a pressão de uma vez, sem caudal nem tempo. Um depósito, um arranque progressivo ou uma reguladora com consumo não tinham onde existir.

## O que ficou de fora

- Aquecimento e arrefecimento do ar, inércia do êmbolo e fugas. As fugas entram com as falhas dos cilindros e das válvulas.
- O depósito como peça da folha: veio a seguir, na [decisão 28](28-tratamento-do-ar.md).

## Onde se vê

`crates/fluidos/src/rede`; `motor/{ar,passagens,trocos,atuadores}.rs`; os ensaios em `crates/fluidos/tests/calculo/rede.rs`, contra integrações feitas noutro programa.
