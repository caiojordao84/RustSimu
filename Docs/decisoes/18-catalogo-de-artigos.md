# O catálogo de artigos fica fora dos projetos

**Decidido em** 24/12/2026.

## O que se decidiu

O catálogo está na pasta da aplicação e serve a todos os projetos. A peça guarda só que artigo é, e o projeto leva uma cópia dos dados, para se ver igual noutro computador.

Ao importar, um campo vazio nunca apaga um preenchido.

## Porquê

O preço de uma peça é o mesmo em todos os projetos, mas um projeto entregue a um cliente não pode mudar porque o catálogo mudou.

## O que ficou de fora

Distribuir fotografias de fabricantes, por causa dos direitos de autor. Cada um junta as suas, e elas ficam só no catálogo.

## Onde se vê

`library/articles.rs`.
