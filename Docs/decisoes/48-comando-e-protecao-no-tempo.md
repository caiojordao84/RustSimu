# O comando e a proteção dizem quando vão mudar

**Decidido em** 30/12/2026, na terceira parte do lote D. As provas desta página são D31 a D50 dos [critérios do lote](../Estilo-Valvulas-SVG/Lote-D-criterios.md). Vale por agora na bancada: as peças da folha ainda não usam este cálculo.

## O que se decidiu

- **Cada peça recebe o que mede e o tempo que passa, e diz quanto falta para mudar.** Quem dá os passos corta-os aí. Um atraso de 15 ms acaba aos 15 ms, com passos de 0,1 ms ou de 1 s.
- **Uma condição que se interrompe recomeça a contar.** Vale para as bobinas, os temporizadores, o disparo magnético, o supervisor de fases e a discrepância dos canais.
- **A bobina e os contactos são estados separados.** Um contacto soldado fica fechado com a bobina largada, e o contacto de repouso do mesmo conjunto não fecha: é isso que o retorno de segurança vê. Só cola um contacto que já fechou.
- **Um contacto inversor abre sempre antes de fechar o outro,** e o intervalo recomeça se a bobina voltar atrás a meio.
- **Dois pedidos ao mesmo tempo são recusados os dois.** Um pedido recusado só volta a valer depois de largado: largar um botão nunca faz arrancar o outro sentido.
- **O relé térmico guarda o calor, e não o tempo.** Junta o quadrado da corrente, por isso serve em contínua e em alternada; cortar a alimentação não o apaga; o rearme à mão só pega depois de arrefecer. À corrente de regulação nunca dispara.
- **Uma curva de fabricante entra por pontos,** a frio, com o calor que resta à corrente de regulação tirado da curva a quente. Entre pontos vai a direito em escalas logarítmicas, que é como se publica.
- **O relé de segurança dá permissão, e não a ordem de marcha.** Uma abertura de canal, por curta que seja, faz cair a permissão. O rearme é um flanco novo, com os canais fechados e o retorno presente.
- **O supervisor de fases vê tensões, e não correntes:** um motor parado não é uma fase em falta. Vigiar a ordem das fases é uma opção.
- **Em alternada, uma bobina e um supervisor seguem o valor eficaz do último período.** Acrescenta até um período de atraso.

## A curva comercial (D44)

O documento citado nos critérios não estava acessível. Usou-se o catálogo do mesmo fabricante, com a origem em `tests/fixtures/curvas`. Ele dá tempos médios e a tolerância do limiar, e não uma banda de tempos: a banda do ensaio é essa tolerância, 1,14 ± 0,06, passada para tempos. O modelo não leva os pontos de 1,3, 4, 6 e 10 vezes a regulação, e acerta neles dentro da banda, com três fases e com duas. A quente acerta a partir de 2 vezes; abaixo disso não foi conferido.

## Onde não chega

- O disparo magnético segue o módulo da corrente que recebe. Em alternada tem de receber o valor eficaz ou o de pico, conforme o limiar.
- O fusível não arrefece e corta logo: não há arco nem curva de fabricante.
- O campo do íman de um cilindro é o de um dipolo pequeno.
- O tempo de arrefecer da curva comercial é uma escolha nossa: o catálogo não o dá.
- O relé de segurança é uma lógica de ensino, e não valida uma máquina.

## O que ficou de fora

- **Temporizadores que somam passos sem dizer quando acabam,** como os da folha de hoje: o instante depende do passo.
- **Só a constante de tempo do T300 para as peças comerciais:** a curva verdadeira não segue uma exponencial única.

## Onde se vê

`crates/rustsimu-core/src/sim/solver/control.rs` e `control/`; os ensaios em `tests/simulacao/comando_no_tempo.rs` e `protecao_no_tempo.rs`.
