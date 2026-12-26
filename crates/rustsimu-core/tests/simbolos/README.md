# Os testes dos símbolos

O catálogo inteiro: bornes na grelha, desenhos no padrão e o desenho certo em cada estado.

```bash
cargo test -p rustsimu-core --test simbolos
```

Não aprovam o aspeto de um desenho: para isso há as folhas de prova, em `provas.rs`.

| Ficheiro | O que tem |
|---|---|
| `bancada.rs` | Circuitos pequenos para pôr uma peça a trabalhar, e o que o desenho dela mostra |
| `catalogo.rs` | O catálogo de peças e o dicionário de conceitos: nada falta nem se repete |
| `desenho.rs` | Padrão dos desenhos SVG das peças elétricas (skill `simbolos-rustsimu`) |
| `estado_bobinas.rs` | O desenho de bobinas, temporizadores e sinaleiros em cada estado, contra o que a simulação faz |
| `estado_comandos.rs` | O desenho de botões, contactos, contactores e réguas em cada estado, contra o que a simulação faz |
| `estado_motores.rs` | A seta dos motores: para onde aponta e quando gira |
| `estado_potencia.rs` | O desenho da eletrónica de potência e dos detetores em cada estado, contra o que a simulação faz |
| `estado_protecao.rs` | O desenho de fusíveis, disjuntores e tomadas em cada estado, contra o que a simulação faz |
| `grelha.rs` | Todos os bornes na grelha, no catálogo inteiro |
| `main.rs` | As peças do catálogo e os seus desenhos: bornes, estados e grelha |
| `provas.rs` | Folhas de prova para rever à vista |
