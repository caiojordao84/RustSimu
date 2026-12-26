# Símbolos do RustSimu

## Um desenho que se pode testar

A revisão começa pela função da peça. Ao alternar o estado de um disjuntor, a lâmina se move. Os fios continuam no mesmo lugar. Ao renomear o neutro, a legenda muda nos dois desenhos. A proteção permanece nas fases. Esses três gestos resumem o método deste guia.

![6012. O mesmo disjuntor em dois desenhos, com escala e bornes comuns.](references/pranchas/01.png)

### Como usar este material

Abra o comparador elétrico em `assets/revisao-alimentacoes.html`. Escolha Disjuntores e o código 6012. Alterne o fechamento, ative a grade e edite a quarta entrada. Compare o que muda com a figura acima. Os círculos vermelhos marcam conexões em ambos os estados.

Para continuar com outro agente, entregue o repositório. O ponto de entrada é `SKILL.md`. A versão em Markdown deste guia é editável. As pranchas usam os próprios vetores da cópia de referência.

### Percurso de leitura

- **02 a 06** • Pesquisa, catálogo, geometria, CSS e montagem do HTML.
- **07 a 10** • Bornes, alimentações, fusíveis e disjuntores.
- **11 a 14** • Válvulas, vácuo, motores, hidráulica e sensores.
- **15 e 16** • Exercício reproduzível, validação e entrega.

> A opção A é a direção visual escolhida para a continuação. O objetivo é deixar cada peça legível na folha inteira e permitir inspeção detalhada no comparador.

## Ler antes de redesenhar

Uma figura de catálogo responde a perguntas sobre a forma. Um diagrama funcional esclarece as conexões. O arquivo do projeto mostra o que precisa continuar funcionando. Mantenha essas três evidências separadas.

![A mesma família de máquina rotativa. A direção e o preenchimento do triângulo têm significado.](references/pranchas/02.png)

### Fazer a pesquisa por função

1. Localize o nome técnico e o código no catálogo. Procure a descrição em português e em inglês. Para uma OU pneumática, pesquise também `shuttle valve`. Para uma E, use `two-pressure valve`.
2. Consulte os símbolos de diagrama na IEC 60617 ou na família ISO 1219, conforme o domínio. Compare com um fabricante que mostre a configuração de polos ou vias pretendida. Registre modelo, página e o detalhe que orientou a decisão.
3. Observe o desenho em tamanho pequeno. Separe marca funcional, contorno, articulação, sinal de movimento e texto. Redesenhe por medidas. Preserve os sinais que identificam a função.

### Exemplo de decisão rastreável

A bomba hidráulica HBOMB e o motor HMOTO compartilham a carcaça circular. Na bomba, a ponta indica a saída de energia hidráulica. No motor, aponta para o interior. No motor pneumático PAR2, o triângulo fica vazio. A posição do eixo à direita é uma escolha de composição do RustSimu.

> Consulte references/fontes.md para os endereços, páginas e limites de uso. Uma escolha de traço da biblioteca não constitui certificação normativa.

## Obter o desenho atual

O lado Atual deve retratar a versão efetivamente usada pelo projeto. A paleta reúne desenhos de arquivo, desenhos montados pelo Rust e peças que mudam com a simulação. Descubra qual caminho a peça percorre antes de editar um arquivo com nome parecido.

![Contato 7000. A variante ativa do catálogo tem um pequeno trecho horizontal no topo.](references/pranchas/03.png)

### Rastrear a origem

No núcleo, procure `symbol_catalog()`, `SymbolCategory`, `svg_paths()` e os campos de `SymbolPin`. Está tudo em `crates/rustsimu-core/src/symbols/`; as definições estão em `catalog/`, um ficheiro por família. Para fluidos, confira também `pneu/palette.rs` e o gerador específico. Guarde o estado inicial, o ativo e os dados de conexão.

