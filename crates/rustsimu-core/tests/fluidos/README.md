# Os testes do ar e do óleo

Circuitos montados com as nossas peças, do solenoide ao movimento.

```bash
cargo test -p rustsimu-core --test fluidos
```

As contas de pressão e caudal têm os seus testes na crate `fluidos`.

| Ficheiro | O que tem |
|---|---|
| `ar.rs` | Válvulas de ar, tubos e pressostatos |
| `atuadores.rs` | Atuadores com eletroválvula embutida e atuador linear elétrico, dos solenoides ao movimento |
| `bancada.rs` | Circuitos de óleo já montados, sobre a bancada de `comum/` |
| `exemplos.rs` | Os exemplos com ar e com óleo fazem o ciclo completo e não perdem nada ao gravar |
| `main.rs` | Ar e óleo: válvulas, atuadores, vácuo, pressões e caudais |
| `oleo.rs` | Circuitos de óleo: bombas, válvulas, atuadores, acumuladores e pressostatos |
| `simbolos_qet.rs` | Os símbolos hidráulicos do QElectroTech também trabalham |
| `vacuo.rs` | Geradores de vácuo, ventosas e vacuostatos |
| `valvula_configuravel.rs` | A válvula que se monta por opções: vias, posições e acionamentos |
