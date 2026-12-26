# Decisões

Uma página curta por decisão: o que se decidiu, porquê, o que ficou de fora e onde se vê no programa.
Uma decisão nova leva o número seguinte. Se mudar uma antiga, corrige-se a página dela e diz-se o que era.

| | Decisão | Em resumo |
|---|---|---|
| 1 | [O que o programa faz, e o que deixou de fazer](01-ambito.md) | Comando e potência, ar e óleo, com lista de peças |
| 2 | [O formato dos projetos é o `.toml`](02-formato-dos-projetos.md) | `.toml` por omissão; o `.cad` só se importa e exporta |
| 3 | [O `.ct` do FluidSIM só se importa](03-ct-so-se-importa.md) | Abre-se, mas não se grava nesse formato |
| 4 | [Todos os bornes na grelha](04-grelha.md) | Módulo de 48 px, bornes em múltiplos de 24 |
| 5 | [A nossa peça é que manda](05-a-nossa-peca-manda.md) | Uma peça de fora com equivalente passa a ser a nossa |
| 6 | [Os símbolos estão em pastas com um `biblioteca.toml`](06-bibliotecas-de-simbolos.md) | IEC, QET e as do utilizador, no mesmo formato |
| 7 | [O nome de um borne vem das propriedades](07-nomes-dos-bornes.md) | Nunca se escreve no desenho de uma peça elétrica |
| 8 | [As vias de ar e de óleo veem-se sempre](08-vias-de-ar-e-oleo.md) | Todas desenhadas, e nada anda sem alimentação |
| 9 | [As válvulas direcionais configuram-se](09-valvulas-configuraveis.md) | Uma válvula com opções, em vez de uma peça por modelo |
| 10 | [Um solenoide liga-se à válvula pela TAG](10-eletricidade-e-fluidos.md) | `1Y1` comanda `1V1`, também noutra folha |
| 11 | [Cada condutor tem a sua cor](11-cores-dos-condutores.md) | L1, L2, L3, N, PE, CC; ligadas de origem |
| 12 | [Uma TAG repetida não dá aviso](12-tags-repetidas.md) | É cuidado de quem desenha |
| 13 | [Os fios, os números e os cabos](13-fios-e-numeros.md) | A 90°, presos aos bornes, numerados por potencial |
| 14 | [Uma só interface, em Slint, com a licença GPL](14-uma-so-interface.md) | Computador, tablet e telemóvel; Windows, Linux, macOS e Android |
| 15 | [As regras no núcleo, as janelas na aplicação](15-nucleo-sem-interface.md) | O núcleo não conhece a interface, e as pastas têm uma ordem |
| 16 | [O ecrã e o papel mostram o mesmo](16-um-so-desenho.md) | As mesmas medidas na folha, no PDF, no SVG e no DXF |
| 17 | [Os relatórios calculam-se, e saem em Excel](17-relatorios.md) | Sempre a partir do esquema; Excel, além do CSV |
| 18 | [O catálogo de artigos fica fora dos projetos](18-catalogo-de-artigos.md) | Serve a todos; o projeto leva uma cópia dos dados |
| 19 | [A legenda da folha é uma tabela](19-legenda-em-tabela.md) | Linhas, colunas e células, com campos entre chavetas |
| 20 | [A interface não fala de outros programas](20-nomes-de-outros-programas.md) | Os nomes só aparecem ao importar e exportar |
| 21 | [Quatro línguas, em todos os textos](21-linguas.md) | pt-BR, pt-PT, espanhol e inglês |
| 22 | [O utilizador é que decide o que envia](22-pedir-uma-peca.md) | O relatório de conversão pode seguir por uma issue |
| 23 | [As regras da casa, e quem as vigia](23-regras-da-casa.md) | Tamanhos, READMEs, retrato e um teste guardião |

## As quinze de novembro

Antes destas páginas, as decisões estavam numeradas de D1 a D15 na [avaliação técnica](../historico/Avaliacao-Tecnica-Completa-RustSimu.md). Alguns comentários do código e documentos antigos ainda usam esses números.

| Antiga | Assunto | Hoje |
|---|---|---|
| D1 | O `.cad` deixa de ser formato de gravação | [2](02-formato-dos-projetos.md) |
| D2 | Nomes codificados dos símbolos | Substituída pela [6](06-bibliotecas-de-simbolos.md) |
| D3 | Símbolos sem bornes não entram na simulação | Em vigor: `is_wireable`, em `symbols/canonical.rs` |
| D4 | PDF vetorial, com o tipo de letra incluído | [16](16-um-so-desenho.md) |
| D5 | Grelha de 48 px | [4](04-grelha.md) |
| D6 | Todos os bornes com nome | [7](07-nomes-dos-bornes.md) |
| D7 | Referências cruzadas e réguas de bornes | Em vigor: [Referencias-e-reguas.md](../normas/Referencias-e-reguas.md) |
| D8 | Grupos e seleção de várias peças | Em vigor: `editing/selection.rs` e `editing/transform.rs` |
| D9 a D15 | Barras, painéis, menus e janelas | Eram da interface antiga; a de hoje está na [14](14-uma-so-interface.md) |
