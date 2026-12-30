# O eixo, o comando, o ar e o óleo andam no mesmo relógio

**Decidido em** 30/12/2026, na quinta parte do lote D. As provas desta página são D71 a D80 dos [critérios do lote](../Estilo-Valvulas-SVG/Lote-D-criterios.md). Vale por agora na bancada: as peças da folha ainda não usam este cálculo.

## O que se decidiu

- **Quem impõe a mesma coisa duas vezes é recusado pelo nome.** Duas velocidades no mesmo eixo, ou duas tensões no mesmo par de nós, param a conta, e `Circuit::conflicts` diz que peças são. Vale também através de um redutor ou de um transformador.
- **Duas fontes que concordam também são um conflito:** a velocidade sabia-se, mas não quanto binário dá cada uma.
- **Só se suspendem as peças do conjunto.** O eixo segue pela inércia, e o resto do circuito continua. Tirada uma delas, a outra volta a mandar.
- **Uma bomba liga o eixo ao óleo pela cilindrada, nos dois sentidos.** A velocidade dá o caudal, e a pressão que o circuito fizer volta ao eixo como binário. Cada rede usa o valor que a outra deu no passo anterior.
- **A pausa não conta tempo,** e o ritmo só muda quantos segundos simulados cabem num segundo real. Um disparo cai no mesmo instante simulado a 0,5×, 1× e 2×.
- **O disparo no zero vê também o zero que cai entre dois passos.** Antes, um relé de estado sólido podia nunca ligar se os passos saltassem por cima da janela dele.

## As 179 peças do lote

A tabela [Provas-Lote-D.csv](../Component-Library-RustSimu/Provas-Lote-D.csv) diz, para cada uma das 102 fichas e das 77 peças nossas, que ensaios provam o cálculo de base e o que ainda falta nele. O D79 confere que não falta nenhuma, que nenhuma se repete e que os ensaios citados existem. Não diz que a peça está provada: isso continua na `Matriz.csv` e na `Paleta.csv`.

## Desempenho (D80), medido em 30/12/2026

| O quê | Medido | Limite |
|---|---|---|
| LE01, com um osciloscópio a mais: imagem, p95 | 17,2 ms | 20 ms |
| Imagem, p99 | 22,4 ms | 33,4 ms |
| Do comando à imagem, p95 | 48,9 ms | 100 ms |
| Segundos simulados por segundo | 0,999 a 1,000 | 0,98 a 1,02 |
| Bancada de 10 motores: só a conta de um passo de 10 ms, p99 | 0,04 ms | — |

É o pior de três medidas de 60 s, menos na última linha, que é uma corrida de 180 s simulados.

## O que fica para quando as peças chegarem à folha

- **D77:** guardar o projeto e reabri-lo com os parâmetros das peças novas. Não há instantâneos da simulação.
- **D78:** mostrar o conflito a quem usa o programa.
- **D79:** uma prova para cada peça, com guardar e reabrir.
- **D80:** as imagens da bancada de 10 motores, 10 relés, 10 térmicos e 4 traços.
- **A prova principal,** o projeto «Arranque livre e rotor bloqueado».

## O que ficou de fora

- **Escolher uma das fontes em conflito e seguir com ela:** o resultado dependia da ordem em que as peças foram colocadas.
- **Deixar a conta falhar sem dizer porquê,** como acontecia: «sem solução» não ajuda a encontrar a peça a mais.

## Onde se vê

`values/circuit/conflicts.rs` e `Displacement` em `values/shaft.rs`, na pasta `crates/rustsimu-core/src/sim/solver`; os ensaios em `tests/simulacao/integracao.rs`.
