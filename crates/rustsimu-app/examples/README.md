# Ferramentas de quem desenvolve

Programas que usam a aplicação por dentro. O principal é o [retrato](retrato/README.md), que diz se uma limpeza mudou alguma coisa.

Não vão nos pacotes.

| Ficheiro | O que tem |
|---|---|
| `tempo_de_desenho.rs` | Mede quanto custa cada imagem da folha: `cargo run --release -p rustsimu-app --example tempo_de_desenho -- [projeto.json]` |
| `fluidez.py` | Mede as imagens, os comandos e o ritmo de um projeto pesado a simular, num ecrã virtual de 60 Hz (critério C62): `python3 crates/rustsimu-app/examples/fluidez.py projeto.toml`. Precisa de Linux, `gamescope` e `xdotool`, e da aplicação compilada em `release`. Com `NAVEGADOR=<chromium>` mede a página de `dist/web` |
| [`retrato/`](retrato/README.md) | O retrato do programa |
