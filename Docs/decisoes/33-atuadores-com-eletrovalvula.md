# Um atuador com eletroválvula é um circuito dentro de uma peça

**Decidido em** 27/12/2026. Os desenhos são os que já havia: não mudaram.

## O que se decidiu

- **Os 10500 a 10509 calculam-se como as peças soltas:** uma válvula de comando direto, um regulador de velocidade para cada lado e o atuador, ligados por tubos que não se veem. Antes andavam a uma velocidade escolhida, sem forças nem pressões.
- **A velocidade de um projeto antigo passa a ser a abertura do regulador,** no mesmo sítio do ficheiro. Com 50 % um curso leva cerca de um segundo, como levava. A válvula continua onde estava, também no `.cad`.
- **Regula-se o ar que sai,** como se faz numa máquina. Num cilindro de mola, que só tem uma câmara, regula-se à entrada e à saída.
- **Cada peça só oferece as válvulas que as vias dela permitem.** Uma válvula impossível num projeto antigo passa à que faz o mesmo.
- **A garra agarra:** uma peça entre os mordentes para-os, e lê-se com quantos newtons a apertam.
- **A ventosa** tem a curva de um ejetor e o peso da carga, com a leitura em kPa em vez de «VÁCUO!».
- **Os fins de curso** contam para contactos, detectores e válvulas de rolete, em todas as folhas, como os dos outros cilindros.
- **As fichas são nossas,** porque a coleção de referência não tem estas peças: estão em [`Fichas-Proprias.md`](../Component-Library-RustSimu/Fichas-Proprias.md), e o teste confere-as como às outras.

## O que mudou no que já funcionava

- Um atuador acelera e trava, em vez de andar logo à velocidade final. Um de duas câmaras demora um pouco a arrancar: a que tem ar esvazia-se primeiro.
- O centro fechado não para no mesmo instante: anda até o ar preso se equilibrar.
- O motor gira a cerca de 37 rpm com os valores de origem, em vez de 42.

## O que se assumiu

| | |
|---|---|
| Caudal nominal da eletroválvula | 40 l/min, para dar o ritmo que havia |
| Força do solenoide e da mola da válvula | 70 e 20 N, as das direcionais |
| Molas dos cilindros de simples ação | 1,5 a 2 bar: mais fortes do que as de um cilindro só, para vencerem o regulador no recuo |
| Garra | Êmbolo de 32 mm e 60 mm entre os mordentes |

## O que ficou de fora

- A garra não tem ângulo de montagem nem distingue a paralela da angular: o desenho é um só.
- O comando manual da eletroválvula destas peças.
- O atuador linear elétrico (10550), que tem ficha e se prova no lote dele.

## Onde se vê

`sim/fluids/native.rs`, `symbols/params/native.rs` e `symbols/config.rs`, em `rustsimu-core`; as provas em `tests/pecas/embutidos.rs`, contra uma conta feita à parte.
