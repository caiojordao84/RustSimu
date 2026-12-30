# O que entra na 0.0.4A, e o que fica para a 0.0.x

**Decidido em** 30/12/2026. Muda a [decisão 24](24-todas-as-pecas.md), que punha todas as peças na 0.0.4.

## O que se decidiu

**Na 0.0.4A:**

- Os lotes A (ar), B (óleo) e C (rede elétrica com valores), já feitos.
- Do lote D, o que está provado: os motores de contínua e universais, a bancada, a ligação de eixos e o botão FS460.
- O lote E inteiro: sinais analógicos, controlo e proporcionais.
- Do lote I: a imagem na folha, a régua de distâncias do cilindro com os sensores no sítio, e as cinco ferramentas da folha (texto, retângulo, elipse, indicador de estado e lista de peças), também a importar.
- A versão para o navegador.

**Numa versão 0.0.x a seguir:**

- O resto do lote D: quinze máquinas, o comando e a proteção, o automóvel, e a prova das 77 peças nossas sem ficha.
- Os lotes F (digital), G (GRAFCET) e H (ANSI/NEMA).
- O resto do lote I: diagrama de estados, diagrama funcional e ligações ao exterior.

**A exigência não baixa.** Uma peça que entra passa pelas cinco colunas e tem o seu teste. A release confere-o pela coluna Versão da lista.

## Porquê

O que está feito já serve, e o programa não depende do que falta. As peças do lote D que já existiam continuam a trabalhar com as regras que tinham, e o cálculo novo delas está só na bancada: nenhuma peça da folha o usa.

## O que isto quer dizer

- As peças antigas do lote D que ficam para depois saem na 0.0.4A **sem a prova completa**: contactores, relés, proteções, variadores e motores de alternada seguem as regras de antes, com a tensão a decidir se trabalham.
- Um motor de alternada na folha ainda não tem binário nem corrente de arranque, e um relé térmico ainda não dispara pela curva dele.
- Dos 275 exemplos `.ct`, 151 estão completos. Com o lote E podem chegar a 183; os outros 92 têm peças digitais ou GRAFCET.
- As peças digitais dos projetos antigos continuam a abrir como um bloco simples.

## O que ficou de fora

- **Publicar já, sem o lote E:** os controladores e os sensores analógicos que vêm de um `.ct` continuariam sem simular.
- **Tirar da biblioteca as peças por provar:** os projetos de hoje usam-nas, e elas trabalham.

## Onde se vê

A coluna Versão da [`Matriz.csv`](../Component-Library-RustSimu/Matriz.csv) e da [`Paleta.csv`](../Component-Library-RustSimu/Paleta.csv), o `lista.py --publicar`, e o [ROADMAP](../ROADMAP.md).
