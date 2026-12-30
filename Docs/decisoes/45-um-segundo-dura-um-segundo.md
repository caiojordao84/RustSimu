# Um segundo simulado dura um segundo, e as imagens não esperam

**Decidido em** 30/12/2026, no fecho do lote C (critério C62). Vale para a aplicação toda.

## O que se decidiu

- **O atraso do relógio recupera-se.** O relógio da interface toca sempre um pouco depois da hora. Quando já se perdeu um passo, dão-se dois. Depois de uma pausa maior começa-se de novo, sem correr atrás do tempo parado.
- **Um projeto pesado simula-se noutra thread.** Com passos de mais de 3 ms, a interface pede o passo seguinte e continua a desenhar; quando chega, mostra-o. Abaixo de 1 ms volta para a vez dela.
- **A thread tem uma cópia das folhas, e a interface continua dona delas.** Quem vai mexer na simulação (um botão, um variador, um aparelho, desfazer) chama primeiro `State::settle`: acaba o passo a meio e, no seguinte, a cópia vai outra vez. Um comando nunca se perde nem se troca de ordem.
- **As folhas de um passo calculam-se em paralelo,** a partir das leituras do passo anterior das outras. O resultado é o mesmo, porque já não dependiam umas das outras dentro do passo. Um projeto com menos de 600 peças e fios não o usa: abrir threads custava mais.
- **No navegador é tudo na vez da interface,** porque a página não tem threads.
- **Com o rato, a lista dos comandos não se arrasta.** Uma lista que se arrasta espera 100 ms para saber se é um toque ou um arrasto, e cada botão respondia com esse atraso. Com o dedo continua a arrastar-se.

## O que ficou de fora

- **Saltar passos quando a máquina não chega:** um temporizador ou um fim de curso podia passar em claro.
- **Partilhar as folhas entre as duas threads com um cadeado:** a interface esperava por ele em cada imagem, que era o que se queria evitar.

## Como se mede

`crates/rustsimu-app/examples/fluidez.py` abre um projeto num ecrã virtual de 60 Hz, com a placa gráfica verdadeira, e mede as imagens, os comandos e o ritmo. Os limites são os do critério C62.

## Onde se vê

`crates/rustsimu-app/src/app/engine.rs` e `pace.rs`, e `crates/rustsimu-core/src/sim/solver/pages.rs`. O teste `noutra_thread_a_simulacao_e_a_mesma` compara as duas maneiras passo a passo.
