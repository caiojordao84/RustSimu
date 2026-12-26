# Uma só interface, em Slint, com a licença GPL

**Decidido em** 21/12/2026, 23/12/2026, 25/12/2026 e 26/12/2026.

## O que se decidiu

O programa é um só, `rustsimu-app`, em Slint. Muda de disposição com o tamanho da janela e com o aparelho. Corre em Windows, Linux, macOS e Android.

O Slint usa-se com a licença GPLv3, e por isso o RustSimu é **GPL-3.0-or-later**.

## Porquê

A interface antiga, em Iced, não tinha suporte oficial para Android. Com o Slint tudo continua em Rust, com as mesmas regras e os mesmos testes, e não há duas interfaces para manter.

## O que ficou de fora

- iPhone e iPad.
- A web, até à 0.0.3. Em 26/12/2026 decidiu-se trazê-la na versão seguinte, com esta mesma interface (ver o `ROADMAP.md`).
- Flutter, que era a alternativa se o protótipo falhasse; Tauri, que obrigava a refazer a interface em HTML; Kotlin e Swift, que davam duas interfaces para manter.
- O Iced, que saiu a 25/12/2026. O código está no histórico até `f282d3bf`.

## Onde se vê

`crates/rustsimu-app`.
