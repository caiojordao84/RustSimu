# Uma válvula muda quando a força chega

**Decidido em** 27/12/2026. O utilizador aprovou os desenhos no mesmo dia, com um borne em cada escape e a regra de que uma eletroválvula só muda com ar na via 1.

## O que se decidiu

- **O carretel é um corpo com forças dos dois lados:** comando, piloto, mola e atrito. Muda se a diferença vencer o atrito, no tempo de posicionamento ao sair do repouso, e no de retorno ao voltar.
- **Uma válvula sem mola fica onde está.** Com mola, volta, se a mola vencer o atrito.
- **As eletroválvulas são servopilotadas:** a bobina abre o piloto, e é o ar da alimentação que empurra o carretel. As configuráveis podem ter comando direto ou piloto externo.
- **A bobina tem uma tensão mínima,** comparada com a do circuito dela. Se a tensão não se souber, conta como suficiente.
- **Duas bobinas ligadas numa 5/3** deixam-na ao centro.
- **Cada ficha tem uma entrada própria na biblioteca.** As configuráveis continuam a existir, para o que não há pronto.
- **Todos os escapes têm borne.** Nenhum borne mudou de sítio: os projetos antigos só ganham os novos.
- **O rolete escamoteável** só atua nos últimos 15 % do curso, e só no sentido de ida.
- **Os ajustes de um comando que a válvula não tem** aparecem, porque a ficha é a mesma, e não mudam nada.

## O que se assumiu

| | |
|---|---|
| Piloto por ar | 1,3 cm²: contra a mola de 20 N muda a 1,54 bar |
| Face empurrada pela alimentação | 1 cm²: contra a mola de 20 N precisa de 2 bar |
| Atrito | 15 N |
| Mola | 20 N; a pneumática tem 0,5 cm² |
| Comando à mão, mecânico ou magnético | 100 N |
| Solenoide direto | 70 N a partir da tensão mínima, 0 abaixo |
| Amplificador | O sinal conta a partir de 0,1 bar |
| Avaria «Centro pressurizado» numa 5/2 | Carretel preso a meio, com ar em 2 e em 4 |

## O que ficou de fora

- A passagem parcial com o carretel a meio, que vem com as proporcionais (lote E).
- A histerese da bobina: atrai e larga à mesma tensão.
- Um `.ct` não diz forças, tempos nem áreas: essas válvulas entram com os valores iniciais.

## Onde se vê

`crates/fluidos/src/motor/carretel.rs` e `passagens.rs`; `sim/fluids/valves.rs`, `symbols/pneu/valvulas_fixas.rs` e `symbols/params/valves.rs` no núcleo; as provas em `tests/pecas/direcionais.rs`, contra uma conta feita à parte.