O utilitário `scripts/nucleo.py` consulta o checkout fornecido. Ele exporta o SVG inicial com a função temática do catálogo e procura o segundo estado em arquivo ou em comandos vetoriais. Para peças dinâmicas, registre a chave do gerador e os parâmetros da simulação que produzem cada desenho.

### O que registrar por peça

- Código, família, função, orientação e origem do desenho.
- Índice, nome inicial, tipo, posição de conexão e posição da legenda de cada borne.
- Estado inicial, ação, resultado visual, continuidade esperada e elementos imóveis.

> Se o projeto não tiver uma variante para determinada condição, identifique a lacuna. Na comparação histórica de temporizadores, o quadro ausente é informado explicitamente.

## Desenhar por coordenadas

A grade organiza o contato com o circuito. O corpo e os detalhes internos podem assumir valores fracionários. A precisão aparece quando as peças vizinhas compartilham eixos, distâncias e pontos de conexão.

![7000 NA. Em repouso há uma folga. Ao fechar, a lâmina cruza a barra horizontal e a ponta fica visível.](references/pranchas/04.png)

### Uma conta que evita deformações

Na malha nativa deste projeto, 8 px vetoriais equivalem a 1 unidade de folha. O passo principal é 48 px, a subdivisão é 24 px e o raio do borne é 4 px. Uma distância de 72 px equivale a 9 unidades. A saída de um termomagnético em 168 px fica a 21 unidades.

No 7000, desenhe a barra fixa de (0, 34) a (21, 34). A lâmina de 48 px gira em torno de (0, 72). Incline-a 20° para a esquerda em repouso e 20° para a direita ao acionar. A ponta fica em x = ±48 sen(20°) e y = 72 - 48 cos(20°).

No fechamento, a lâmina cruza a barra em x = 13,83 e avança cerca de 7 px acima dela. Preserve essa ponta. Se a lâmina ficar vertical, o contato parecerá um fio contínuo.

### Verificar o enquadramento

Use a união das extensões de todos os estados. Acrescente margem para os traços, os bornes e as legendas. Reutilize o mesmo `viewBox` e a mesma escala visual nos dois lados. Uma origem negativa é válida. Teste os extremos antes de decidir o corte.

> Os croquis antigos podem trocar a origem entre arquivos. Compare distâncias relativas ao mesmo borne. Em um novo par nativo mantenha também as coordenadas absolutas.

## Controlar o peso do traço

Escolha a espessura olhando a família completa. Um contorno pesado esconde pequenos intervalos. Uma ligação mecânica da mesma espessura do condutor pode ser confundida com uma ligação elétrica.

![5009. O tracejado liga as lâminas sem atravessar os cartuchos do seccionador.](references/pranchas/05.png)

### Perfis observados

- **Elétrica da proposta A** • Linha principal de 1,6 px. Vínculo mecânico em torno de 1,2 px. Corpo sem preenchimento e cantos suavizados. A linha de ação fica afastada dos dispositivos de proteção.
- **Fluidos** • Traço de 1 px nas peças editáveis. Triângulo vazio para ar e cheio para óleo. Adote o perfil de cada arquivo ao ampliar uma família antiga.
- **Terminais** • Círculo de raio 4, classe `qet-terminal` e preenchimento vermelho. Uma articulação interna pode usar outro círculo, sem essa classe.

### CSS que sobrevive à exportação

Organize o desenho em grupos para corpo, contatos, elementos móveis e conectores. Na prévia, use `currentColor` e variáveis de tema. Limite os seletores ao componente e à versão. No SVG autônomo, inclua estilo local e os atributos gráficos críticos nas formas que o leitor interpreta.

> Faça uma passagem monocromática. O sentido, a abertura do contato e o elo fundido precisam continuar identificáveis. A cor reforça a leitura.

## Montar o comparador

O HTML elétrico cabe em um arquivo. Uma seleção de seção, uma de peça e dois desenhos ocupam a área principal. As propriedades ficam recolhidas até a hora de verificar nomes. Esse é o modelo preferido para continuar.

