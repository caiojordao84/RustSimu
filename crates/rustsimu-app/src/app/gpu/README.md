# O contexto da placa gráfica

O que é diferente entre o OpenGL do sistema e o WebGL do navegador, com as mesmas funções dos dois lados: a textura da folha como imagem do Slint, e repor o que o femtovg deixa mudado.

Quem desenha é [`../gpu.rs`](../gpu.rs).

| Ficheiro | O que tem |
|---|---|
| `native.rs` | O OpenGL do sistema: a textura da folha e o estado que o femtovg altera |
| `web.rs` | O WebGL do navegador: a textura da folha. Não lê o estado, porque cada pergunta espera pela placa gráfica |
