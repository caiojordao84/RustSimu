# O núcleo do RustSimu

Tudo o que o programa sabe fazer sem uma janela: o modelo do projeto, as peças, a simulação, os formatos e as exportações.

Cada pasta só usa as que estão **à esquerda** dela:

```text
text < base < model < symbols < sim < project < sheet < library < files < editing < export
```

| Pasta | O que tem |
|---|---|
| [`text/`](text/README.md) | As línguas, a ajuda e as mensagens de erro |
| [`base/`](base/README.md) | O que não sabe de esquemas: pastas do sistema, ZIP, letras, formas |
| [`model/`](model/README.md) | O que se grava: projeto, folhas, peças, fios e legenda |
| [`symbols/`](symbols/README.md) | As peças: catálogo, desenhos, bornes e TAGs |
| [`sim/`](sim/README.md) | A simulação elétrica, e a ligação ao ar e ao óleo |
| [`project/`](project/README.md) | O que se tira do esquema: cabos, números, listas, verificação |
| [`sheet/`](sheet/README.md) | O desenho da folha e a legenda |
| [`library/`](library/README.md) | A biblioteca de peças, os artigos e os símbolos do utilizador |
| [`files/`](files/README.md) | Abrir, gravar e importar |
| [`editing/`](editing/README.md) | As regras de edição e os blocos prontos |
| [`export/`](export/README.md) | PDF, SVG, imagens, DXF e os relatórios |

Um tipo ou uma função de que duas pastas precisam vai para a da esquerda.

Nada de janelas, de Slint nem de seletores de ficheiros. O que a interface usa é `pub`.

| Ficheiro | O que tem |
|---|---|
| `lib.rs` | Núcleo do RustSimu: tudo o que não depende da interface (`crates/rustsimu-app`) |
| [`bin/elmt2svg/`](bin/elmt2svg/README.md) | Conversor de elementos |