![3012. A proposta mantém a leitura dos dois enrolamentos e os quatro bornes.](references/pranchas/06.png)

### De um seletor ao desenho

O seletor fornece o código. O grupo define o modo. O modo determina o estado. A função `draw` clona o SVG correspondente ao código, à versão e ao estado em um `template`. A camada HTML posiciona os nomes. O texto curto sob cada figura descreve uma diferença observável.

Os objetos `defaults`, `notes` e `alternateNotes` guardam nomes, legendas iniciais e legendas alternativas. Uma forma invariável pode omitir o atributo de estado. Evite uma forma genérica e uma específica concorrendo na mesma consulta.

### Adaptar o espaço

Dimensione cada peça pelo menor limite disponível entre largura, altura proporcional e ampliação máxima. Use propriedades CSS calculadas a partir do quadro vetorial. No modelo elétrico, as duas colunas se empilham quando o contêiner fica com 560 px ou menos. Os termomagnéticos ganham altura adicional.

> Teste o arquivo local sem rede. A persistência opcional do hospedeiro pode faltar. Seletores, estados e edição devem continuar operando em um navegador comum.

## Tratar cada borne como dado

O desenho determina onde o cabo chega. A propriedade determina o nome que o usuário vê. A ordem dos círculos em um SVG antigo pode diferir da ordem das propriedades do elemento.

![6004. No catálogo, o neutro ocupa a primeira coluna. A proteção precisa acompanhar as demais.](references/pranchas/07.png)

### Mapear pela posição

No 6004, os índices de entrada são 0 a 3 e os de saída 4 a 7. A primeira coluna corresponde aos índices 0 e 4. Um arquivo que alterna entrada e saída usa a ordem visual 0, 4, 1, 5, 2, 6, 3, 7. Identifique cada círculo pela posição e atribua o índice de catálogo em `data-pin`.

No novo SVG, escreva os círculos na ordem esperada pelo leitor. `data-pin` auxilia o HTML e a auditoria. Ele não reordena automaticamente as formas que o Rust percorre. Garanta que cada centro apareça uma única vez.

### Posicionar os nomes

Se o quadro começa em (x0, y0) e mede W por H, posicione a legenda em 100 (x - x0) / W e 100 (y - y0) / H por cento. Use a posição da legenda, não o centro do borne. No simulador, respeite `item.pins` e `label_pos`.

> Renomeie as duas pontas do neutro para N1 e N2. Confirme ambas as versões. Trocar o nome não deve trocar o polo protegido.

## Compor alimentações

As 21 peças de Alimentações mostram como unificar desenhos sem perder as diferenças funcionais. Trate a fonte, o enrolamento e o conjunto de conexão como famílias com proporções próprias.

![Propostas 3012 e 3017. Um par de círculos identifica cada conjunto de enrolamentos.](references/pranchas/08.png)

### Transformadores

O monofásico segue o trifásico por escolha expressa do usuário. Os dois círculos se sobrepõem sem ocultar a interseção. Os terminais permanecem separados. Compare a distância entre centros, a simetria do par e a folga dos condutores. Ambos os desenhos precisam continuar reconhecíveis quando reduzidos.

### Alimentações e proteção

Padronize as hastes e os centros de fase e neutro. No terra de proteção, deixe as barras decrescentes legíveis. No conjunto CC, a polaridade editável aparece uma única vez. Na fonte CA/CC, diferencie o lado da senoide do lado da corrente contínua.

### A tomada Schuko

A proposta 3020 tem três entradas superiores e três saídas correspondentes abaixo, na ordem L, PE, N. O desenho antigo tem três pontos. A vista frontal preserva os detalhes de terra e os dois alvéolos. As seis conexões representam uma decisão do comparador RustSimu.

