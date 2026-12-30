# O veio na folha tem um encaixe próprio

**Decidido em** 30/12/2026, na integração das primeiras nove máquinas do lote D (FS344 a FS350, FS417 e FS584), com os desenhos e as peças a trabalhar aprovados pelo utilizador.

## O que se decidiu

- **O encaixe do veio não é um borne.** Desenha-se como um círculo vazio, fica na grelha e liga-se encostando duas peças ou com a ligação mecânica (1018). Um fio que passe por cima não lhe toca, e o encaixe não entra na lista de bornes nem na verificação.
- **A velocidade vem da conta da rede.** O motor deixou de rodar por ter os fios com a cor certa: tem binário, inércia e atrito, arranca, abranda e trava com a carga. A bancada (1017) trava, empurra ou segura a velocidade, e mede.
- **O motor calcula-se pela placa.** Potência, rotação, tensão, corrente e razão da rotação em vazio dão a resistência, o fluxo e o atrito. Uma placa com menos corrente do que a potência pede avisa, e o motor usa a corrente que precisa.
- **O atrito cresce com a rotação.** Com um atrito fixo a placa também se cumpria, mas um motor de 220 V deixava de arrancar a 24 V, e há projetos antigos assim.
- **Duas velocidades pedidas ao mesmo veio são um conflito** que o painel mostra em cada peça, com a TAG da outra. O veio segue pela inércia até se tirar uma.
- **O motor de ímanes cumpre duas fichas.** A FS346 dá a placa toda e a FS417 só a rotação em vazio; escolhe-se em «Cálculo». O binário externo vai até 100 N·m nas duas, embora a FS417 fique por 20.
- **A inércia do motor é um ajuste nosso** (0,001 kg·m²): as fichas não a têm, e sem ela o motor chegava à rotação de repente.

## O que muda nos projetos antigos

- Um motor de contínua demora a arrancar e a parar, e gera tensão nos fios enquanto roda sem alimentação.
- Alimentado a 24 V, um motor com a placa inicial de 220 V roda devagar. Para o ter à velocidade nominal, muda-se a placa.
- Um variador de contínua dá à armadura a tensão que regula, e 220 V ao campo.
- O painel mostra a rotação em vez de só o sentido.

## O que ficou de fora

- **O veio como borne elétrico:** ficava na lista de bornes, nas réguas e nos relatórios de cabos, e um fio podia ligar-se a ele.
- **A saturação do ferro e as perdas no ferro:** as fichas não dão dados para elas.
- **A prova principal com o relé térmico** (D71 na folha): o exemplo «Arranque Livre e Rotor Bloqueado» usa por agora um fusível. O térmico entra com a família da proteção, numa versão 0.0.x ([decisão 52](52-o-que-entra-na-0-0-4a.md)).

## Onde se vê

`symbols/shafts.rs`, `sim/solver/grid/machines.rs`, `sim/motors/brushed.rs` e `sim/measures/machines.rs`, na pasta `crates/rustsimu-core/src`; os ajustes em `symbols/params/machines.rs`; as provas em `tests/pecas/maquinas.rs`.
