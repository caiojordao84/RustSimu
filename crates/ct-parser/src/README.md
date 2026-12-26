# A leitura de um `.ct`

Primeiro as linhas, depois a página, depois o esquema. Os comentários `// RE:` dizem onde cada coisa está no programa original: não se apagam.

Não conhece as peças do RustSimu, só os nomes dos conceitos delas.

| Ficheiro | O que tem |
|---|---|
| `adaptador.rs` e [`adaptador/`](adaptador/README.md) | Uma `Pagina` do FluidSIM passa a `Esquema`: peças com as suas portas, tubos e textos |
| `dicionario.rs` e [`dicionario/`](dicionario/README.md) | Que peça nossa é cada classe do FluidSIM |
| `escala.rs` | Da escala do FluidSIM para a nossa grelha |
| `esquema.rs` | A página traduzida: peças, portas e troços, nas coordenadas da folha do RustSimu |
| `json.rs` | Uma página lida, em JSON, para comparar com o leitor de referência |
| `lib.rs` | Ler o corpo de um `.ct` do FluidSIM, já decifrado, e passá-lo a um esquema nosso |
| `linhas.rs` | Reconhecer cada linha do corpo de um `.ct`: propriedade, objeto, porta, ligação ou desenho |
| `main.rs` | O leitor na linha de comandos: lê um corpo `.ct` decifrado e escreve o resumo |
| `pic.rs` | Ler o `PIC.BIN`, os desenhos das peças do FluidSIM, e passá-los a SVG |
| `redes.rs` | A rede de uma página: que portas são o mesmo ponto |
| `sym.rs` | Os desenhos que vêm dentro do `.ct` (blocos `BEGINSYM`/`SYM`), um por estado, passados a SVG |
| `varrer.rs` | Ler o corpo de um `.ct` de uma ponta à outra |