> Para integrar a tomada, alinhe catálogo, propagação por pares, persistência e compatibilidade. O validador explicita a exceção da maquete. Ele não cria saídas no núcleo.

## Separar fase, neutro e manobra

Contar bornes não basta. Os códigos 5001 e 5002 têm quatro pontos de conexão. O primeiro representa fase e neutro. O segundo representa dois polos de fase. A geometria precisa comunicar essa diferença.

![Duas peças de quatro bornes. Na proposta 1P+N, apenas a fase contém cartucho.](references/pranchas/09.png)

### Fusíveis simples

Nos modelos 5001 e 5004, o neutro é contínuo. A fase protegida atravessa um cartucho estreito de 14 por 42 px. A vista de fusão interrompe o primeiro elo entre y = 40 e y = 56. Não apague os bornes e não interrompa o neutro. Em 5002, os dois cartuchos são intencionais.

### Fusíveis seccionadores

Nos códigos 5006 e 5009, a lâmina do neutro acompanha a manobra comum, sem cartucho. O traço de vínculo é mecânico. O contato fixo, a lâmina fechada e a linha de ligação precisam continuar distintos. A inclinação mantém a distância do pivô até a ponta.

### Diferença para a simulação

A revisão representa a fusão de uma fase. No recorte de código estudado, o solucionador agrupa os pares de 5001 e 5004 sob um único estado. Ao integrar, ensaie cada par em separado e observe o que aconteceu com o neutro.

> Essa decisão vale para as configurações aqui representadas. Não a generalize para todo sistema de proteção elétrica.

## Distinguir as proteções

A seção Disjuntores reúne as 15 peças da categoria do programa. O controle muda conforme a função. Fechar um disjuntor, disparar um relé e observar uma descarga são três situações diferentes.

![Relé 6007 em repouso e disparado. O indicador muda sem abrir o circuito de potência.](references/pranchas/10.png)

### Disjuntor-motor e termomagnético

Nos códigos 6000 a 6004, a proposta compacta separa a marca na lâmina do vínculo mecânico. A indicação de sobrecorrente fica sob a fase. O modelo 6004 corrige o lado do neutro. Nos termomagnéticos 6008 a 6012, o comando lateral move as lâminas. O degrau térmico e a indicação I> ocupam células diferentes. Em 6011 e 6012, o neutro tem manobra comum e nenhum disparador próprio.

### DR, relé e DPS

No DR 6005 ou 6006, o toroide envolve os condutores monitorados, incluindo o neutro. Não acrescente blocos de sobrecorrente só porque outra família os utiliza. No relé 6007, teste o indicador e os contatos auxiliares associados à TAG.

Nos DPS 6013 e 6014, há um borne de terra central. A vista de descarga destaca o caminho da primeira fase até o PE, seguindo o caso modelado no projeto. O controle não representa uma chave geral.

> A posição do PE é meia malha entre colunas. Um ajuste automático para o múltiplo de 48 mais próximo deslocaria esse borne.

## Construir válvulas com partes comuns

Use os desenhos 5/2 aceitos pelo usuário para calibrar a linguagem gráfica. Compare o par de arquivos, os caminhos internos e os pontos de conexão. Uma posição isolada não descreve a válvula inteira.

![Válvula 5/2 com solenoide e mola. Leia as passagens e o conjunto de acionamento.](references/pranchas/11.png)

### Casas e acionadores

Desenhe a casa de 48 px de altura com largura adequada às vias. As casas das 5/2 de referência medem 72 por 48 px. Verifique a grade de 24 px das passagens. Use setas para os caminhos e terminações em T para bloqueios. Na referência, a casa alinhada às conexões determina o estado.

No painel `actuators.svg`, compare mola, botão, solenoide, piloto, alavanca, rolete e trava. Ao mudar uma primitiva compartilhada, rastreie suas ocorrências nos demais arquivos e nos geradores. Recalcule o passo da mola para a extensão disponível.

### Ensaiar as funções

