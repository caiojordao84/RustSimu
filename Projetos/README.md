# Os projetos de exemplo

São os que aparecem no menu Projetos e em Arquivo › Exemplos, e vão nos pacotes. Quase todos estão nos quatro formatos,
`*.toml`, `*.json`, `*.qet` e `*.cad`, para se poder experimentar cada um.

| Projeto | O que mostra |
|---|---|
| Partida Direta | Arrancar e parar um motor, com autorretenção e relé térmico |
| Inversão de rotação motor trifásico | O motor nos dois sentidos, com um contactor para cada um |
| Estrela triângulo sem inversão de rotação | Arranque em estrela e, ao fim de 5 s, passagem a triângulo |
| Estrela triângulo com inversão de rotação | O mesmo, nos dois sentidos |
| Estrela triângulo com inversão de rotação automático | O ciclo inteiro sozinho: um sentido, uma pausa e o outro |
| Ligação três motores | Três motores que arrancam em estrela-triângulo, um a seguir ao outro |
| Partida de Motores Escalonada | Três motores com 7 s entre eles e um sinal no fim |
| Exemplo Desconexão | Um segundo motor que fica ligado 30 s depois de se parar o primeiro |
| EnchimentodeTanqueFluido | Encher um tanque até ao nível, esperar e esvaziar |
| Ciclo Eletropneumático | Um cilindro que avança e recua sozinho, com eletroválvula e fins de curso |
| Prensa Eletro-hidráulica | A central de óleo e o cilindro numa folha, a potência e o comando noutra |

O que cada um tem de fazer, botão a botão, está em `crates/rustsimu-core/tests/simulacao/roteiros.rs`. Um exemplo não pode
ter TAGs repetidas nem avisos na verificação do projeto. Um projeto só de ensaio vai para
[`tests/fixtures/`](../crates/rustsimu-core/tests/fixtures/README.md).
