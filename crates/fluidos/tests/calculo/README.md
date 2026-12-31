# Os testes do cálculo

```bash
cargo test -p fluidos
```

Não usam peças da folha: esses testes estão em `crates/rustsimu-core/tests/fluidos`.

| Ficheiro | O que tem |
|---|---|
| `atuadores.rs` | Cilindros e músculos: forças, curso, amortecimento e fugas, contra contas feitas à parte |
| `blocos.rs` | Válvulas que a pressão comuta, o temporizador com reservatório, o sequenciador e o bloco redundante, contra contas feitas à parte |
| `bloqueio.rs` | Retenções, estranguladores, o contador, os temporizadores e o sensor de anel, contra contas feitas à parte |
| `carretel.rs` | O carretel das direcionais: forças, tempos, avarias e a haste que o aciona, contra contas feitas à mão |
| `cilindros_oleo.rs` | Os cilindros dos ensaios de óleo, com as medidas e a carga que os circuitos deles pedem |
| `circuitos.rs` | Circuitos de prova (pneumático e eletropneumático) |
| `contrato.rs` | O contrato: uma válvula é a tabela das vias que liga em cada posição |
| `eletropneumatico.rs` | Solenoide A1–A2 e pressostato, com o contacto elétrico de saída |
| `main.rs` | O cálculo do ar e do óleo: vias, pressões, caudais e movimento |
| `motor.rs` | O cálculo do ar: válvulas, cilindros, portas lógicas e fins de curso |
| `pressao.rs` | Reguladoras, compensadores e pressostatos, contra contas feitas à parte |
| `proporcionais.rs` | O carretel que abre aos poucos, o orifício, o bocal, a redutora, a reguladora de caudal e a bomba comandada: E41 a E50 e E56 a E58, com os valores de `Lote-E-criterios.md` |
| `proporcionais_no_circuito.rs` | O carretel que abre aos poucos ligado a outras peças: a queda, o caudal, o tempo e o centro fechado, contra contas feitas à mão |
| `rede.rs` | O ar em volumes: encher, esvaziar, regular e mover, contra contas feitas à parte |
| `rotacao.rs` | Motores de ar e atuadores rotativos: rotação, consumo e batentes, contra contas feitas à mão |
| `tratamento.rs` | Compressores, depósitos, filtros e a água que o ar leva, contra contas feitas à parte |
| `vacuo.rs` | Ejetores, ventosas e a economizadora, contra contas feitas à parte |
| `oleo.rs` | Circuito de óleo: os valores esperados são calculados à mão a partir de áreas e caudais |
| `oleo_alimentacao.rs` | Bombas que se regulam, a movida a ar, máquinas no mesmo veio e a temperatura do óleo |
| `oleo_atuadores.rs` | Os atuadores de óleo: velocidades, forças, atritos, amortecimento, dois cilindros frente a frente e o que gira |
| `oleo_valvulas.rs` | O que a rede de óleo tem de permitir às válvulas: queda, piloto, redução, compensação e divisão |