Na OU, verifique a seleção entre entradas. Na E, teste uma entrada por vez e depois as duas. No escape rápido, diferencie alimentação de descarga. Na reguladora com retenção, confirme passagem regulada e fluxo livre em sentidos opostos. Nos temporizadores, compare a condição inicial NF ou NA e a mudança após a pilotagem.

> O painel de atuadores é uma prancha gráfica. A presença de um acionador no painel não garante que ele esteja disponível na válvula configurável.

## Representar ar, vácuo e escape

O ejetor não é apenas um par de curvas. Uma linha identifica a alimentação, outra representa a tomada de vácuo e a terceira descarrega para a atmosfera. A posição e o sentido de cada indicação fazem parte do símbolo.

![PAV1 e PAV1S. O sinal de sucção indica a tomada que atende a ventosa simples.](references/pranchas/12.png)

### Definir as vias do gerador

No PAV1, a via 1 recebe ar comprimido, a via 2 fornece vácuo e a via 3 é o escape. O sinal de sucção é uma polilinha em forma de acento circunflexo largo. A tomada fica abaixo da garganta. Na referência, a via 3 termina em triângulo atmosférico. Há três funções e dois círculos de conexão.

### Escolher a ventosa correta

Para usar o vácuo externo, ligue a via 2 do PAV1 à via 1 da ventosa simples PAV1S. A ventosa 10507 tem ejetor incorporado. Na versão examinada, recebe alimentação pneumática em 1 e descarrega em 3. O comando elétrico sozinho não produz vácuo nessa versão.

### Provar o funcionamento

Observe o estado sem alimentação, com ar aplicado e após a retirada do ar. Verifique a compressão da ventosa, a retenção, a soltura e a resposta dos vacuostatos. Use as condições de ensaio atuais do repositório, inclusive para projetos antigos.

> Os estudos iniciais precedem a separação entre a ventosa simples e o conjunto integrado. Consulte os testes em crates/rustsimu-core/tests/fluidos/ antes de reproduzir um circuito histórico.

## Preservar eixo e movimento

A opção A indica o giro por fora da carcaça e deixa o eixo livre para o acoplamento. É especialmente útil em conjuntos nos quais outro elemento se liga ao motor pela direita.

![10509. O arco fica à esquerda e a marca interna identifica a posição angular.](references/pranchas/13.png)

### Motores

O motor reversível 10509 usa uma carcaça de raio 24 e marca em órbita de raio 9. Para sentido inverso, inverta o arco e a ponta juntos. Em repouso, retire a seta e preserve o ângulo alcançado. Ensaie Y1, Y2, nenhum comando e os dois simultâneos com alimentação de ar.

No PAR2 os arcos indicam rotação sem atribuir um sentido. No HMOTO a seta acompanha o fluxo de A para B ou de B para A. Compare o giro com uma via bloqueada e com retorno disponível. Pressão retida, por si só, não deve sustentar o movimento.

### Cilindros e conjuntos

Teste 0%, 50% e 100% do curso. Verifique se a mola penetra na haste, se o êmbolo encobre as paredes corretas e se a garra mantém a simetria. Use camadas consistentes e confira como o núcleo interpreta a ordem. Os bornes elétricos ficam independentes do curso.

> Nos conjuntos com eletroválvula, represente também as vias do fluido. Leia a lista real em symbols/pneu/atuadores.rs. A ordem lógica 1, 3, 5 pode diferir da ordem horizontal.

## Compor fluidos e sensores

A biblioteca de hidráulica e medição serve como exemplo de montagem por camadas. Peças diferentes aproveitam o mesmo contato, diafragma, corpo, ponteiro, mola ou porta. A cópia exportada reúne as partes necessárias em um SVG autônomo.

![Vacuostato NA 7576. O contato e a membrana mudam. Os quatro pontos permanecem fixos.](references/pranchas/14.png)

### Central hidráulica

