# Lista de peças

Estas são todas as peças que o RustSimu há de ter. A coluna Versão diz quais saem na **0.0.4A** e quais ficam para uma **0.0.x** a seguir ([decisão 52](../decisoes/52-o-que-entra-na-0-0-4a.md)); a exigência é a mesma para todas. Aqui está o que cada uma tem de cumprir e o estado em que está; a ordem do trabalho está no [ROADMAP](../ROADMAP.md).

## Ponto de partida

Contas de 26/12/2026. A coleção de referência tem 598 fichas, e todas estão aqui: conferido nesse dia com o índice público dela. O número FS272 não existe.

| O que há a fazer | Fichas | O que quer dizer |
|---|---:|---|
| **Criar** | 281 | Não temos peça nossa |
| **Completar** | 119 | Temos uma base, mas falta parte da função |
| **Provar** | 101 | Temos a peça ou a ferramenta; falta prová-la com todos os ajustes |
| **Pôr na biblioteca** | 56 | Hoje monta-se com a válvula configurável ou com várias peças; passa a ter entrada própria |
| **Criar variante** | 41 | Símbolo ANSI/NEMA de uma peça que já temos em IEC |
| **Total** | **598** | Com 2594 ajustes e 232 falhas para reproduzir |

Juntam-se 96 peças da nossa biblioteca sem ficha correspondente, que também se provam. Nessa data **nenhuma peça estava dada como provada**, nem as que já funcionavam: os testes de então não cobriam todos os ajustes e falhas das fichas. As já provadas estão na [lista](Lista.md). Hoje são 110: os atuadores com a eletroválvula embutida deixaram de contar com a ficha do cilindro simples e provam-se à parte, e entraram a fonte de corrente, o IGBT, o optoacoplador, o LED de cátodo comum e o pressostato eletrónico de ar.

## Quando uma peça está pronta

Uma peça só conta quando passa nas cinco colunas da `Matriz.csv` e tem um teste com nome:

| Coluna | O que exige |
|---|---|
| **Desenho** | Símbolo nosso, pela IEC 60617, a ISO 1219-1 ou a ANSI/NEMA, em todos os estados e nas 8 orientações. Bornes na grelha e todas as vias de ar e óleo à vista |
| **Simulação** | Faz o que a ficha descreve, e **não** faz nada sem alimentação, com ela ao contrário ou com um borne solto |
| **Ajustes e falhas** | Todos os ajustes da ficha nas propriedades, com a faixa e o valor inicial, e cada um muda o resultado. Todas as falhas se podem ligar e têm o efeito certo |
| **Integração** | Nome nas quatro línguas, procura na biblioteca, propriedades, verificação do projeto, lista de peças, guardar e reabrir em `.toml`, `.json` e `.qet`, exportar, e importar a classe `.ct` se existir |
| **Aprovação** | O utilizador viu o desenho no comparador e a peça a funcionar num circuito |

Em **Teste** escreve-se o nome do teste automático. Sem ele, a peça não conta, mesmo com as cinco colunas feitas. "Não se aplica" só serve quando a ficha não tem aquilo: uma ferramenta da folha não tem falhas.

### O que o teste verifica

- O valor calculado, com uma margem escrita no teste, no mínimo, no valor inicial e no máximo de cada ajuste.
- O valor esperado vem de uma conta feita à parte, pela lei física ou pela tabela da função. Nunca se copia do resultado do programa.
- O estímulo a entrar e a sair: abrir e fechar, encher e esvaziar, ligar e desligar.
- O mesmo resultado depois de guardar e reabrir, e com a simulação mais depressa ou mais devagar.

### O que não vale

- Um desenho sem cálculo, ou uma passagem simples a fazer de filtro ou de arrefecedor.
- Um símbolo de "Mais símbolos" no lugar de um nosso.
- Duas fichas com a mesma peça sem se distinguirem. Podem partilhar o cálculo, mas cada uma encontra-se pelo seu nome e tem o seu desenho.
- Marcas de fabricantes ou nomes de outros programas na interface.
- Copiar desenhos, textos ou exemplos da coleção de referência.

