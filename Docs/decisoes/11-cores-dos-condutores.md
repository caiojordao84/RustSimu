# Cada condutor tem a sua cor

**Decidido em** 18/12/2026 e 21/12/2026.

## O que se decidiu

Um fio tem a cor da linha a que pertence, e o programa descobre-a seguindo o circuito desde a alimentação. A cor atravessa contactos e proteções, mas não as cargas. Estão **ligadas de origem**, e podem desligar-se.

| L1 | L2 | L3 | N | PE | CC+ | CC− |
|---|---|---|---|---|---|---|
| castanho | preto | cinzento | azul-claro | verde e amarelo | vermelho | azul-escuro |

São uma preferência do programa e não do projeto. Um fio pode ter uma cor só dele.

## Porquê

Para o utilizador são das coisas mais importantes num esquema: vê-se logo se uma fase foi parar ao sítio errado.

## O que ficou de fora

Tirar o modo monocromático, que continua a servir para imprimir.

## Onde se vê

`project/wires.rs`.
