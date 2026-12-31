# O que não sabe de esquemas

Ferramentas que serviriam noutro programa: pastas do sistema, codificações, ZIP, folhas de cálculo, medir letras e a lista de formas com que se desenha.

Se um ficheiro precisa de saber o que é uma peça ou um fio, não é daqui.

**Usa:** `text`.

| Ficheiro | O que tem |
|---|---|
| `archive.rs` | Escrever e ler ficheiros `.zip` |
| `cp1252.rs` | Ler e escrever Windows-1252, a codificação dos ficheiros `.cad` do CADe_SIMU |
| `disk.rs` | O disco: o do sistema ou, no navegador, um em memória (`disk/memory.rs`) com as mesmas funções |
| `encoding.rs` | Escrever dados dentro de texto: base64 e os sinais que o XML reserva |
| `letters.rs` | As letras com que a folha escreve: o tipo de letra, a largura de um texto e a quebra em linhas |
| `order.rs` | A ordem em que se espera ver nomes com números: K2 antes de K10 |
| `paths.rs` | Onde estão os símbolos e os exemplos, e onde o programa pode gravar, em cada sistema |
| `scene.rs` e [`scene/`](scene/README.md) | Lista de formas de uma folha, sem interface gráfica |
| `shelf.rs` | O que o utilizador guarda para usar noutros projetos (modelos de legenda, blocos prontos) |
| `spreadsheet.rs` | Ler tabelas feitas noutros programas: Excel (`.xlsx`) e texto (`.csv`, `.txt`) |
| `tables.rs` | Tabelas de procura rápida, para o que a simulação consulta milhares de vezes por passo |
