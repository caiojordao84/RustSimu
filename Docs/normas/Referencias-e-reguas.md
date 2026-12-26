# Referências cruzadas e réguas de bornes

O que o programa segue para dizer onde está uma peça e como se chamam as réguas de bornes. O código está
em `crates/rustsimu-core/src/project/xref/`. A especificação original, de novembro de 2026, está no
[histórico](../historico/Referencia-Cruzada-Reguas-Bornes-IEC81346.md).

## Onde está uma peça

Cada folha divide-se em colunas com números e linhas com letras, como num mapa. De origem são 8 colunas
(`1` a `8`) e 6 linhas (`A` a `F`), e mudam-se nas propriedades da folha.

`2.C6` é a folha 2, linha C, coluna 6.

## Quem comanda quem

As peças com a mesma TAG são do mesmo aparelho. A bobina, o relé térmico ou o atuador é a peça
principal, e os contactos com essa TAG pertencem-lhe, também noutras folhas. Um contacto sem nenhuma peça
principal fica assinalado.

## Réguas de bornes (IEC 81346)

Uma régua tem a letra **X**. O que vem a seguir diz para que serve:

| Nome | Serve para |
|---|---|
| `XP` ou `X0` | Potência: alimentação e motores |
| `XC` | Comando: botões, sensores e sinalização |
| `XT` | Medição: transformadores de corrente e de tensão |
| `X1`, `X2`… | Uso geral |

Dois bornes com o mesmo número na mesma régua ficam assinalados. Renumerar segue as folhas pela ordem e,
em cada uma, de cima para baixo e da esquerda para a direita.

A numeração dos bornes dos aparelhos está em [numeracao_bornes.md](numeracao_bornes.md).
