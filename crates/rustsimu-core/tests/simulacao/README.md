# Os testes da simulação

O que conduz, o que liga e o que dispara, peça a peça e nos exemplos.

```bash
cargo test -p rustsimu-core --test simulacao
```

O ar e o óleo estão em [`fluidos/`](../fluidos/README.md).

| Ficheiro | O que tem |
|---|---|
| `alimentacoes.rs` | Fontes, retificadores, transformadores e condutores |
| `comandos.rs` | Botões, interruptores, fins de curso, seletores e contactos |
| `detetores.rs` | Detetores de dois e três fios e barreiras fotoelétricas |
| `exemplos.rs` | Os exemplos trabalham como devem, acabados de abrir e depois de gravados noutro formato |
| `logica.rs` | Série e paralelo: por onde a corrente passa, no comando, na potência e nos fluidos |
| `main.rs` | A simulação elétrica: o que conduz, o que liga e o que dispara |
| `motores.rs` | Motores e o que os comanda: arrancadores, variadores e relés eletrónicos |
| `partidas.rs` | A partida direta: comando, retenção e disparo do relé térmico |
| `protecao.rs` | Fusíveis, disjuntores, diferenciais, relés de proteção e o que os faz disparar |
| `roteiros.rs` | O que cada exemplo tem de fazer quando se carrega nos botões, passo a passo |
| `tempos.rs` | Temporizadores, contadores, telerruptores e o passo da simulação |
| `varias_folhas.rs` | O que uma folha faz nas outras: bobinas, contactos e referências de potencial |
