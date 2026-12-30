# Um bloco faz o que as peças dele fariam

**Decidido em** 27/12/2026. O utilizador aprovou os desenhos no mesmo dia, com o bloco 3/2 feito de duas 3/2 em série, a via 2 única no bloco 5/2 e os detectores de posição sem bornes, ligados pela TAG.

## O que se decidiu

- **Um gerador de vácuo tem uma curva.** Com a sucção fechada chega ao vácuo máximo; com ela aberta aspira o caudal da ficha, e entre os dois vai a direito. Abaixo da pressão de trabalho faz menos das duas coisas.
- **Um gerador parado comunica com a sala:** o vácuo desfaz-se pelo escape.
- **O sopro** é o ar de um depósito que enche com o gerador a trabalhar e sai pela sucção ao cortar o ar.
- **Uma ventosa segura** se a depressão vezes a área chegar para o peso com a margem de segurança. Encosta-se e afasta-se a peça à mão, com a simulação a correr.
- **A economizadora** fecha quase toda quando a ventosa dela está livre, para as outras não perderem o vácuo.
- **Os blocos calculam-se pelas peças de dentro:** o temporizador é um estrangulador e um depósito, o módulo de passo é uma 3/2 de memória com uma «E» e uma «OU», o bimanual é uma «E», uma «OU» e um temporizador que corta.
- **Os módulos de passo encostam uns aos outros,** via com via, sem tubo. O A começa desligado e o rearme desliga-o; o B é o último da fila, começa ligado e o rearme liga-o.
- **O sequenciador** dá ar a uma saída de cada vez. A confirmação só conta no passo dela e com ar em AUTO; cada impulso em MAN avança um.
- **O bimanual** só dá ar se as duas mãos chegarem com menos de 0,5 s entre elas, e só volta a dar depois de se largarem as duas.
- **Os blocos de segurança** têm duas gavetas, cada uma com a bobina dela (`1Y1A` e `1Y1B` para o `1V1`), e só dão ar com as duas atuadas. Os detectores de posição são contactos com a TAG `1B1A` e `1B1B`.
- **Os blocos de segurança são para ensinar:** mostram o princípio da redundância e não substituem um cálculo de segurança.

## O que se assumiu

As fichas não dão estes números:

| | |
|---|---|
| Comutação dos temporizadores | A 3 bar no depósito; é um ajuste nosso |
| Rearme das comutadas | 0,1 bar abaixo da comutação; 0,03 bar no vácuo |
| Depósito do bimanual | 0,21 l, para dar 0,5 s a 6 bar |
| Gerador parado | O caudal de sucção perde 5 kPa a sair |

## O que ficou de fora

- A curva real de cada marca de gerador.
- A avaria de uma gaveta de segurança: vê-se tirando a tensão a uma bobina.

## Onde se vê

`crates/fluidos/src/motor/{vacuo,blocos}.rs`; `sim/fluids/`, `symbols/pneu/` e `symbols/params/`, com os ficheiros `vacuo` e `blocos` ou `vacuum` e `blocks`; as provas em `tests/pecas/vacuo.rs` e `tests/pecas/blocos.rs`, contra uma conta feita à parte.
