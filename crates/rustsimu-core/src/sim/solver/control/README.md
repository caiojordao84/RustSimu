# Comando e proteção no tempo

O que uma bobina, um temporizador, uma proteção ou um relé de segurança fazem com o que medem e com o tempo que passa. Não conhecem a rede nem a folha: recebem tensões, correntes e contactos, e dizem o estado. `due` diz quanto falta para mudarem, para o passo acabar nesse instante.

| Ficheiro | O que tem |
|---|---|
| `drives.rs` | Rampas, arrancador suave, variador e o disparo de um relé de estado sólido |
| `position.rs` | O aviso de uma posição que não chega à pedida |
| `protection.rs` | O que dispara: relé térmico, disparo magnético, fusível e supervisor de fases |
| `relay.rs` | A bobina e os contactos dela, o encravamento de dois contactores e o contacto reed |
| `safety.rs` | O relé de segurança de dois canais, com retorno e rearme monitorizado |
| `stepper.rs` | O controlador de um motor de passo |
| `timing.rs` | O atraso ao ligar, o atraso ao desligar e o relé de impulso |
| `vehicle.rs` | O automóvel: chave, luzes, piscas, limpa-vidros, interruptor térmico e sensores do motor |
