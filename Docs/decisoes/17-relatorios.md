# Os relatórios calculam-se, e saem em Excel

**Decidido em** 24/12/2026.

## O que se decidiu

Uma lista de peças, uma régua de bornes ou um diagrama de cabos calcula-se sempre do esquema. Só se guarda o que o utilizador escreveu, como o modelo e o preço.

Qualquer tabela sai em **Excel** (`.xlsx`) além de CSV.

## Porquê

Uma cópia guardada fica desatualizada à primeira mudança. E muita gente não sabe importar um CSV.

## O que ficou de fora

Copiar o aspeto dos relatórios de outros programas. O desenho das páginas é nosso.

## Onde se vê

`project/parts.rs` e `export/project_reports/`.