## Lotes

| Lote | Assunto | Fichas | Sem ficha | O que é preciso construir antes |
|---|---|---:|---:|---|
| **A** | Ar | 116 | 3 | Pressão em número e volumes que enchem e esvaziam. Hoje um tubo só está sob pressão, em escape ou sem pressão |
| **B** | Óleo | 120 | 0 | Pilotagem, compensação de pressão, carga e temperatura |
| **C** | Rede elétrica com valores | 71 | 16 | Tensão e corrente em cada ramo. Hoje um fio só tem fase, neutro, terra, + ou − |
| **D** | Máquinas, comando e proteção | 102 | 77 | O lote C, e eixos com velocidade, binário e carga |
| **E** | Sinais analógicos, controlo e proporcionais | 59 | 0 | Os lotes A, B e C, e carretéis em posição intermédia |
| **F** | Digital | 64 | 0 | Fio digital e cálculo por passos com memória. As portas com sinais elétricos precisam também do lote C |
| **G** | GRAFCET | 9 | 0 | Cálculo de etapas e leitor de condições |
| **H** | Variantes ANSI/NEMA | 42 | 0 | As peças IEC já provadas, e uma terceira biblioteca de símbolos |
| **I** | Folha, diagramas e ligações ao exterior | 15 | 0 | Registo da simulação ao longo do tempo |

Na 0.0.4A entram os lotes A, B, C e E por inteiro, dez fichas do D (as máquinas de contínua e universais, a bancada, a ligação de eixos e o botão FS460) e sete do I (FS590, FS591, FS593 e FS596 a FS599). O resto do D e do I, e os lotes F, G e H, ficam para a 0.0.x.

## Marcar o que se faz

O caminho de uma peça, da declaração à prova, está em [`tests/pecas/`](../../crates/rustsimu-core/tests/pecas/README.md#provar-uma-peça).

1. Mudar a linha da peça na `Matriz.csv` (ou na `Paleta.csv`, se não tiver ficha): `Por fazer`, `Feito` ou `Não se aplica`, e o nome do teste (`comandos::botao_na`).
2. Correr `python3 lista.py`, que confere as contas e refaz a lista.
3. Correr `cargo test -p rustsimu-core --test pecas`: falha se a peça não estiver na biblioteca, se faltar um ajuste, uma falha ou o teste, ou se uma faixa não for a da ficha.

A partir da 0.0.4, a release não sai com peças do âmbito dela por provar: `python3 lista.py --publicar 0.0.4` diz o que falta. Uma peça que mude de versão muda-se na coluna Versão.

"Situação" e a "Função e diferença" são o levantamento de 26/12/2026 e ficam como estavam.

## Ficheiros

| Ficheiro | O que tem |
|---|---|
| [Lista.md](Lista.md) | Todas as peças, por família, com o lote e o que já está feito |
| [Fichas.md](Fichas.md) | A ficha de cada uma: função, ajustes, falhas e ensaio da família |
| [Fichas-Proprias.md](Fichas-Proprias.md) | As fichas das nossas peças que a coleção não tem, escritas por nós no mesmo formato |
| [Matriz.csv](Matriz.csv) | O estado das 598 fichas. É aqui que se marca |
| [Paleta.csv](Paleta.csv) | As 273 entradas da nossa biblioteca, com o estado das que não têm ficha |
| [Provas-Lote-D.csv](Provas-Lote-D.csv) | As 179 peças do lote D: que ensaios provam o cálculo de base de cada uma, e o que falta nele |
| [RustSimu.md](RustSimu.md) | As mesmas 273, com os bornes e as fichas de cada uma |
| [Importacao-CT.md](Importacao-CT.md), [Exemplos-CT.csv](Exemplos-CT.csv) | O que falta aos 275 exemplos `.ct` |
| [Referencias.md](Referencias.md), [QET.csv](QET.csv) | Símbolos de terceiros e classes antigas, só para comparar |
| `lista.py` | Escreve a lista e confere as contas |
| `Original.md` | Texto e imagens da coleção de referência. É de terceiros: fica só neste computador, fora do git |
