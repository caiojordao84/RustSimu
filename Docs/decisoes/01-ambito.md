# O que o programa faz, e o que deixou de fazer

**Decidido em** 17/12/2026.

## O que se decidiu

O RustSimu desenha e simula circuitos de **comando e potência**, **(eletro)pneumática** e **(eletro)hidráulica**, e faz a **lista de peças**. Importa e exporta outros formatos.

## Porquê

O programa tinha crescido para lógica digital, Ladder, GRAFCET, CLP e Arduino, com metade de cada coisa. Antes de acrescentar, era preciso que o essencial funcionasse.

## O que ficou de fora

- Lógica digital, Ladder, GRAFCET, CLP, Arduino e as tabelas do `PC_SIMU`.
- Os símbolos que não são destes assuntos: canalização, refrigeração, carros, instrumentos musicais. O catálogo de fora passou de 9 297 peças para cerca de 2 700.

Um projeto antigo com uma dessas peças continua a abrir: ela aparece como um bloco simples, com os bornes no sítio, e grava-se tal como estava.

## Onde se vê

`symbols/symbols_retired.rs` e o teste `ficheiros/pecas_retiradas.rs`, no núcleo.
