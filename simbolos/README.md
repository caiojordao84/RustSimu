# Os símbolos do programa

| Pasta | O que tem |
|---|---|
| `IEC/` | Os nossos, segundo a IEC 60617: comando, potência e deteção |
| `QET/` | Os da coleção do [QElectroTech](https://qelectrotech.org), convertidos e postos na nossa grelha. Licença [CC BY 3.0](http://creativecommons.org/licenses/by/3.0/) |

Cada pasta tem a sua lista (`IEC/biblioteca.toml` e `QET/biblioteca.toml`), que diz o nome, o grupo, os bornes e o que a peça é na simulação, e um `*.svg`
por desenho. É o mesmo formato das bibliotecas do utilizador, com mais alguns campos, explicados no início do ficheiro.

- O `id` e o `slug` **não mudam**: estão guardados nos projetos.
- Um ficheiro que não esteja no `biblioteca.toml` faz falhar um teste. Por isso não há README dentro delas.
- O nome de um borne nunca se escreve no desenho: a folha é que o escreve.

As medidas estão em [Padronizacao-Grid-Bornes-SVG.md](../Docs/normas/Padronizacao-Grid-Bornes-SVG.md) e os nomes em
[Esquema-Nomes-Simbolos.md](../Docs/normas/Esquema-Nomes-Simbolos.md). As peças de ar e de óleo estão em
[`desenhos/`](../crates/rustsimu-core/desenhos/README.md), e o leitor em
[`canonical.rs`](../crates/rustsimu-core/src/symbols/canonical.rs).

Esta pasta vai nos pacotes: o programa lê-a ao arrancar.
