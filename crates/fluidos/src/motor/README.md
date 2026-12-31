# O ar, passo a passo

As partes de [`motor.rs`](../motor.rs).

O óleo está em [`oleo/`](../oleo/README.md).

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | O ar de um circuito: monta a rede com os troços e as passagens abertas, fá-la andar e lê o que ficou em cada nó |
| `atuadores.rs` e [`atuadores/`](atuadores/README.md) | Os cilindros, os músculos e os motores de ar: o que põem na rede e o que ela lhes faz |
| `blocos.rs` | As válvulas que a pressão comuta sozinha, o sequenciador e o bloco de duas válvulas em série |
| `bomba_de_ar.rs` | A bomba de óleo movida a ar: o pistão une a rede do ar à do óleo |
| `carretel.rs` | O carretel de uma válvula direcional: as forças que o empurram, para onde vai, quanto demora e as avarias |
| `comandos.rs` | Os contactos dos pressostatos, o tempo dos temporizadores e os impulsos dos contadores |
| `passagens.rs` | Por onde passa o ar em cada peça, conforme a posição dela e as pressões de agora |
| `proporcional.rs` | O carretel que abre aos poucos dentro do circuito: onde está em cada instante e o que deixa passar |
| `qualidade.rs` | O que o ar leva consigo: o calor da compressão, a água e o óleo |
| `retencao.rs` | O que segura a esfera de uma retenção: a mola e o piloto dela |
| `tratamento.rs` | O compressor, que para e arranca com a pressão, e a água dos copos, que os drenos deitam fora |
| `trocos.rs` | Que nós formam um só troço de tubo, e quais estão abertos à atmosfera |
| `vacuo.rs` | O vácuo: a curva de um ejetor, a ventosa e a válvula que a isola quando fica livre |
| `valvulas.rs` | As válvulas direcionais de ar mais usadas, prontas a pôr num circuito |
