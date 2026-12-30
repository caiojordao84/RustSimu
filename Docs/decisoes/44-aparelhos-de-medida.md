# Os aparelhos de medida contam o tempo da simulação

**Decidido em** 29/12/2026. Vale para a medição e a sinalização do lote C. Os desenhos foram aprovados em 30/12/2026, e as peças estão na folha, provadas e aprovadas a trabalhar no mesmo dia.

## O que se decidiu

- **Um aparelho recebe leituras com o tempo que elas duraram.** Uma pausa ou outro ritmo não mudam a energia, o tempo nem a média.
- **O valor muda no fim de cada intervalo do aparelho,** e antes do primeiro não há valor nenhum.
- **A potência reativa é a da frequência principal.** A aparente é o produto dos valores eficazes. Numa onda deformada, as três não fecham o triângulo.
- **O ohmímetro mede primeiro sem a corrente de teste.** Com mais de 10 mV no circuito, avisa e não a liga.
- **O capacímetro cronometra de 1 a 2 V.** Se a subida não for a direito, diz que há outro caminho para a corrente.
- **O osciloscópio tira amostras ao seu ritmo,** e avisa quando o sinal muda mais depressa do que elas. Sem disparo, fica o traço anterior: não se inventam amostras.
- **Cada canal do osciloscópio tem a sua referência.** Com massa comum, avisa se as duas não estiverem no mesmo potencial, e não faz um curto-circuito.
- **O cronómetro conta a subida dos sinais.** Se chegarem juntos, a reposição vence a paragem, e a paragem vence o início.
- **O wattímetro trifásico tem um neutro opcional.** Sem ele, usa um ponto estrela interno.
- **A condutância do sensor de força sobe a direito com a força.** O texto da ficha diz que a resistência sobe, mas os valores dela descem de 900 kΩ para 11,1 kΩ. Seguem-se os valores.
- **A roda do sensor Hall tem oito dentes,** com intervalos da mesma largura. Na posição zero, o meio de um dente está à frente do sensor.
- **O sinaleiro e a lâmpada são a mesma peça,** a 9008, com os ajustes das duas fichas.

## Na folha e na janela

- **Um aparelho tem a sua resistência no circuito.** O voltímetro tem 1 MΩ e o multímetro 10 MΩ, por isso mudam um pouco o que medem, como os verdadeiros. O amperímetro tem uma queda pequena.
- **Carregar num aparelho, com a simulação a correr, abre a janela dele.** Um menu à parte obrigava a procurar qual era.
- **O seletor do multímetro e os botões do osciloscópio são ajustes da peça.** Mudam-se a medir, ficam no projeto e desfazem-se. Desfazer não faz a simulação voltar atrás.
- **Parar o gráfico não para a simulação.** Para medir com calma, guarda-se o que o aparelho tinha nesse instante.
- **O osciloscópio leva a tabela de amostras em CSV,** e os outros o que está no gráfico.
- **Uma média um milhão de vezes menor do que a onda escreve-se zero.** É o resto da conta.
- **As entradas do cronómetro chamam-se ON, OFF e RST.** Com START, STOP e RESET os nomes ficavam uns por cima dos outros. Mudam-se nas propriedades.
- **Uma fuga na lâmpada com terra vai para o PE,** e faz disparar o diferencial.

## Onde se vê

`crates/rustsimu-core/src/sim/instruments` `tests/simulacao/instrumentos.rs` e, na folha, `tests/pecas/{aparelhos,multimetro,osciloscopio,lampadas,janela}.rs`. A janela está em `crates/rustsimu-app/src/windows/meters.rs`. Os desenhos estão em [`revisao-lote-c.html`](../Estilo-Valvulas-SVG/revisao-lote-c.html).
