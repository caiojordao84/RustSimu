# As regras no núcleo, as janelas na aplicação

**Decidido em** 21/12/2026 e 25/12/2026.

## O que se decidiu

Tudo o que é regra (o que simula, o que se liga, o que um formato guarda) está em `rustsimu-core`, sem nada de janelas. A aplicação diz onde se tocou e mostra a resposta.

No núcleo, cada pasta só usa as que estão à esquerda dela: `text` < `base` < `model` < `symbols` < `sim` < `project` < `sheet` < `library` < `files` < `editing` < `export`.

## Porquê

Uma regra na interface não se consegue testar sem abrir janelas, e repete-se na janela seguinte. Antes desta ordem havia 48 pares de módulos a depender um do outro.

## O que ficou de fora

Usos ao contrário. Quando duas pastas precisam do mesmo, ele passa para a da esquerda.

## Onde se vê

O teste `guardiao`, no núcleo, falha se uma pasta usar outra da direita.
