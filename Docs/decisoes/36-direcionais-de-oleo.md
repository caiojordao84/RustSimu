# As direcionais de óleo têm o carretel das de ar

**Decidido em** 28/12/2026. O utilizador aprovou os 25 desenhos no mesmo dia.

## O que se decidiu

- **Um só carretel para os dois fluidos.** Forças, molas, atrito, áreas de pilotagem e tempos de mudança são as regras da [decisão 29](29-forcas-nas-valvulas.md), com os valores das fichas de óleo.
- **Uma passagem perde pressão:** `Q = √(Δp/R)`, com 0,164 bar·min²/l² de início. A 10 l/min são 16,4 bar em cada passagem.
- **Uma alavanca com entalhes muda uma posição por toque:** centro, esquerda, centro, direita, centro. Fica onde se deixa. Vale também para as configuráveis de ar com três ou mais posições e alavanca com retenção sem molas.
- **Um apalpador é uma peça à parte,** que a haste de um cilindro carrega numa das pontas do curso, ou o rato enquanto se carrega.
- **As vias têm os nomes de óleo:** P, T, A e B até quatro vias. As de cinco, seis e oito ficam com números.
- **Duas avarias:** carretel preso, em todas; e todas as vias unidas na posição 2, só nas de quatro vias, como nas fichas.
- **Um projeto antigo dá o que dava.** Ao abrir, as válvulas ficam com a perda de então (0,0005) e as pilotadas continuam a mudar a 1,5 bar. As vias das configuráveis de duas e de três vias mudam de nome, e os tubos ficam ligados.

## O que muda num projeto antigo

- Mudar de posição demora agora 20 ms a ir e 30 ms a voltar; antes era logo.
- Uma eletroválvula passa a poder mudar-se à mão, com a simulação a correr.

## O que ficou de fora

- **As posições intermédias**, com passagem parcial, são das proporcionais (lote E).
- **As dos símbolos do QElectroTech** mudam logo e quase não perdem pressão, porque não têm ficha. A exceção é a 4/2 que simula como a nossa.
- **A válvula de corte manual** (FS177) entra com a família de bloqueio e pressão.

## Onde se vê

`symbols/params/oil_valves.rs`, `symbols/pneu/valvulas_fixas.rs` e `sim/fluids/valves.rs`, no núcleo; `motor/carretel.rs`, na crate `fluidos`. As provas estão em `tests/pecas/direcionais_oleo.rs`, a passagem dos projetos antigos em `tests/ficheiros/projetos_antigos.rs`, e o exemplo em `Projetos/Fixar e Prensar em Sequência.toml`.