Confira o reservatório aberto, a bomba, o separador do acumulador e os caminhos de alívio, retenção e regulagem. Um estado deve alterar apenas o conjunto funcional correspondente. No acumulador, o separador e o símbolo do gás se deslocam juntos.

### Separar medição de conexão

Manômetros recebem a leitura em uma camada de apresentação. No pressostato de ar PSW1 e no conversor PEW, separe a tomada de ar dos dois fios. No HPRES, a referência do projeto usa a tomada de óleo e um contato associado à TAG.

Nos vacuostatos NA 7576 e NF 7588, os três pontos elétricos ficam acima e a via de vácuo abaixo. Compare sem vácuo e com vácuo. O tipo do contato inverte a resposta. Verifique também a alimentação e a associação ao componente monitorado.

> No SVG de fluidos, o grupo Port_Names pode receber designações de vias. Identificadores elétricos e valores de processo são dados da peça ou da folha.

## Repetir a próxima seção

O exercício usa o contato auxiliar NA 7000. São dois bornes e duas posições. A simplicidade permite isolar a importação do desenho atual, a geometria da proposta, o vínculo das propriedades e a preservação das seções existentes.

![7000 acionado. A proposta mantém a lâmina inclinada e mostra a ponta acima da barra fixa.](references/pranchas/15.png)

### Trabalhar em uma cópia

1. Na raiz do pacote, abra `assets/exercicio-7000/secao.json`. Identifique o código, os nomes das vistas e o texto do controle. Compare os dois originais com os dois SVGs da proposta.
2. Execute o comando abaixo em uma pasta onde ainda não exista ensaio.html. O programa recusa sobrescrever o arquivo. Ele verifica o resultado antes de gravá-lo.

```bash
python3 scripts/adicionar.py assets/exercicio-7000/secao.json ensaio.html
```

3. Renomeie 13 e 14 e confira as duas colunas. Acione o contato e verifique se a lâmina cruza a barra apenas ao fechar. Troque de seção e volte ao 7000.
4. Para uma família real, extraia o catálogo atual, prepare os pares, descreva o manifesto e informe o comparador mais recente com `--base`. O manual de oficina contém os comandos completos.

> O exercício é descartável. O código 7000 permanece fora do HTML oficial desta entrega. O assistente de inclusão atende ao formato elétrico de dois estados.

## Entregar evidências

A revisão termina quando outro agente consegue reproduzir o resultado e identificar suas limitações. Separe as provas de leitura, aparência e comportamento. Uma não substitui a outra.

![O elo fundido e a manobra aberta produzem sinais visuais diferentes.](references/pranchas/16.png)

### Critérios de saída

- **Catálogo** • Códigos e estados completos. Cada posição de conexão corresponde ao índice correto. Alterações intencionais de contrato estão registradas.
- **Geometria** • Mesmo quadro, eixos preservados, símbolos reconhecíveis sem cor, setas e vínculos sem colisões. SVG independente com estilo local.
- **HTML** • Comparação responsiva, edição de nomes, retorno à seção anterior e funcionamento local. Sem legendas recortadas nem erros no console.
- **Núcleo** • Leitura pelo parser nativo e conferência dos terminais. Se a solicitação incluiu integração, testar continuidade, casos negativos, reabertura e exportação.

### Como registrar a entrega

Informe família, códigos, arquivos, decisão funcional, evidências e o que permanece apenas visual. Em caso de divergência, documente as duas interpretações e a fonte adotada. Diga quais testes efetivamente rodaram. Preserve o trabalho anterior e os arquivos do usuário.

### Onde continuar

Use `references/oficina.md` para operar as ferramentas, `references/decisoes.md` para reproduzir escolhas técnicas, `references/inventario.md` para localizar cada desenho e `references/fontes.md` para rever a pesquisa.

> Entregue a menor modificação que satisfaça o pedido, acompanhada das evidências que permitam ao próximo agente verificar o resultado.
