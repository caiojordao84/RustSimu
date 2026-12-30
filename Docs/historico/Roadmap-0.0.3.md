# Roadmap até à 0.0.3

> Guardado em 26/12/2026, quando a 0.0.3 saiu. O plano de hoje está no [ROADMAP](../ROADMAP.md). Os caminhos do código são os da data de cada ponto.

Documento interno e vivo, criado em 24/12/2026. Diz o que vem a seguir, por versão. O que já foi feito, e como, está no [Plano de reconstrução](Plano-Reconstrucao.md).

**Como usar:** uma ideia nova vai para a [Caixa de ideias](#caixa-de-ideias), no fim, mesmo que seja só uma frase ou um link. Quando for analisada, passa para uma versão ou fica com a razão por que não avança.

Marcas: `[ ]` por fazer, `[~]` em parte, `[x]` feito. Esforço: **P** pequeno, **M** médio, **G** grande.

## Resumo

| Versão | Tema | Estado |
|---|---|---|
| 0.0.3 | Desenho mais rápido, relatórios do projeto, fios numerados, cabos, catálogo de artigos, bibliotecas e editor de símbolos, legendas, vários projetos abertos, blocos prontos, abertura de `.ct` corrigida e a [higienização do projeto](../Plano-Higienizacao.md) | Em fecho desde 26/12/2026, com as [notas](../../CHANGELOG.md); por publicar |
| A seguinte | O RustSimu no navegador | Protótipo feito; por integrar |
| Sem versão | Nada por fazer nesta lista; ficam os pontos marcados "Fica para depois" | Por decidir |

## Regras para tudo o que está aqui

- Os relatórios calculam-se sempre a partir do esquema. Não se guarda uma cópia que possa ficar desatualizada.
- A lógica fica no `rustsimu-core`; o `rustsimu-app` só a mostra.
- O aspeto das páginas é nosso. Os vídeos servem para perceber a função, não para copiar o desenho, e a interface não menciona outros programas.
- Os textos novos entram nas quatro línguas.
- Mudar o formato do projeto obriga a abrir os ficheiros antigos sem perdas e a verificar `.toml`, `.json`, `.qet` e a exportação `.cad`.

## 0.0.3: Desenho mais rápido, relatórios, fios, cabos e artigos

### 1. Desenho mais rápido

- [x] **Intercalar a peça no fio (M)** (feito em 24/12/2026, `rustsimu_core::editing::splice`): largar uma peça sobre os fios corta-os e deixa-a em série, também com vários polos. Vale ao largar da biblioteca, ao arrastar uma peça solta e ao rodá-la; largada a um passo da grelha do fio (3 u), chega-se a ele. Não corta onde há uma derivação ou outro borne a meio, nem um barramento que toca só nos bornes de um lado. Com a numeração automática, o fio depois da peça recebe outro número, exceto num borne de passagem.
- [x] **Fechar o fio ao apagar a peça (M)** (feito em 24/12/2026, `splice::remove_items`): é automático, também ao recortar, e um Ctrl+Z traz a peça de volta. Vale para contactos, botões, proteções e bornes com um fio em linha de cada lado; os dois troços voltam a ser um só. No lugar de uma bobina, lâmpada ou motor o fio fica aberto, porque fechado era um curto-circuito. Também não fecha quando outra peça está em paralelo (o contacto de selo) nem quando os polos se juntam de um lado (o contactor da estrela). Os tubos de ar e óleo ficam abertos.
- [x] **Ligar bornes alinhados (M)** (feito em 24/12/2026, `align::links`, só na aplicação Slint): ao colocar ou arrastar uma peça, os bornes elétricos livres e virados um para o outro ligam-se sozinhos, até 60 u (dez módulos) de distância; a terra e o neutro com nome dos dois lados não têm limite. A prévia mostra os fios e, ao colocar, onde a peça vai cair. Uma peça colocada a um passo da grelha do sítio certo chega-se a ele. Não liga com um fio, um nó ou outra peça pelo meio, nem quando as peças ficam um polo ao lado (fases trocadas), nem duas alimentações entre si, nem tubos de ar e óleo. Mover várias peças juntas também não liga nada.

**Pronto quando:** se desenhar uma partida direta largando as peças sobre as três fases, sem traçar os fios um a um; cada gesto se desfizer com um só Ctrl+Z; e a opção "Autoconectar fios ao posicionar sobre terminais" desligar tudo isto.

### 2. Relatórios do projeto

Uma janela onde se escolhe que relatórios entram, com prévia (`Ficheiro › Relatórios do projeto...`). Saem no PDF e na impressão, junto com as folhas, e em Excel ou CSV. O código está em `rustsimu_core::export::project_reports`; a janela, em `rustsimu-app/src/reports.rs`.

- [x] **Base comum (M):** cada relatório é uma tabela, e a mesma tabela sai em páginas A4 (`page.rs`), em Excel (`xlsx.rs`) e em CSV.
- [x] **Capa (P):** título, entidade, autor, revisão, data e número de folhas.
- [x] **Índice das folhas (P):** número, nome e página de cada folha e relatório.
- [x] **Lista de peças resumida (P):** passada para a base comum. O texto comprido passa de linha em vez de ser cortado.
- [x] **Lista de peças por aparelho (P):** uma linha por TAG, com descrição, modelo, marca e onde está no esquema.
- [x] **Réguas de bornes (M):** uma tabela por régua, com o número de cada borne e o que liga de cada lado.
- [x] **Lista de ligações (M):** de que borne a que borne, e a cor do condutor. O número, a secção e o comprimento vieram na parte 4.
- [x] **CSV** também para as listas novas (P). Vários relatórios saem num `.zip`.
- [x] **Excel (P):** um ficheiro `.xlsx` com um relatório por folha, filtros nas colunas e o subtotal e o total em fórmulas. Aberto no GridCraft em 24/12/2026; falta no Excel e no LibreOffice.

Encontrado e corrigido aqui: o PDF com mais de uma folha saía em branco (`export::svgs_to_pdf`), e os fios de potência perdiam a cor da fase com partida estrela-triângulo ou inversão de sentido (`wires::compute_roles`).

**Pronto quando:** o PDF da `Projetos/Linha de estampagem LE01.toml` sair com todos os relatórios, os dados baterem certo com o esquema e a janela funcionar no computador, no tablet e no telemóvel.

### 3. Tabela de materiais dentro da folha

- [x] **Tabela colocada na folha (M)** (feito em 24/12/2026, `rustsimu_core::sheet::parts_table`): Inserir › Tabela de peças. Põe-se onde se quiser, move-se como as outras peças e atualiza-se sozinha. Nas propriedades escolhe-se o projeto inteiro ou só a folha, a altura das letras e as colunas; em automático, divide-se para caber na folha sem tapar o carimbo. O ficheiro (`tipo` 11) guarda só estas escolhas. Na tabela de uma folha, cada aparelho conta onde está a sua peça principal, para não aparecer em duas. No `.cad` passa a linhas e textos.

Por fazer, se fizer falta: uma lista que não caiba numa folha não continua na seguinte. Reduz-se a letra, ou usa-se a lista de peças dos relatórios.

**Pronto quando:** a tabela aparecer igual no ecrã, no PDF e na imagem exportada, e sobreviver a salvar e reabrir.

### 4. Fios numerados e cabos

Estava prevista para mais tarde; passou para aqui em 24/12/2026, porque a 0.0.3 ainda não foi publicada.

**Como se guardam os dados:**

- O **número** é do potencial e vale para todos os fios que se tocam, também noutra folha por uma referência. Fica no campo `tag` de cada troço, que já existia.
- A **secção** e o **comprimento** são do fio, de borne a borne ou até um nó: campos novos e opcionais, `section` (texto) e `length_cm` (centímetros inteiros). Um ficheiro antigo abre na mesma.
- O **cabo** é um objeto próprio na folha (`tipo` 12), como a tabela de peças. Guarda os dois pontos do traço, o nome, o tipo, o comprimento e a marcação dos condutores. Os condutores saem dos fios que ele cruza, sem guardar nada nos fios.

- [x] **Número, secção e comprimento do fio (M)** (feito em 24/12/2026, `rustsimu_core::project::numbering`): Editar › Numerar os fios dá um número a cada potencial, no projeto ou só numa folha, a todos ou só aos que faltam ou se repetem. Os fios ligados à alimentação podem ficar com o nome da linha (L1, N, PE, L+, L-), e os polos de um aparelho ficam com números seguidos. Com "Numerar os fios novos ao desenhar", os números acompanham o desenho: um fio novo recebe o do potencial a que se liga, dois potenciais que se juntam ficam com um só e um que se parte dá outro número ao lado de baixo. Dois nomes escritos à mão que se juntem não se apagam. O número escreve-se uma vez por fio, longe das derivações, e num barramento de longe em longe. Nas propriedades do fio mudam-se o número (de todo o potencial), a secção e o comprimento.
- [x] **Cabos (G)** (feito em 24/12/2026, `rustsimu_core::project::cables`): Inserir › Cabo. Um traço que atravessa os fios define o cabo, e cada fio cruzado passa a ser um condutor dele, da esquerda para a direita ou de cima para baixo. Marcam-se com números, com as cores de potência (HD 308) ou com as de comando (DIN 47100); o terra é sempre verde e amarelo. O nome (`-W1`…) é dado sozinho e fica do lado onde o traço começa; o tipo e o comprimento escrevem-se nas propriedades. Traços com o mesmo nome, mesmo noutra folha, são o mesmo cabo: os condutores continuam, e o tipo, o comprimento e a marcação são de todos. Na lista de peças, os cabos do mesmo tipo juntam-se numa linha em metros; sem nenhum comprimento, contam-se. A ponta do traço arrasta-se para apanhar mais um fio, e isso passou a valer também para as linhas e as outras formas. No `.cad` passa a linhas e textos.
- [x] **Relatórios de cabos (M)** (feito em 24/12/2026, `project_reports/cables.rs`): o resumo tem o tipo, os condutores, o comprimento e os aparelhos de um lado e do outro. O diagrama mostra, em cada cabo, de que borne a que borne vai cada condutor, com a cor, o número e a secção do fio; em Excel e CSV é uma tabela. O borne é o mais perto de cada lado, sem passar por outro cabo, para o terra de um motor ir à alimentação e não ao motor do lado.
- [x] **Completar a lista de ligações** com os dados novos (P) (feito em 24/12/2026): número do potencial, secção, comprimento e total. As duas colunas novas só aparecem se algum fio tiver esses dados. O comprimento fica vazio se faltar em algum dos fios do caminho, e a linha não entra no total.

Encontrado e corrigido aqui: os números dos fios só se viam no ecrã; agora saem também no PDF, no SVG, nas imagens e no DXF, e não se perdem no `.qet`. O `.cad` só leva o número, e o relatório de conversão avisa.

- [x] **Provar o `.qet` e o `.xlsx` nos programas deles (M)** (feito em 24/12/2026, `qet.rs` e `qet_drawing.rs`): abertos no QElectroTech 0.200.1 e no GridCraft. O `.qet` leva agora o desenho da folha, com as cores dos fios e dos textos, o tamanho certo das letras, os bornes de cada peça e as vias de ar e óleo, que antes não apareciam. O que o QElectroTech não conhece vai em dados que ele guarda, por isso um projeto gravado lá volta igual, e o que lá se mudar (etiqueta, valor, número do fio) conta. No `.xlsx`, os comprimentos já não levam a moeda e os cabeçalhos cabem nas colunas. `tests/qet_ida_e_volta_tests.rs` vigia isto com todas as peças da biblioteca.

**Pronto quando:** o PDF da `Projetos/Linha de estampagem LE01.toml` mostrar os números dos fios e um diagrama por cabo, e os dados sobreviverem a salvar e reabrir em `.toml`, `.json` e `.qet`.

### 4. Catálogo de artigos

Também estava previsto para mais tarde. As regras estão em `rustsimu_core::library::articles`; a janela, em `rustsimu-app/src/articles.rs` e `ui/articles.slint`.

**Como se guardam os dados:**

- O **catálogo** fica na pasta da aplicação (`catalogo/artigos.toml` e `catalogo/fotos/`) e serve a todos os projetos. Um ficheiro danificado é posto de lado e nunca substituído.
- A **peça** na folha guarda só o artigo que é (`article`, com `marca|referência`), campo novo e opcional. O artigo é do aparelho: todas as peças com a mesma TAG, ou todos os traços de um cabo.
- O **projeto** leva uma cópia dos dados na lista de peças, para se ver igual noutro computador e o preço poder ser só dele. As fotografias ficam apenas no catálogo.

- [x] **Artigos do utilizador (G)** (feito em 24/12/2026): Ficheiro › Catálogo de artigos. Referência, marca, descrição, preço, unidade, valor escrito na folha, ficha técnica e fotografia, com procura; o que se escreve guarda-se sozinho. "Trazer do projeto" junta ao catálogo os modelos já escritos na lista de peças; "Atualizar o projeto" traz os preços de volta. Um artigo sem peça, como uma calha, entra na lista como linha manual.
- [x] **Escolher o artigo na biblioteca (M)** (feito em 24/12/2026): os artigos aparecem no grupo "Os meus artigos" e em primeiro lugar na procura. A peça ou o cabo entram na folha com o valor, a marca, o modelo e o preço. Também se escolhe o artigo de uma peça já colocada, nas propriedades ou na lista de peças, com os da mesma peça em primeiro lugar.
- [x] **Fotografia (M)** (feito em 24/12/2026): juntada pelo utilizador e reduzida a 480 pontos. Sai na lista de peças em PDF e na impressão. Não distribuímos fotografias de fabricantes, por causa dos direitos de autor.
- [x] **QR code (P)** (feito em 24/12/2026, `project_reports/qr.rs`): com o endereço da ficha técnica, na lista de peças em PDF e na impressão; em Excel é uma ligação e em CSV o endereço. Lido de volta com o `zbarimg` a partir do PDF. Um endereço com mais de 321 caracteres não cabe, e mostra-se só o sítio.
- [x] **Levar o catálogo para outro aparelho (P)** (feito em 24/12/2026, `articles/transfer.rs`): "Exportar..." e "Importar...", na janela do catálogo. Sai num `.zip` com os artigos e as fotografias. Ao importar, os artigos novos entram e os que já existem ficam com o que lhes falta; um campo vazio nunca apaga um escrito. Se algum tiver dados diferentes, pergunta-se uma vez se ficam os de cá ou os do ficheiro. Importar o mesmo ficheiro outra vez não repete nada. O artigo é o mesmo pela marca e referência, sem ligar a maiúsculas nem a espaços; sem referência, pela descrição.
- [x] **Importar uma tabela de preços (M)** (feito em 24/12/2026, `spreadsheet.rs` e `articles/prices.rs`; a janela em `rustsimu-app/src/prices.rs`): "Importar tabela de preços...", na janela do catálogo, com um `.xlsx` ou `.csv` do fornecedor. As colunas reconhecem-se pelo cabeçalho, em português, espanhol, inglês e alemão, ou pelo que lá está, e podem trocar-se à mão. A prévia mostra o preço antigo e o novo. O preço muda; o resto só completa o que falta. Os artigos novos só entram se se marcar, até 5000 de uma vez; a procura limita o que entra. O artigo é o mesmo pela referência, mesmo sem traços nem espaços (`6ES7 214-1AG40` é `6ES72141AG40`), e pela marca, se a tabela a tiver (`Schneider` é `Schneider Electric`). Lido de volta um Excel gravado pelo GridCraft. O formato antigo `.xls` não se lê: pede-se para o guardar como `.xlsx`.

As colunas da fotografia, da unidade e da ficha técnica só aparecem se algum artigo as tiver.

## A seguir à 0.0.3: no navegador

Decidido em 26/12/2026: o RustSimu abre também numa página, para o experimentar sem instalar. É a mesma aplicação, compilada para WebAssembly.

- [x] Um protótipo, feito fora deste repositório, abre os exemplos, simula-os e exporta: 75 imagens/s num exemplo, cerca de 50 com 16 folhas a simular, e 9 MB para descarregar.
- [ ] Passar as mudanças dele para aqui: o disco em memória, o relógio, o WebGL e os diálogos de abrir e guardar.
- [ ] Guardar os projetos e as preferências entre visitas.
- [ ] Experimentar num telemóvel verdadeiro e noutros navegadores, e rever os atalhos que o navegador apanha (`Ctrl+N`, `Ctrl+W`, `Ctrl+T`, `Ctrl+Tab`).
- [ ] Publicar no GitHub Pages com cada versão (só nas tags `v*`), e pô-lo nos quatro README.

## Sem versão marcada

- [x] **Árvore de folhas (G)** (feito em 24/12/2026, `sheet_tree.rs`; no ecrã, `rustsimu-app/src/tree.rs` e `ui/sheets.slint`): o botão à esquerda dos separadores, Folha › Árvore de folhas, ou `F9`. Entra na 0.0.3.
    - Cada folha pode ter um local e uma função (Quadro › Comando). Dão-se em "Local e função...", no menu da folha, com os nomes do projeto e os mais comuns à escolha, só a essa folha ou também às seguintes do grupo. Estão ainda nas propriedades da folha.
    - As folhas do mesmo grupo ficam seguidas, para os números irem pela ordem da árvore. Uma folha nova entra no grupo da que lhe deu origem.
    - Uma folha arrastada fica no grupo onde se larga; com o dedo, segura-se meio segundo primeiro. Os títulos mudam de nome, trocam de ordem e desfazem-se pelo seu menu. Tudo se desfaz com Ctrl+Z.
    - Os relatórios do projeto que têm conteúdo aparecem ao fundo, e abrem-se com um toque.
    - O local e a função saem na legenda e no índice das folhas, só se estiverem preenchidos.
    - Guardam-se em `.toml`, `.json` e `.qet`, onde são a Localização e a Instalação da folha: conferido no QElectroTech, que os mostra e os mantém ao gravar. O `.cad` não os leva, e a exportação avisa.
- [x] **Blocos prontos (M)** (feito em 25/12/2026, `circuits.rs`; a janela em `rustsimu-app/src/circuits.rs` e `ui/circuits.slint`): Inserir › Blocos prontos, e o grupo com o mesmo nome na biblioteca de peças. Entra na 0.0.3.
    - **Sete com o programa** (`circuits/gallery.rs`): partida direta, inversão de marcha, estrela-triângulo, liga e desliga com selo, cilindro com válvula manual, ciclo automático de um cilindro e cilindro hidráulico com válvula 4/3. Simulam, e a verificação do projeto não lhes encontra nada.
    - **Os do utilizador:** Editar › Salvar como bloco, ou o botão direito na seleção. Têm nome, grupo e descrição, e levam os artigos das peças. Mudam-se, excluem-se, exportam-se e importam-se na janela.
    - **Ao colocar**, o desenho anda com o rato, dentro da moldura, e liga-se ao que está em linha. Tudo se desfaz num só passo, e `Enter` põe outro.
    - **As TAGs** ficam com números que o projeto ainda não tem, por famílias: `S0` e `S1` passam a `S2` e `S3`, e `1V1`, `1Y1` e `1S1` mudam juntas para o circuito 2. Podem mudar-se antes de colocar, tal como os valores e os tempos, ou ficar como estavam no bloco. Os números dos fios não vêm do outro projeto.
    - Uma eletroválvula continua ligada às bobinas dela, mesmo que a ligação fosse deduzida pela TAG.
    - O ficheiro é um projeto `.toml` de uma folha com uma tabela `[block]`: abre-se também como projeto, e qualquer projeto se importa como bloco (fica a primeira folha com peças).
    - Copiar e colar segue as mesmas regras das TAGs desde 26/12/2026 (`editing/tags.rs`).
    - Fica para depois: um bloco com várias folhas.
- [x] **Verificação do projeto (M)** (feito em 24/12/2026, `checks.rs`; a janela em `rustsimu-app/src/checks.rs`): Editar › Verificar o projeto, ou `F8`. Entra na 0.0.3.
    - **A corrigir:** curto-circuito na alimentação, pressão direta ao escape ou ao reservatório, ar e óleo no mesmo tubo, peças em curto, circuitos sem alimentação (elétrica, de ar, de óleo ou de vácuo; também um motor a que falta uma fase ou a terra), fios com uma ponta solta, contactos sem bobina nem relé, referências sem par.
    - **A confirmar:** bornes por ligar, peças sem ligações, números de borne repetidos, peças sobrepostas, peças sem TAG, bobinas sem contactos, solenoides sem comando.
    - Segue os circuitos de folha em folha, pelas referências, com os contactos como se estivessem todos fechados. Um circuito cortado dá um só aviso, e não um por peça.
    - As TAGs repetidas não dão aviso, por decisão nossa: são cuidado de quem desenha.
    - Afinada com os exemplos e com a linha LE01: sem avisos falsos. Ao apagar os 1032 fios e tubos da LE01, um de cada vez, só 12 fios passam sem aviso: são pontas de barras ou deixam outro caminho por contactos em paralelo. Os 103 tubos dão todos aviso.
    - Encontrou dois erros nos nossos exemplos, já corrigidos: na Partida Direta, o contacto do relé térmico tinha outra TAG e não parava o motor; na Prensa Eletro-hidráulica, o motor da bomba não tinha a terra ligada.
    - **Ar e óleo** (`checks/fluids.rs`): segue os tubos com as peças e as vias da simulação, com cada válvula em todas as posições. Sabe para que lado abre uma retenção, que o retorno de um cilindro não precisa de receber nada, e que a bomba tem de aspirar do reservatório. Um solenoide conta como comandado pela mesma regra da simulação (`sim::fluids::solenoid_on`), com as bobinas de todas as folhas.
    - Não diz se a pressão ou o caudal chegam para o trabalho: só se há caminho.
- [x] **Bibliotecas de símbolos em `.toml` (G)** (feito em 25/12/2026, `libraries.rs`; a janela em `rustsimu-app/src/symbols.rs` e `ui/symbols.slint`): Inserir › Bibliotecas de símbolos. Entra na 0.0.3.
    - O `.toml` é melhor do que o `.lib`: lê-se e corrige-se à mão, aceita acentos e campos novos, e deixa cada desenho num `.svg` normal. O `.lib` do CADe_SIMU é antigo, tem um número limitado de símbolos e só guarda traços. Não se importa: não temos nenhum ficheiro para experimentar.
    - Cada biblioteca é uma pasta com um `biblioteca.toml` (nome, descrição e, por símbolo, o grupo, a TAG, a peça e os bornes) e os desenhos em `.svg`. Podem mudar-se por fora, com outro programa: a aplicação dá por isso sozinha.
    - Um símbolo diz de que peça é o desenho, e simula, verifica-se e entra nas listas como ela. Sem peça, é só um desenho com bornes. Pode ter um segundo desenho, para quando está acionado.
    - Um `.svg` importado é posto na grelha e na posição certa, e os bornes são procurados nas pontas das linhas.
    - "Usar no projeto" troca de uma vez os símbolos do projeto inteiro pelos da biblioteca, com os fios presos. Nas propriedades de cada peça escolhe-se o símbolo só dela, ou volta-se ao do programa.
    - O projeto leva dentro os símbolos que usa, em `.toml`, `.json` e `.qet`, e abre igual num computador sem a biblioteca. Conferido no QElectroTech. O `.cad` sai com os desenhos do programa.
    - Uma biblioteca passa a outro computador ou aparelho num `.zip`; se já lá estiver com outros dados, pergunta o que fazer.
    - A IEC do programa aparece na lista com as 180 peças elétricas, e cada uma serve de ponto de partida para um símbolo novo. Os desenhos de ar e óleo ainda não se trocam.
- [x] **Editor de símbolos (G)** (feito em 25/12/2026, `libraries/editor.rs`; a janela em `rustsimu-app/src/symbol_editor.rs` e `ui/symbol-editor.slint`): Inserir › Editor de símbolos, "Editar o símbolo..." no menu de cada peça, ou a janela das bibliotecas. Entra na 0.0.3.
    - Linha, polilinha, retângulo, círculo, arco, texto e borne, na grelha das folhas, com passos de 8, 4, 2 ou 1. As linhas encaixam também nas pontas das outras e nos bornes.
    - Cada forma tem espessura, tracejado, preenchimento e vermelho de aviso. Roda-se, espelha-se, duplica-se, passa para a frente ou para trás e corrige-se puxando os pontos. Tudo se desfaz.
    - Dois desenhos por símbolo, em repouso e acionado, com o outro à vista por trás.
    - Um símbolo que simula uma peça já traz os bornes dela, até 9. Guarda-se na biblioteca do utilizador; de um símbolo do programa faz-se uma cópia.
    - Se o programa fechar de repente, o desenho por guardar volta na abertura seguinte.
    - Trabalha com o rato, o dedo e o teclado; dentro dele, `F1` mostra os seus atalhos.
    - **Guia ilustrado em PDF**, 8 páginas nas quatro línguas: Ajuda › Guia do editor de símbolos, ou o botão no painel do editor. É o programa que o faz, com as figuras desenhadas pelo próprio editor. Os de `Docs/Guia-Editor-de-Simbolos*.pdf` são os mesmos.
- [x] **Os nossos símbolos em bibliotecas** (25/12/2026): `simbolos/IEC` (180) e `simbolos/QET` (2693), cada uma com o seu `biblioteca.toml` e um `.svg` por desenho. Substituem `symbols_qet` e `symbols_qet_all`.
    - O programa lê os desenhos daí: não há caminhos de ficheiros no código. O formato é o das bibliotecas do utilizador.
    - Só havia quatro símbolos sem uso, versões antigas dos disjuntores 6003, 6004 e 6008 e da botoeira 8004.
    - As duas aparecem em **Inserir > Bibliotecas de símbolos**, e de qualquer símbolo se faz uma cópia para mudar (até 9 bornes).
- [x] **Fios encostados às peças** (25/12/2026): numa folha exportada ou impressa ficava uma falha de meia unidade entre cada fio e a peça, que no ecrã o ponto do borne tapava. Entra na 0.0.3.
    - Vale para as 180 peças elétricas, para as de ar e óleo e para os SVG, PDF, PNG e DXF. A regra está na leitura do desenho (`svg_symbol::join_terminals`), por isso serve também para os símbolos do utilizador.
    - Os triângulos das vias dos cilindros têm agora um traço até ao borne, e os escapes das válvulas e dos atuadores descem até ele.
    - Em "Mais símbolos" e nos projetos importados, os bornes que ficavam soltos ganham o traço até ao corpo (`svg_symbol::terminal_stubs`), se ele estiver perto.
- [x] **Legenda da folha (G)** (feito em 25/12/2026, `title_block.rs` e a pasta `title_block/`; no ecrã, `rustsimu-app/src/title_blocks.rs` e `ui/title-blocks.slint`): Folha › Legenda da folha, ou duplo clique na legenda. Entra na 0.0.3.
    - **Zoom:** tudo se mede em unidades da folha e multiplica-se pelo zoom, sem tamanho mínimo nem máximo. Cada texto ajusta-se à sua célula nas mesmas unidades: encolhe um pouco, parte-se em linhas e só no fim leva "…". Um só cálculo serve o ecrã, o SVG, o PDF, o PNG e o DXF. Vale também para os outros textos da folha.
    - O número é o verdadeiro ("2 / 16"), contado pelas folhas; só fica outro se alguém o escrever.
    - **Editor em tabela**, como uma folha de cálculo: linhas, colunas (em mm, em percentagem da largura ou do que sobra), células unidas, letra, alinhamentos, campos entre chavetas e logótipos. Escreve-se direto na célula, e tudo se desfaz. Trabalha com o rato, o dedo e o teclado; dentro dele, `F1` mostra os seus atalhos.
    - Quatro modelos do programa. Os do utilizador ficam na pasta da aplicação, em `.toml`, e servem todos os projetos; o projeto leva dentro os que usa.
    - Importa e exporta `.titleblock`: conferido no QElectroTech com 13 modelos.
    - Um campo inventado num modelo ("Cliente") aparece sozinho nas propriedades da folha para se preencher.
- [x] **Vários projetos abertos (G)** (feito em 25/12/2026, `rustsimu-app/src/open.rs` e `ui/projects.slint`): a linha de baixo passou a ser a dos projetos, e as folhas ficam na árvore. Entra na 0.0.3.
    - Cada projeto tem o seu histórico, a sua vista e a sua cópia de recuperação. Ao fechar, pergunta-se só pelos que têm alterações.
    - `Ctrl+Tab` e `Ctrl+Shift+Tab` mudam de projeto, `Ctrl+W` fecha o que está à vista. Copia-se de um e cola-se noutro.
    - Num telemóvel, estão no menu Projetos.
- [x] **Folha com a medida do papel** (25/12/2026): no ecrã a folha era 324 × 240 e no papel 330 × 233,3, e a moldura saía cortada em baixo. Agora são a mesma. Entra na 0.0.3.
- [x] **Retirar a interface em Iced** (25/12/2026): saíram `src/`, `vendor/iced_tiny_skia` e 120 dependências. Entra na 0.0.3; o código antigo está no histórico até `f282d3bf`.
    - Antes de a apagar, comparei as duas. O que só o Iced fazia passou para a aplicação: traçar três fases (com ou sem neutro) de uma vez, puxar a ponta de um fio já traçado, ver o fio a acompanhar o rato, mudar a largura dos painéis, `Esc` ou o botão direito largarem primeiro o fio a meio, pôr na grelha ao mover uma peça que estava fora dela, vincular um contacto solto a uma bobina que exista, ler a marca e o modelo ao abrir um `.qet` de fora, e avisar das peças que já não têm suporte.
    - Os testes passaram para `crates/rustsimu-core/tests` e `crates/rustsimu-app/tests/edicao.rs`. Os que só viam ecrãs do Iced (painéis, menus, janelas, ícones e temas) saíram com ele.
    - O aviso de TAG repetida não passou: não queremos avisos desses.

## Referências

### Vídeos de 24/12/2026

Vistos por imagens, uma a cada 3 segundos; não têm som.

**Listas, relatórios e resumos** (0:55)

| Momento | O que mostra | Onde está no roadmap |
|---|---|---|
| 0:00 | Capa do projeto | 0.0.3, relatórios |
| 0:03 | Índice das folhas, agrupado por local e função | 0.0.3, relatórios; árvore de folhas |
| 0:15 | Lista de peças por aparelho | 0.0.3, relatórios |
| 0:21 | Lista resumida com fotografia e QR code | 0.0.3, relatórios e catálogo de artigos |
| 0:27 | Lista de ligações com as cores | 0.0.3, relatórios e fios |
| 0:33 | Diagrama da régua, com lado externo e interno | 0.0.3, relatórios |
| 0:39 | Diagrama de cabo | 0.0.3, cabos |

**Lista de materiais** (2:07)

| Momento | O que mostra | Onde está no roadmap |
|---|---|---|
| 0:06 | Três derivações colocadas de uma vez nas fases | 0.0.3, desenho mais rápido |
| 0:18 | Motor pousado em linha: os fios aparecem sozinhos | 0.0.3, desenho mais rápido |
| 0:36 | Disjuntor, contactor e bornes intercalados nos fios | 0.0.3, desenho mais rápido |
| 1:18 | Cabo traçado sobre os fios | 0.0.3, cabos |
| 1:36 | Escolha do relatório, em página ou posto à mão | 0.0.3, relatórios e tabela |
| 1:51 | Tabela de materiais colocada na folha | 0.0.3, tabela |

## Caixa de ideias

Uma linha por ideia: data, o que é, link ou ficheiro, e o que interessa (com o minuto, se for vídeo).

| Data | Ideia | Link ou ficheiro | O que interessa |
|---|---|---|---|
| 25/12/2026 | **Modo de avarias** | [Plano de higienização](../Plano-Higienizacao.md#ideias) | O professor esconde uma avaria e o aluno procura-a na simulação, com multímetro e manómetro |
| 25/12/2026 | **Diagrama de tempos** | [Plano de higienização](../Plano-Higienizacao.md#ideias) | O que cada bobina, contacto e cilindro fez ao longo da simulação, no ecrã e no PDF |
| 25/12/2026 | **Peças dos `.ct` que faltam** | [Lista](../Pecas-CT-Em-Falta.md) | 78 dos 275 exemplos vêm completos; o lote A dá logo mais 48 |
| 26/12/2026 | **Primeira abertura no Android** | Visto no telefone | Depois de instalar, o ecrã fica cerca de 4 s preto enquanto os símbolos são copiados. Nas outras vezes abre em 2 s |
