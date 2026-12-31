# Uma malha fechada na folha

**Decidido em** 30/12/2026, no fecho do lote E, ao montar na folha as provas E61 a E70 e E78 a E80. Completa as decisões [45](45-um-segundo-dura-um-segundo.md), [56](56-a-malha-fechada-do-cilindro.md) e [60](60-os-proporcionais-na-folha.md). São escolhas nossas.

## O que se decidiu

- **Com uma malha, o passo parte-se em partes de 5 ms no máximo.** Há uma malha quando o projeto tem um sensor de medida contínua e uma válvula proporcional comandada por um sinal. A elétrica e os fluidos trocam valores em cada parte, e a resposta é a mesma com passos de 10, 20, 40 ou 100 ms, a menos de 0,05 mm. Sem malha, o passo continua inteiro e nada muda.
- **A válvula obedece ao que o controlador pediu no fim da parte anterior.** Com o pedido tirado a meio do passo, o PID ainda via a medida velha e perdia a derivada: em ar, a sobre-elevação era de 11 mm em vez de 2.
- **No arranque há uma parte sem duração,** para os sensores lerem antes de o controlador pedir.
- **Folhas que não se nomeiam não esperam umas pelas outras.** Num projeto com malhas, só dão o passo juntas as folhas com uma palavra de uma TAG em comum. Na dúvida ficam juntas.
- **Uma conta da rede já feita vale para o passo inteiro,** e não só para uma passagem.
- **Um passo que ainda está a meio quando o relógio toca não atrasa o tempo.** O passo seguinte é pedido mal ele chega. Antes esperava-se pelo toque seguinte, e um passo de 21 ms em 40 chegava para o relógio andar a 0,84.

## Os dois projetos

Um cilindro em pé segura 10 kg a 50 mm, sobe para 100 mm, e recebe mais 100 N. Os ganhos fixaram-se antes, numa conta à parte das mesmas equações (Runge-Kutta a 25 µs), e a folha tem de dar o mesmo.

| Na folha, com PID | Ganhos (Kp, Ki, Kd) | Sobre-elevação | Acomodação | Desvio com a carga | Recuperação | Erro final |
|---|---|---|---|---|---|---|
| Limite E70 | | 5 mm | 2,5 s | 20 mm | 2 s | 0,5 mm |
| Ar | 8; 5 1/s; 600 ms | 2,34 mm | 1,90 s | 10,66 mm | 0,73 s | 0,12 mm |
| Óleo | 25; 20 1/s; 300 ms | 1,42 mm | 1,26 s | 0,06 mm | não sai de ±1 mm | menos de 0,1 mm |

Os ganhos não são os da bancada: a alimentação, os tubos e a válvula são os das peças do programa. Sem integral também se chega ao sítio, porque a válvula fechada segura a carga. Com os tubos trocados, o cilindro foge até ao batente.

## A fluidez com oito malhas (E80)

Compilação release, 3 × 60 s depois de 10 s a aquecer, no pior das três medidas:

| | Limite | Quatro malhas de ar e quatro de óleo | LE01 |
|---|---|---|---|
| Imagem, p95 | 20 ms | 19,7 ms | 17,0 ms |
| Imagem, p99 | 33,4 ms | 29,8 ms | 19,9 ms |
| Comando até à imagem, p95 | 100 ms | 59,5 ms | 48,5 ms |
| Segundos simulados por segundo | 0,98 a 1,02 | 0,995 a 1,000 | 1,000 a 1,001 |

Nas oito malhas a folga das imagens é pequena: numa máquina mais lenta do que a do ensaio (12 threads) já não cumpre.

Repetido em 31/12/2026, no mesmo computador, com as ferramentas do lote I: as oito malhas deram 20,5 a 21,7 ms no p95 das imagens, acima do limite, e a LE01 17,1 a 18,0 ms. O programa medido a 30/12 deu nesse dia os mesmos valores (20,6 a 22,2 ms), por isso a diferença é do computador e não do código.

Depois dos cortes da decisão [63](63-fazer-so-o-que-muda.md), no mesmo dia e numa só medida de 60 s, as oito malhas cumprem com folga: imagens com p95 de 16,9 ms e p99 de 22,6, comandos com 51,8 ms, e 1,000 s simulados por segundo. A LE01 deu 16,9, 17,1 e 38,8 ms, e 1,001.

O cálculo de um passo de 40 ms com oito malhas desceu de 39 para 20 ms. Cada malha anda no conjunto exatamente como anda sozinha.

## No navegador

Medido em 31/12/2026, no mesmo computador e com os mesmos gestos, na página de `dist/web` aberta no Chromium 159 com a placa gráfica. No pior de 3 × 60 s:

| | Limite | LE01 | Uma malha de óleo | Oito malhas |
|---|---|---|---|---|
| Imagem, p95 | 20 ms | 16,8 ms | 16,8 ms | 116,7 ms |
| Imagem, p99 | 33,4 ms | 16,8 ms | 16,9 ms | 116,8 ms |
| Comando até à imagem, p95 | 100 ms | 47,7 ms | 47,9 ms | 132,6 ms |
| Segundos simulados por segundo | 0,98 a 1,02 | 1,000 | 1,000 a 1,001 | 0,263 a 0,265 |
| Um passo de 40 ms, no meio das medidas | | 12 ms | 14 ms | 109 ms |

