# Os símbolos estão em pastas com um `biblioteca.toml`

**Decidido em** 25/12/2026.

## O que se decidiu

Os símbolos do programa (`simbolos/IEC` e `simbolos/QET`) e os do utilizador têm o mesmo formato: uma pasta com um `biblioteca.toml` e um `.svg` por desenho. Um símbolo do utilizador diz de que peça é o desenho, e simula como ela.

O `id` e o `slug` de um símbolo **não mudam**: estão guardados nos projetos.

## Porquê

Substitui o catálogo de nomes codificados de 06/11/2026 (decisão D2). Um `.toml` lê-se e corrige-se à mão, e quem quiser uma biblioteca NEMA ou ABNT faz como nós.

## O que ficou de fora

O `.lib` do CADe_SIMU: só guarda traços, tem um número limitado de símbolos e não havia nenhum ficheiro para experimentar. O código que existia saiu.

## Onde se vê

[Esquema-Nomes-Simbolos.md](../normas/Esquema-Nomes-Simbolos.md), `library/libraries/` e `symbols/canonical.rs`.
