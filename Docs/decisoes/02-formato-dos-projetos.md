# O formato dos projetos é o `.toml`

**Decidido em** 05/11/2026 (o `.cad`) e 21/12/2026 (o `.toml`).

## O que se decidiu

Um projeto grava-se em `.toml`, por omissão, em `.json` ou em `.qet`. O `.cad` **só se importa e se exporta**, uma folha de cada vez.

Um campo novo no projeto é opcional, e um ficheiro antigo abre sempre na mesma.

## Porquê

O `.cad` tem uma só folha: guardar nele um projeto com várias perdia as outras sem avisar. O `.toml` lê-se e corrige-se à mão.

## O que ficou de fora

Voltar a gravar em `.cad` por cima do projeto. Quem precisa dele usa Exportar, e o programa diz o que não coube.

## Onde se vê

`files/io.rs`; os testes `ficheiros/projeto.rs` e `ficheiros/conversao.rs`, que gravam tudo noutro formato e confirmam que os mesmos bornes continuam ligados.
