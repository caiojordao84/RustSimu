# Uma só interface, em Slint, com a licença GPL

**Decidido em** 21/12/2026, 23/12/2026, 25/12/2026 e 26/12/2026.

## O que se decidiu

O programa é um só, `rustsimu-app`, em Slint. Muda de disposição com o tamanho da janela e com o aparelho. Corre em Windows, Linux, macOS e Android e, a partir da 0.0.4, também numa página do navegador.

Na página, os projetos, as preferências e as bibliotecas ficam guardados no navegador de quem usa, e nada é enviado para um servidor. Guardar pede só um nome; uma cópia para o computador é um ficheiro descarregado.

A página publica-se no GitHub Pages junto com cada versão, e nunca num push: a que está no ar é sempre a da última versão. Leva só os exemplos que estão no repositório.

O Slint usa-se com a licença GPLv3, e por isso o RustSimu é **GPL-3.0-or-later**.

## Porquê

A interface antiga, em Iced, não tinha suporte oficial para Android. Com o Slint tudo continua em Rust, com as mesmas regras e os mesmos testes, e não há duas interfaces para manter.

## O que ficou de fora

- iPhone e iPad.
- A web, até à 0.0.3. Em 26/12/2026 decidiu-se trazê-la na 0.0.4, com esta mesma interface (ver o `ROADMAP.md`).
- Flutter, que era a alternativa se o protótipo falhasse; Tauri, que obrigava a refazer a interface em HTML; Kotlin e Swift, que davam duas interfaces para manter.
- O Iced, que saiu a 25/12/2026. O código está no histórico até `f282d3bf`.

## Onde se vê

`crates/rustsimu-app`. O que é só da página está em `src/app/web.rs` e em `packaging/web`.
