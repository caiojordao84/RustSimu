# Testes do núcleo

Um programa de testes por assunto. Cada pasta tem um `main.rs`, que diz os módulos, e cada módulo
começa por dizer o que verifica.

| Pasta | O que verifica |
| :--- | :--- |
| [`simulacao/`](simulacao/README.md) | A simulação elétrica: o que conduz, o que liga e o que dispara. |
| [`fluidos/`](fluidos/README.md) | Ar e óleo: válvulas, atuadores, vácuo, pressões e caudais. |
| [`pecas/`](pecas/README.md) | A prova de cada peça, o que todas cumprem, e se a matriz das peças diz a verdade. |
| [`simbolos/`](simbolos/README.md) | As peças do catálogo e os seus desenhos: bornes, estados e grelha. |
| [`folha/`](folha/README.md) | Medidas, textos, propriedades, fios e o que está debaixo do cursor. |
| [`ficheiros/`](ficheiros/README.md) | Abrir, gravar, converter e exportar. |
| [`relatorios/`](relatorios/README.md) | Listas, relatórios, referências cruzadas e as línguas. |
| [`guardiao/`](guardiao/README.md) | As regras da casa: um README em cada pasta, a ordem das pastas e o tamanho dos ficheiros. |
| [`comum/`](comum/README.md) | Ajudas que mais de um programa usa. Não é um programa de testes. |
| [`fixtures/`](fixtures/README.md) | Ficheiros de ensaio. Os projetos ficam em `fixtures/projetos/`. |

Os testes de um módulo só, sem ligar partes, ficam junto dele em `src/<nome>/tests.rs`.

```bash
cargo test -p rustsimu-core --test simulacao
cargo test -p rustsimu-core --test ficheiros qet
```

## Regras

- Um teste nunca passa por faltar um ficheiro: ou o ficheiro está no repositório, ou o teste fica
  como ignorado, com a razão escrita, e falha se for pedido sem ele.
- Um teste que grava usa `comum::Pasta`, uma pasta só dele que se apaga no fim.
- Antes de escrever uma ajuda nova, ver `comum/`: a bancada de ensaio está lá, em `bancada.rs`.

## Os que só correm a pedido

Folhas de prova, para rever os desenhos à vista:

```bash
RUSTSIMU_PROVA=<pasta> cargo test -p rustsimu-core --test simbolos prova -- --ignored
RUSTSIMU_PROVA=<pasta> cargo test -p rustsimu-core --test folha prova -- --ignored
```

Folhas de prova das peças, para as abrir no programa (ficam em `.provas/`, na raiz e fora do git):

```bash
cargo test -p rustsimu-core --test pecas escreve_a_folha -- --ignored
```

Importação de `.ct`, com os exemplos que vêm com o FluidSIM (não podem estar no repositório):

```bash
RUSTSIMU_CT=<pasta> cargo test -p rustsimu-core --test ficheiros fluidsim -- --include-ignored
```