Depois dos cortes da decisão [63](63-fazer-so-o-que-muda.md), numa só medida de 60 s:

| | LE01 | Uma malha de óleo | Oito malhas |
|---|---|---|---|
| Imagem, p95 e p99 | 16,8 e 16,8 ms | 16,8 e 16,8 ms | 50,0 e 50,1 ms |
| Comando até à imagem, p95 | 30,0 ms | 21,3 ms | 66,8 ms |
| Segundos simulados por segundo | 1,000 | 1,000 | 0,444 |
| Um passo de 40 ms, no meio das medidas | 7,2 ms | 6,0 ms | 46,7 ms |

As oito malhas continuam sem acompanhar o tempo.

As imagens contam-se pelas vezes em que o navegador chama a página para desenhar. Contadas quando o programa acaba de as desenhar, como no computador, andavam para trás e para a frente entre dois toques do ecrã, sem se ver.

A primeira medida mostrou dois defeitos, já corrigidos:

- **Com oito malhas a página bloqueava,** com 2 a 3 s entre imagens, porque os passos se encadeavam. Agora, quando um passo dado na vez da interface demora mais do que o ritmo, ficam 40 ms para desenhar e ouvir quem usa, e não se dão dois passos para recuperar. A simulação anda mais devagar do que o tempo, mas responde.
- **O cálculo estava compilado para ocupar pouco.** Com `opt-level = 3` só em `fluidos` e `rustsimu-core`, um passo ficou 18 a 26 % mais curto, e a página comprimida passou de 8,5 para 9,1 MB.

## No tablet

Medido em 31/12/2026 num tablet com Android 16 (MediaTek MT8781, ecrã de 1440 × 2200 até 120 Hz), uma vez por projeto, com a folha a arrastar e toques num botão: 55 s e 21 toques na aplicação, 28 s e 12 toques na página. A aplicação é a de `MEDIDA=1` do `build-apk.sh`, medida antes dos cortes da decisão [63](63-fazer-so-o-que-muda.md); a página é a de depois deles, no Chrome 159 do tablet. A LE01 mediu-se com a versão final; a malha e o estrela-triângulo, antes dos últimos acertos, que são no ritmo e na passagem entre folhas.

| | | LE01 | Uma malha de óleo | Estrela-triângulo |
|---|---|---|---|---|
| **Aplicação** | Segundos simulados por segundo | 1,000 | 1,000 | 1,000 |
| | Imagens por segundo | 87 | 105 | 79 |
| | Imagem, p95 e p99 | 22,0 e 31,4 ms | 20,5 e 25,3 ms | 25,4 e 41,6 ms |
| | Toque até à imagem, p95 | 202 ms | 98 ms | 188 ms |
| **Página** | Segundos simulados por segundo | 1,000 | 0,985 | 1,000 |
| | Imagens por segundo | 39 | 30 | 70 |
| | Imagem, p95 e p99 | 41,7 e 66,5 ms | 50,0 e 50,1 ms | 16,7 e 16,8 ms |
| | Comando até à imagem, p95 | 68 ms | 51 ms | 38 ms |
| | Toque até à imagem, p95 | 290 ms | 226 ms | 183 ms |

- **A aplicação anda a tempo em todos.** Passa um pouco dos 20 ms do computador no p95, e o p99 do estrela-triângulo passa dos 33,4. Com o zoom de dois dedos, o p95 vai de 22 a 28 ms e o ritmo de 0,974 a 0,989.
- **O toque leva mais uns 100 ms quando a lista de comandos desliza,** porque a interface espera para saber se o dedo vai arrastar. A hora do toque é a de antes de o mandar, por isso conta também o Android.
- **A página anda a tempo e responde nos três.** Um projeto leve cumpre todos os limites. Na LE01 e na malha, as imagens ficam nas 30 a 39 por segundo, abaixo do limite, porque um passo ocupa a vez da interface 24 a 26 ms.
- **Antes dos cortes da decisão [63](63-fazer-so-o-que-muda.md) não cumpria:** a LE01 e a malha andavam a 0,4 do tempo com 16 a 19 imagens por segundo, e o estrela-triângulo ficava nas 18.

## Onde não chega

- Numa página do navegador não há threads, e oito malhas não acompanham o tempo real (ver abaixo). Uma malha acompanha.
- A medida da E80 tem um osciloscópio aberto, com dois traços; os outros sete registam sem janela.
- A E78 prova as 59 fichas nos bornes, nas vias, nos estados e nas unidades, e os blocos nas duas vistas. Ficam por cobrir as marcas e os modelos de catálogo: os valores iniciais são os da ficha ou os nossos.

## O que ficou de fora

- **A simulação num Web Worker:** é o que poria oito malhas a acompanhar melhor o navegador, mas pede outra cópia do programa na página e as folhas a passar de um lado para o outro. O projeto mais pesado que temos e uma malha não precisam dele.

- **Passos de 5 ms em todos os projetos:** custava oito vezes mais sem mudar nada onde não há malha.
- **Uma lista de ligações entre folhas mantida à mão:** uma ligação esquecida separava duas folhas que se falam. As palavras das TAGs erram para o lado seguro.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/shares.rs`, `groups.rs` e `pages.rs`; `crates/rustsimu-app/src/app/pace.rs` e `engine.rs`; `crates/rustsimu-app/examples/fluidez.py`; as provas em `crates/rustsimu-core/tests/pecas/posicao.rs`.
