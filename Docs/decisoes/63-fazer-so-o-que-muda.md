# Desenhar e calcular só o que muda

**Decidido em** 31/12/2026, no fecho da 0.0.4A, porque a página do navegador não acompanhava o tempo num tablet. Completa as decisões [45](45-um-segundo-dura-um-segundo.md) e [61](61-uma-malha-na-folha.md). Vale também para a aplicação.

## O desenho

- **Entre duas imagens só se refazem os sítios que mudaram.** O núcleo compara a lista de formas nova com a anterior e dá até seis retângulos; a placa gráfica refaz só esses. Se for mais de metade da folha, ou se a folha mudar de sítio ou de zoom, desenha-se inteira. Na dúvida conta-se a mais.
- **Arrastar a folha dentro da margem já desenhada não a redesenha.**
- **A página não lê o estado do WebGL.** Cada pergunta esperava pela placa gráfica, e no tablet eram 10 a 24 ms por imagem. O desenho seguinte acerta o estado todo, por isso ninguém o usava.
- **O papel de cada fio (fase, neutro, terra) calcula-se uma vez por desenho,** e não uma vez por fio.

## O cálculo

Nenhum destes cortes muda um resultado.

- **Uma volta que deixa as peças como estavam não se repete.** Dava-se sempre pelo menos mais uma, para confirmar. Era metade das voltas.
- **Uma folha só elétrica que recebe o mesmo das outras não repete a conta,** desde que a última tenha deixado as peças como as encontrou. Sem esta segunda condição, o contacto de um temporizador de outra folha largava com ele ainda ligado: a passagem com tempo só conhece os temporizadores da própria folha, e é a seguinte que o acerta. As de ar e de óleo ainda se acertam um pouco, e continuam a repetir.
- **Mudar a corrente de uma fonte não refaz a matriz da rede.** Um controlador muda a dele a cada instante.
- **Uma conta já feita reconhece-se pelos valores,** e não por um texto com todos eles.
- **As tabelas da simulação usam uma procura mais simples** (`base/tables.rs`). A do Rust protege-se de chaves escolhidas de propósito para a atrasar, o que aqui não acontece.

## O ritmo

- **Na vez da interface, um passo que leva mais de metade do ritmo dá-se sozinho e espera pela imagem dele.** O seguinte vem logo depois dela. Antes davam-se dois ou mais seguidos, e a imagem esperava por todos.

## Como se provou

- O estado completo da simulação, antes e depois dos cortes na conta da rede, é igual até ao último algarismo em 89 projetos e 5418 passos, com os comandos acionados.
- As voltas e as passagens que agora se saltam fizeram-se na mesma num ensaio, com comandos, proteções e projetos juntos dois a dois para se atrapalharem: 305 679 voltas e 20 134 passagens, e nenhuma mudou nada.
- O retrato do programa não tem diferenças.
- Ficam os testes `uma_volta_a_mais_nao_muda_nada`, `repetir_sem_tempo_nem_novidades_da_o_mesmo`, `o_contacto_de_um_temporizador_de_outra_folha_nao_larga`, os de `base/scene/changes` e `um_passo_demorado_espera_pela_imagem`.

## O que ficou de fora

- **A simulação num Web Worker:** é o que falta para o tablet chegar às 60 imagens por segundo com um projeto pesado, porque um passo ainda ocupa a vez da interface 24 a 26 ms. Pede outra cópia do programa na página e as folhas a passar de um lado para o outro.
- **Passos maiores ou menos instantes por passo:** mudavam os resultados.

## Onde se vê

`crates/rustsimu-core/src/base/scene/changes.rs` e `base/tables.rs`; `cascade.rs`, `pages.rs`, `grid/timed.rs` e `values/circuit.rs` em `crates/rustsimu-core/src/sim/solver`; `gpu.rs`, `engine.rs` e `pace.rs` em `crates/rustsimu-app/src/app`. As medidas estão na [decisão 61](61-uma-malha-na-folha.md).
