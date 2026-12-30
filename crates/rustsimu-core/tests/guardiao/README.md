# O guardião

Um teste que falha quando uma regra da casa é quebrada:

- uma pasta de código sem README, ou um README que não fala de um ficheiro ou fala de um que já não existe;
- uma pasta do núcleo que usa outra à direita dela, ou um README que diz mal de quem ela depende;
- um ficheiro com mais de 800 linhas ou uma função com mais de 150, fora das tabelas de dados;
- um ficheiro que não começa por uma linha a dizer o que faz, ou testes no meio do código;
- código da aplicação ou do núcleo que usa o disco, o relógio ou as threads do sistema diretamente, e que por isso falharia numa página.

A mensagem diz o que fazer e, num ficheiro novo, dá a linha pronta a pôr no README.

```bash
cargo test -p rustsimu-core --test guardiao
```

Só lê ficheiros: não compila nem corre nada do programa. As regras estão em [Regras da casa](../../../../Docs/decisoes/23-regras-da-casa.md).

| Ficheiro | O que tem |
|---|---|
| `main.rs` | O guardião: as regras da casa que ninguém se lembra de verificar à mão |
| `navegador.rs` | O código que também corre no navegador passa pelo disco e pelo relógio que lá existem |
| `ordem.rs` | As pastas do núcleo só usam as que estão à esquerda delas, e o núcleo não conhece a interface |
| `pastas.rs` | As pastas e os ficheiros do repositório que o guardião percorre |
| `readmes.rs` | Cada pasta tem um README, e ele fala do que lá está: nem a menos, nem a mais |
| `tamanhos.rs` | O tamanho dos ficheiros e das funções, e os testes fora do meio do código |
