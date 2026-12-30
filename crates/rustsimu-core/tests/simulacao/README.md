# Os testes da simulação

O que conduz, o que liga e o que dispara, peça a peça e nos exemplos.

```bash
cargo test -p rustsimu-core --test simulacao
```

O ar e o óleo estão em [`fluidos/`](../fluidos/README.md).

| Ficheiro | O que tem |
|---|---|
| `acionamentos.rs` | Limitador, arrancador suave, variador, motor de passo e relé de estado sólido na bancada: D51 a D60, com os valores de `Lote-D-criterios.md` |
| `alimentacoes.rs` | Fontes, retificadores, transformadores e condutores |
| `automovel.rs` | Chave, bateria, arranque, luzes, limpa-vidros e sensores do motor na bancada: D61 a D70 |
| `calor.rs` | Termístores, varístor e LDR: as curvas, o aquecimento e a luz de uma lâmpada |
| `comando_no_tempo.rs` | Bobinas, contactos, encravamento, temporizadores e reed na bancada: D31 a D40, com os valores de `Lote-D-criterios.md` |
| `comandos.rs` | Botões, interruptores, fins de curso, seletores e contactos |
| `detetores.rs` | Detetores de dois e três fios e barreiras fotoelétricas |
| `energia.rs` | Bobinas, condensadores, ressonância e transformador no tempo, com os valores de `Lote-C-criterios.md` |
| `energia_na_folha.rs` | Condensadores, bobinas e transformadores na folha, a vários ritmos: C11 a C20 e C58 |
| `exemplos.rs` | Os exemplos trabalham como devem, acabados de abrir e depois de gravados noutro formato |
| `integracao.rs` | Motor com proteção, rede de comando, ar, óleo e conflitos no eixo, tudo na mesma conta: D71 a D80, e as 179 peças do lote com os ensaios de cada uma |
| `instrumentos.rs` | Os aparelhos de medida e a sinalização na bancada: C36 a C48 |
| `logica.rs` | Série e paralelo: por onde a corrente passa, no comando, na potência e nos fluidos |
| `maquinas_ca.rs` | Motores de alternada: indução, monofásico, síncrono, estrela–triângulo e inversão: D21 a D30, com os valores de `Lote-D-criterios.md` |
| `maquinas_cc.rs` | Motores de contínua, série e universais, ligados ao veio: D11 a D20 e D75, com os valores de `Lote-D-criterios.md` |
| `main.rs` | A simulação elétrica: o que conduz, o que liga e o que dispara |
| `modelica.rs` | O arranque direto e o estrela–triângulo, comparados com os resultados do Modelica |
| `motores.rs` | Motores e o que os comanda: arrancadores, variadores e relés eletrónicos |
| `ondas.rs` | O que se mede numa onda da bancada: valor médio, eficaz, fase e potência |
| `ondas_na_folha.rs` | Geradores rápidos, díodos em alternada, duas frequências e cargas trifásicas, na folha |
| `partidas.rs` | A partida direta: comando, retenção e disparo do relé térmico |
| `protecao.rs` | Fusíveis, disjuntores, diferenciais, relés de proteção e o que os faz disparar |
| `protecao_no_tempo.rs` | Relé térmico, disparo magnético, fusível, supervisor de fases e relé de segurança: D41 a D50 |
| `rede.rs` | A rede com valores: Ohm, Kirchhoff, divisores, ilhas e conflitos, com os valores de `Lote-C-criterios.md` |
| `roteiros.rs` | O que cada exemplo tem de fazer quando se carrega nos botões, passo a passo |
| `disparo.rs` | Tirístor, TRIAC, DIAC, unijunção, operacional e taxa de variação: C31 a C34 e C58 |
| `semicondutores.rs` | Fonte de corrente, díodos, transístores, MOSFET, IGBT, optoacoplador e roda livre: C07, C21 a C30 e C35 |
| `tempos.rs` | Temporizadores, contadores, telerruptores e o passo da simulação |
| `trifasico.rs` | Estrela, triângulo, neutro interrompido, dois wattímetros e ponte de seis díodos |
| `valores.rs` | Tensões e correntes em contínua, alternada e trifásica, e transitórios |
| `varias_folhas.rs` | O que uma folha faz nas outras: bobinas, contactos e referências de potencial |
| `veios.rs` | Inércia, atrito, cargas, redutor e bancada: D01 a D10, com os valores de `Lote-D-criterios.md` |
