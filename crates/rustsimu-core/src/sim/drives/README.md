# A eletrónica de potência

Uma família por ficheiro: variadores, passo a passo, relés eletrónicos e os blocos que os comandam.

Os motores que eles alimentam estão em [`motors/`](../motors/README.md).

| Ficheiro | O que tem |
|---|---|
| `commands.rs` | Os blocos de comando (1056, 1061, 1062 e 1063), que mandam no aparelho com a mesma TAG |
| `ramps.rs` | Arrancador suave e variadores: a saída sobe e desce com o tempo |
| `relays.rs` | Relés eletrónicos (1070–1076) e de vigilância de fases (9040–9043) |
| `steppers.rs` | Os controladores de motor de passo (1065–1067): mudam de fase a cada impulso |
