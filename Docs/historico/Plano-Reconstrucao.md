# Plano de reconstrução do RustSimu

Documento vivo. Criado em 17/12/2026 a partir do diagnóstico do commit `5ccd9de8`.

## Objetivo

Simulador de circuitos de **comando e potência**, **(eletro)pneumática** e **(eletro)hidráulica**, com **lista de peças** gerada automaticamente numa folha à parte, onde o utilizador preenche modelo, marca e preço e obtém subtotais e total. Importação e exportação para outros programas mantêm-se. O resto sai.

## Diagnóstico

A verificação do projeto passa (`check`, `clippy`, `fmt` e todos os testes). Os problemas abaixo não são apanhados pela suíte atual.

### Grelha e ligações

| Problema | Evidência | Onde |
|---|---|---|
| Os fios não acompanham a peça arrastada, exceto o do borne na origem | Contator 3P movido de x=60 para x=90: o fio do 1.º borne seguiu, o do 2.º ficou em x=66 | `src/app.rs`, tratamento de `MoveItem` |
| Uma peça desalinhada nunca volta à grelha ao ser arrastada | Peça em (61, 62) arrastada com snap ativo terminou em (91, 62) | `src/canvas_view.rs`, `dragging_item` guarda o desvio |
| Símbolos QET com bornes fora da grelha | 3.061 dos 5.659 símbolos QET com bornes não caem na sub-grelha de 3 u | escala em `src/svg_symbol.rs` |
| Nativos com passo misto | 56 dos 256 têm bornes em meio módulo (3 u e não 6 u), por exemplo disjuntores 3P (altura 21) e contactos NA+NF (largura 9) | `src/symbols*.rs` |

### Travamentos

Não foi possível reproduzir nenhum `panic!`. Foram testados os 256 símbolos nativos (nas 8 orientações, na simulação e na exportação), os 9.297 do catálogo QET, as 28 classes FluidSIM, o desenho no canvas e ficheiros de projeto corrompidos de propósito. Não existe nenhum `panic!` explícito no código de produção, só 15 `unwrap`/`expect`.

Não foram testados: diálogos do sistema, impressão, a GPU e sequências longas de uso real. Falta um caso concreto do utilizador.

### Importação e exportação

Medido gravando e reabrindo três projetos, comparando quais bornes ficam ligados entre si.

| Formato | Resultado |
|---|---|
| `.cad` | 100% das ligações preservadas |
| `.qet` | 100% das ligações preservadas; perde alguns nós, e num dos projetos um fio e um aparelho |
| `.ct` (FluidSIM) | Inutilizável em circuitos elétricos: na Partida Direta, os 13 aparelhos desaparecem e ficam só os fios, sem aviso (exportação retirada na Fase 6) |

### Âmbito e estrutura

- **Hidráulica**: só há símbolos e quatro entradas no dicionário. Não existe simulação.
- **Pneumática**: tem motor próprio, com 28 classes FluidSIM na paleta.
- **Lista de peças**: não existe.
- **Catálogo**: 9.297 símbolos (76 MB), incluindo canalização, refrigeração, carros clássicos, pinball e guitarra. 3.573 não têm bornes.
- **Código duplicado**: o motor pneumático, a escala e o leitor PIC existem em `src/pneu/` e em `crates/ct-parser/`, já com diferenças entre si.
- **`app.rs`**: cerca de 6.900 linhas. As mensagens já são distribuídas por domínio (`update_file`, `update_edit`, ...), mas tudo vive no mesmo arquivo e na mesma struct.

## Fases

Cada fase termina com a verificação completa do `AGENTS.md` e os projetos de `Projetos/` a abrir e simular como antes.

### Fase 1: Corrigir o que estraga o trabalho do utilizador (concluída em 17/12/2026)
1. Fios acompanham todos os bornes da peça, com uma ou várias peças selecionadas.
2. Arrastar com snap ativo realinha a peça.
3. Registo de erros em ficheiro e cópia de recuperação, para que um travamento não perca trabalho e deixe rasto.
4. Exportar para `.ct` avisa antes de gravar o que não consegue representar.

Encontrado e corrigido durante a fase:

- "Salvar Tudo" dizia que gravava e não gravava.
- Depois de uma abertura falhada, `Ctrl+S` gravava o projeto anterior por cima do ficheiro que não abriu.
- `Ctrl+Z` depois de mudar de folha substituía a folha atual pelo conteúdo da outra. O histórico passa a ser limpo ao mudar de folha.
- "Alinhar à Grade" reduzia um cabo isolado a um ponto.

Por fazer, a decidir:

- Novo, Abrir, Fechar projeto e Sair não perguntam se se quer salvar as alterações.
- Rodar ou espelhar uma peça deixa os cabos para trás.
- Os cabos que acompanham uma peça ficam na diagonal; falta refazer o traçado ortogonal.
- Histórico de desfazer próprio para cada folha.

Testes em `tests/edicao_segura_tests.rs`. Registo de falhas e cópias de recuperação ficam em `~/.local/state/rustsimu` (Linux), `%LOCALAPPDATA%\RustSimu` (Windows) ou `~/Library/Application Support/RustSimu` (macOS).

### Fase 2: Cortar (concluída em 17/12/2026)
1. Saíram lógica digital, Ladder, GRAFCET, CLP, Arduino, S7 e as tabelas `PC_SIMU`: simulação, símbolos, painéis, botões e testes.
2. O catálogo QET passou de 9.297 para 2.762 peças (76 MB para 22 MB). Fora da família nativa, todas têm bornes. O critério está em `scripts/podar_catalogo.py`; na dúvida sobre um fabricante, a peça ficou.
3. O motor pneumático, o contrato, a escala e o leitor PIC vivem só em `crates/ct-parser`; ficou a versão da aplicação, que era a mais completa.
4. As 63 peças retiradas abrem como um bloco simples, com os bornes no mesmo sítio, e são gravadas tal como estavam (`src/symbols_retired.rs`). Um símbolo que já não exista no catálogo aparece como caixa tracejada. Ao abrir, o programa avisa quantas há.

Variadores e arrancadores suaves ficaram, por serem circuito de potência.

Encontrado e corrigido durante a fase:

- Ao gravar em `.qet`, qualquer peça da biblioteca sem equivalente nativo (por exemplo as válvulas FluidSIM) perdia a identidade e deixava de funcionar ao reabrir.
- O mesmo projeto podia gravar `.qet` com as peças em ordem diferente de cada vez.
- 27 peças (os 16 detetores e os 11 atuadores nativos) apareciam sem a caixa do corpo, porque o comando `RECT` não era reconhecido.
- A suíte de testes regravava os ficheiros de `Projetos/` sempre que corria. Agora usa uma pasta temporária.

Limites conhecidos:

- Os cabos ligados a um símbolo que saiu do catálogo ficam desenhados, mas já não estão presos a ele, porque os seus bornes deixaram de ser conhecidos.
- Continuam no catálogo 388 símbolos elétricos de instalação residencial, por decidir.

Testes em `tests/pecas_retiradas_tests.rs`. Comparação antes e depois nos projetos de `Projetos/`: ligações, simulação (acionando cada peça) e desenho exportado iguais.

### Fase 3: Núcleo e grelha (concluída em 17/12/2026)
1. Regra: bornes em múltiplos de 6 u e, quando o espaçamento do símbolo não o permite, de 3 u. As 29 peças nativas em meio módulo estão declaradas no teste; a sua geometria vem do CADe_SIMU original e não pode mudar, senão os `.cad` deixam de abrir ligados.
2. Os símbolos da biblioteca são ajustados ao serem lidos (`src/grid_fit.rs`): procura-se a escala mais próxima da original que ponha todos os bornes na grelha e, se não houver, estica-se o desenho o mínimo necessário. 1.384 das 2.762 peças estavam fora da grelha; agora são zero.
3. Os projetos antigos são religados ao abrir (`src/grid_migration.rs`), uma só vez. A marca `pin_grid_version` fica gravada em `.json`, `.toml` e `.qet`.
4. Os cabos e os nós agarram-se ao borne mais próximo, mesmo que esteja fora da grelha. As linhas de 3 u passam a ver-se quando há espaço no ecrã, porque é de 3 em 3 que as peças encaixam.
5. `app.rs` passou de 6.753 para cerca de 1.440 linhas. Cada domínio tem o seu ficheiro em `src/app/`.

Encontrado e corrigido durante a fase:

- Abrir um `.qet` feito no RustSimu e gravá-lo por cima encolhia o esquema cinco vezes.
- Gravar em `.qet` um projeto com peças da biblioteca tinha o mesmo efeito ao reabrir.
- 20 peças pneumáticas e elétricas da biblioteca eram desenhadas com uns bornes e simuladas com outros, por isso nunca ligavam.
- 8 peças (Endress+Hauser, Pilz PNOZ X3, relé RM35TM) não tinham desenho, porque o SVG estava corrompido.
- Os símbolos de um só borne apareciam 2,4 vezes maiores do que os restantes.
- A barra de estado indicava "snap ativo" consoante a grelha estivesse visível, e não consoante o encaixe.

Limites conhecidos:

- Cerca de 80 peças complexas (conectores D-Sub, módulos Siemens, SEW e outros) ficam com o desenho ligeiramente esticado, entre 1 e 8 u.
- Ao religar um projeto antigo, o cabo pode chegar ao borne ligeiramente na diagonal. (Corrigido em 25/12/2026.)
- Os ficheiros `.qet` já gravados com o esquema encolhido não são recuperados.
- O estado das janelas (exportar, imprimir, propriedades da folha e do projeto, textos) continua todo em `CadeSimuApp`. Fica para a Fase 7, que refaz essas janelas.

Testes em `tests/grelha_tests.rs`, que percorre o catálogo inteiro.

### Fase 4: Pneumática e hidráulica (concluída em 17/12/2026)
1. O motor pneumático passou a motor de fluidos (`MotorFluidos`), com ar e óleo em circuitos separados. O cálculo do óleo está em `crates/fluidos/src/oleo.rs`. Um tubo que junte os dois meios fica sem pressão e é assinalado com a cor de erro.
2. 16 peças hidráulicas em `src/pneu/hidraulica.rs`: reservatório, bomba, limitadora de pressão, válvulas 4/2 (solenoide e alavanca) e 4/3 (centro fechado e centro em circulação), retenção, reguladora de caudal com e sem retenção, cilindros de duplo e simples efeito, motor, manómetro, pressostato e acumulador. Estão na biblioteca, em Hidráulica > Com simulação.
3. Ligação elétrica pela TAG, também entre folhas. O painel de propriedades tem campos para os solenoides das válvulas, os fins de curso dos cilindros e o motor elétrico da bomba. Com os campos vazios, a ligação deduz-se do nome (`1V1` ↔ `1Y1`, `1A1` ↔ `1S1`/`1S2`). O contacto de um pressostato é qualquer contacto auxiliar com a mesma TAG.
4. Dois projetos de exemplo: `Projetos/Ciclo Eletropneumático.json` e `Projetos/Prensa Eletro-hidráulica.json` (duas folhas). Os testes abrem-nos e correm o ciclo completo.

Encontrado e corrigido durante a fase:

- As vias das válvulas pneumáticas tinham os nomes trocados, e a via de comando era tratada como escape.
- As válvulas comandadas por pressão nunca comutavam.
- A unidade de conservação não entregava ar à saída, o escape rápido não deixava passar, os temporizadores usavam a saída como sinal e a reguladora com retenção bloqueava o regresso.
- O pressostato pneumático não atuava nenhum contacto elétrico.
- As bobinas, os botões e os contactos da paleta FluidSIM eram colocados como desenhos, sem simulação.

Acrescentado depois do teste do utilizador:

- **Velocidade do ar:** um curso sem regulação demora cerca de 1 s (antes 0,28 s, o que fazia o ciclo contínuo parecer um curto). A reguladora `PVS4` tem abertura de 1 a 100 % e só regula num sentido. Sem saída de ar, o cilindro não anda.
- **Válvulas 5/3** elétricas, com centro fechado, em escape ou sob pressão.
- **Folhas:** mudar de folha já não para a simulação, e um botão premido recalcula todas as folhas. `Ctrl+PgUp/PgDn` e o menu de folhas usam o mesmo caminho dos separadores; antes nada faziam num `.json` e num `.qet` trocavam o desenho sem trocar a folha ativa.
- **Óleo:** várias bombas somam caudal no mesmo ramo, cada uma com a sua limitadora. Um ramo fechado conserva a pressão. Há acumulador de gás (`HACUM`, volume e pré-carga).
- **Símbolos hidráulicos do QElectroTech:** 38 dos 72 simulam (`src/pneu/qet_hidraulico.rs`). Não se animam; mostram a leitura ao lado da TAG.

Limites conhecidos:

- O óleo é calculado passo a passo em regime permanente: não há golpes de aríete nem fugas.
- O troço de uma bomba parada perde logo a pressão; para a manter é preciso uma retenção.
- Ficam só como desenho 34 símbolos hidráulicos do QElectroTech: as caixas de posição soltas, as duas carcaças de servoválvula, o cilindro telescópico e o conjunto de haste dupla. O painel de propriedades avisa.
- Não há válvulas de ar 3/2 normalmente abertas.
- O formato `.ct` não recebe as peças de óleo nem as 5/3 com centro em escape ou sob pressão. Ao exportar, a aplicação avisa quais ficam de fora.

Testes em `crates/rustsimu-core/tests/fluidos/` e `crates/fluidos/tests/calculo/oleo.rs`.

### Fase 5: Lista de peças (concluída em 17/12/2026)
1. Separador "Lista de peças" no fim das folhas. Ocupa o lugar do desenho e é gerado de todas as folhas (`src/parts.rs`, `src/ui/parts_list.rs`).
2. Um aparelho por TAG: bobina, contactos principais e auxiliares com a mesma TAG contam uma vez, e o nome vem da peça principal. Não entram fios, tubos, ligações, textos, figuras, alimentações nem as caixas de posição soltas do QElectroTech.
3. Aparelhos do mesmo tipo e com o mesmo valor ficam numa linha com a quantidade. Colunas: TAG, descrição, quantidade, modelo, marca, preço unitário e subtotal, com o total no fim.
4. Modelo, marca e preço guardam-se por tipo e valor de peça. Acrescentar uma peça igual junta-a à linha que já tem os dados; mudar o valor separa-a. A caixa da primeira coluna põe uma linha fora do total e da impressão.
5. Preços em cêntimos inteiros. Lê `12`, `12,5`, `1.234,56` e `1 234,56 €`; o que não se percebe fica assinalado e não soma. Moeda configurável (`€` por omissão). Linhas manuais para cabo, calha e bornes.
6. Exportar em CSV (`;` e vírgula decimal). A impressão e o PDF do projeto juntam a lista no fim, com uma opção para a tirar.
7. Grava-se em `.json`, `.toml` e `.qet` (numa propriedade do projeto, que o QElectroTech ignora) e na cópia de recuperação. Sem nada preenchido, os ficheiros ficam como estavam.

Limites conhecidos:

- Para ter duas linhas da mesma peça com modelos diferentes é preciso dar-lhes valores diferentes.
- Peças desenhadas várias vezes com TAGs diferentes contam várias vezes (por exemplo, três símbolos de reservatório `-T1`, `-T2` e `-T3`). Com a mesma TAG contam uma vez.
- As edições da lista não entram no desfazer.
- O `.qet` não leva o modelo e a marca nos campos próprios dos elementos do QElectroTech; fica para a Fase 6.

Testes em `tests/lista_pecas_tests.rs`.

### Fase 6: Importação e exportação (concluída em 17/12/2026)
1. `tests/conversao_tests.rs` grava todos os projetos de `Projetos/` noutro formato, reabre-os e compara que bornes estão ligados a que bornes, folha a folha.
   - `.json`, `.toml` e `.qet`: as mesmas peças e as mesmas ligações em todos os projetos.
   - `.cad`: perde só as peças pneumáticas e hidráulicas, que o CADe_SIMU não tem, e são exatamente as que o relatório anuncia. As ligações entre as outras peças ficam iguais. Essas peças deixam de ser escritas no `.cad`, em vez de irem com um tipo que o programa original não conhece. O tipo 20000 sem símbolo, que o próprio CADe_SIMU usa, continua a passar.
2. `.ct`: sem ficheiros do FluidSIM nem o programa para confirmar, a exportação não tinha verificação possível e perdia quase tudo (posições erradas, válvulas genéricas, todas as peças elétricas). Ficou só a importação. Gravar com extensão `.ct` dá um erro claro, e o formato saiu da lista de exportação.
3. Relatório de conversão (`src/conversion.rs`) ao abrir `.cad`, `.ct` e `.qet` de outros programas, e ao exportar para `.cad`. Uma janela mostra as peças convertidas e prontas a simular, as que ficam só como desenho, as que ficam de fora (objetos FluidSIM que não se importam, ligações QET para elementos que não existem) e outras perdas (folhas a mais, lista de peças). A barra de estado leva o resumo. Antes de exportar para `.cad`, a janela de exportação já avisa do que vai ficar de fora.
4. Marca e modelo da lista de peças vão para os campos `manufacturer` e `manufacturer_reference` dos elementos do `.qet`, que o QElectroTech mostra. Ao abrir um `.qet` de outro programa sem lista do RustSimu, a lista começa com o que esses campos tiverem.

Limites conhecidos:

- A importação `.ct` continua testada só com ficheiros reais que não estão no repositório (o teste salta quando não os encontra).
- O relatório não aparece ao abrir `.json`, `.toml` nem `.qet` gravados pelo RustSimu; as peças retiradas continuam a ser avisadas na barra de estado.
- Imagens, SVG, DXF e PDF não têm relatório: levam o desenho como está.

### Fase 7: Interface e atalhos (testada pelo utilizador em 18/12/2026; os pedidos que saíram do teste estão nas Fases 8 a 10)
1. **Desenho.** Maquetes feitas e aprovadas em 18/12/2026: edição em tema claro, simulação em tema escuro e tabela de atalhos.
2. **Barra superior.** Os menus passaram a Ficheiro, Editar, Inserir, Folha, Simular, Ver e Ajuda. À direita ficam o nome do ficheiro e um ponto laranja quando há alterações por guardar. A barra de ferramentas tem cerca de dez ações: desfazer e refazer; Selecionar, Fio, Texto e Peça; rodar, espelhar e apagar; zoom e ajustar; e o botão laranja Simular. As variantes do fio (fase, neutro, terra, CC, trifásico, nó) só aparecem com a ferramenta Fio ativa. A segunda barra de categorias foi retirada.
3. **Biblioteca única à esquerda.**
   - Procura com o atalho `/`.
   - Separadores Elétrico, Pneumática e Hidráulica.
   - Pastilhas com as peças já usadas no projeto.
   - Grupos que se abrem um de cada vez.
   - Um clique prepara a peça e o clique seguinte na folha coloca-a. Os símbolos do QElectroTech aparecem na procura a partir de duas letras.
   - O botão "Inserir no Esquema" e a pré-visualização foram retirados.
4. **Folhas e propriedades.** Os separadores das folhas estão em baixo, com "Lista de peças" e "+". O painel de propriedades só aparece com algo selecionado. Tem marca, modelo e preço, que são os mesmos campos da lista de peças e valem para todas as peças iguais. A segunda aba passou a "Contactos e ligações".
5. **Simulação.**
   - O painel esquerdo passa a ter Comandos (botões para premir e interruptores), Proteções (fusível bom ou fundido, térmico armado ou disparado) e Estado (motores, sinalizadores, bobinas, cilindros).
   - A barra de estado fica laranja.
   - Durante a simulação, a barra de ferramentas mostra "Edição bloqueada", Pausa, Passo e Parar.
6. **Barra de estado.** Mostra o que a ferramenta em uso espera, as coordenadas, a grelha e o zoom.
7. **Menu de contexto no botão direito.**
   - Numa peça: editar TAG e valor, rodar, espelhar, copiar, cortar, duplicar, contactos e apagar.
   - No vazio: colar, selecionar tudo, ajustar à folha, propriedades da folha.
8. **Tema.** Paleta nova, mais sóbria, com um único acento laranja para a simulação.
9. **Renderização por software** (feito em 18/12/2026). Afetava mesmo quem não tem GPU: são dois defeitos do `iced_tiny_skia` 0.13.0, que o Iced usa sem GPU.
   - O recorte das telas ficava encostado ao canto da janela. Por isso a folha aparecia cortada, o texto saía por cima dos painéis e os menus ficavam meio desenhados.
   - As linhas horizontais e verticais eram descartadas. Por isso os fios, a moldura e a grelha não apareciam.
   - Corrigido numa cópia em `vendor/iced_tiny_skia`, ligada pelo `[patch.crates-io]`. Ao atualizar o Iced, ver se ainda é precisa.

Atalhos (a lista completa está no programa, em `F1`):

| Ação | Antes | Agora |
|---|---|---|
| Simular / parar, pausa, um passo | só botões | `F5`, `F6`, `F7` |
| Fio | só botão | `W` |
| Procurar e inserir peça | só rato | `/` |
| Repetir a última peça | `A` | `Enter` |
| Rodar / ao contrário | `R` / `Shift+R` | igual |
| Espelhar horizontal / vertical | `M` / `F` | `H` / `V` |
| Mover a seleção | não existia | setas; com `Shift`, 5 passos |
| Apagar | `Delete` | `Delete` ou `Backspace` |
| Ajustar à folha | `Ctrl+9` | `F` ou `Ctrl+9` |
| Deslocar a folha | botão do meio ou direito | botão do meio ou `Espaço` + arrastar; `Shift` + roda na horizontal |
| Botão direito | cancela ou desloca | menu de contexto; cancela se houver uma ação em curso |
| Duplo clique | só editava texto | numa peça, põe o cursor na TAG |
| `Ctrl` + clique / `Ctrl` + arrastar | não existia | juntar ou tirar da seleção / arrastar uma cópia |
| Formas `L`, `B`, `O`; apagar folha | atalhos | só pelo menu |

Limites conhecidos:

- O `Alt` para largar o encaixe na grelha durante um arrasto não está feito (feito na Fase 8).
- O `Backspace` não desfaz o último canto de um fio: o fio continua a desenhar-se troço a troço (feito na Fase 8).
- Só se viu a interface a correr no tema escuro e sem GPU (Xvfb). O tema claro só está coberto pelos testes.

### Fase 8: Fios e manipulação das peças (feita em 18/12/2026; cores no painel de propriedades a pedido do utilizador)
Pedidos 1, 2, 9 e 10 do teste da Fase 7.

1. **Cores dos condutores, à escolha do utilizador** (`src/wires.rs`, `src/ui/wire_colors.rs`).
   - **No painel de propriedades** (pedido do utilizador em 18/12/2026): com um fio selecionado, o cabeçalho diz que fio é (por exemplo "Fio N"). Há duas filas só de amostras, sem nomes de cores: "Todos os fios N" muda a cor desse condutor em todo o lado, e "Só este fio" dá uma cor só aos fios selecionados. "Voltar à cor do condutor" desfaz a cor própria.
   - Em Ver › Cores dos condutores… ficam todos os condutores de uma vez, com o código hexadecimal e "Repor as cores iniciais".
   - O sinalizador luminoso também passou a ter só as amostras, sem os nomes das cores.
   - As cores são uma preferência do programa (`preferencias.json` na pasta de estado), não do projeto: valem para todos os ficheiros.
   - Um fio pode ter uma cor só dele (Cor no menu de contexto), que se sobrepõe à do condutor.
   - Cores de partida (decididas pelo utilizador em 18/12/2026):

     | Condutor | Cor |
     |---|---|
     | L1 | castanho `#8B5A2B` |
     | L2 | preto `#262B31` |
     | L3 | cinzento `#808890` |
     | N | azul-claro `#2B95D6` |
     | PE | tracejado verde `#2E9E44` e amarelo `#F2C900` |
     | CC+ | vermelho `#C62828` (proposta minha, para confirmar) |
     | CC− | azul-escuro `#1E4FA3` (proposta minha, para confirmar) |

   - **De onde vem a linha de cada fio.** O programa segue a rede a partir das alimentações (L1, L2, L3, N, PE, +, −). Passa pelos contactos, bornes, fusíveis e disjuntores (1-2, 3-4, 13-14, 95-96, L1-T1), mas não pelas cargas (bobinas, motores, lâmpadas). Assim o fio depois de um contactor continua a ser L1, e o que sai de A2 de uma bobina não herda a fase. Os fios de neutro, terra e CC desenhados com essas ferramentas têm a cor do tipo mesmo sem alimentação. Um fio de fase solto fica com a cor da tinta.
   - **Leitura em qualquer tema.** Quando o contraste com a folha fica abaixo de 3:1, o fio ganha um contorno: claro (`#CBD5E1`) no tema escuro, escuro no claro. Visto a correr: no tema escuro, L1, L2 e CC− ganham contorno; no claro nenhuma cor de partida precisa.
   - **Na simulação:** o fio mantém a cor. Com tensão fica mais grosso e com brilho; sem tensão fica esbatido; num curto-circuito fica vermelho de perigo. Esta escolha foi assumida por mim e é para confirmar no teste.
   - Comando CA e comando CC não têm cor própria: um fio de comando é da linha que o alimenta.
2. **Fios só a 90°.** Ao desenhar, o traço faz o canto sozinho. Os fios diagonais dos ficheiros abertos, e os que ficam tortos depois de mover ou rodar peças, partem-se em dois troços com um canto. O canto escolhido evita cair em cima de outro fio ou borne, porque isso criaria uma ligação que não existia.
3. **Esticar e encolher um fio já colocado.** Com o fio selecionado, as pontas arrastam-se ao longo da direção do fio; o fio vizinho e o nó que estavam nessa ponta acompanham. Arrastar o fio pelo meio desloca-o só na perpendicular.
4. **Gestos do fio** (`src/app/wiring.rs`), como no quadro de atalhos aprovado:
   - clique num borne ou no vazio começa o fio;
   - cada clique no vazio faz um canto;
   - clique noutro borne ou num fio termina e liga; a meio de um fio põe o nó sozinho;
   - `Backspace` desfaz o último canto;
   - `Esc` ou o botão direito largam o fio em curso, e um segundo `Esc` volta a Selecionar.
5. **Rodar e espelhar pelo centro** (`src/transform.rs`).
   - Uma peça roda e espelha à volta do centro do desenho; várias rodam à volta do centro do conjunto.
   - Os bornes ficam na grelha e quatro rotações devolvem a peça exatamente ao sítio.
   - Os fios ligados seguem os bornes e voltam a ficar a 90°.
   - O espelho vertical passou a ser um espelho; antes era meia volta.
   - Sem nada selecionado, roda ou espelha a peça que está para ser colocada.
6. **Grelha.** `Alt` ao arrastar uma peça larga o encaixe.
7. **Defeito de renderização corrigido.** Selecionar o motor (ou qualquer mudança em textos da folha, por acaso) fazia o programa cair sem GPU. O texto das telas tem limites infinitos e estragava o cálculo da zona a redesenhar. Ficou corrigido na cópia de `vendor/iced_tiny_skia` (terceira correção no `README.md` dela).

Testes novos: `tests/fase8_tests.rs` e testes de unidade em `src/wires.rs` e `src/transform.rs`. Testes antigos que fixavam o comportamento anterior (cores fixas por tipo, rotação pelo canto, espelho vertical como meia volta, fio que ficava diagonal ao mover uma peça) passaram a descrever o novo.

Limites conhecidos:

- Visto a correr (Xvfb, sem GPU): cores nos dois temas, contorno, terra tracejada, simulação, desenho de fio com canto, rotação e espelho do motor com os fios a seguir, desfazer, janela das cores. Não visto a correr: arrastar a ponta e o meio de um fio, `Alt` no arrasto e o botão direito a largar o fio. Esses estão cobertos só pelos testes.
- Um fio que liga duas alimentações diferentes (por exemplo L1 e L2 por engano) fica sem linha e com a cor da tinta.
- Ao rodar uma peça, o canto novo dos fios ligados é escolhido pela regra simples (direção dominante, desde que não caia noutro fio). Em montagens apertadas pode passar por cima de outra peça; continua correto eletricamente, mas pode precisar de arrumação à mão.
- Arrastar o meio de um fio desloca só esse fio; os vizinhos acompanham pelas pontas, com um canto quando ficam tortos.

### Fase 9: Biblioteca e símbolos (feita em 18/12/2026; por testar pelo utilizador)
Pedidos 4, 6, 7 e 8.

1. **A nossa peça é a soberana** (`src/sovereign.rs`).
   - Ao abrir um `.qet`, um elemento do QElectroTech com peça nossa equivalente passa a ser a nossa, no mesmo sítio. A correspondência tem de ser exata (pelo caminho ou pelo nome do ficheiro do elemento, por exemplo `push-button.elmt` → botão NA 8000, `coil.elmt` → bobina 9000). Uma inferência aproximada não chega para trocar.
   - Cada borne liga-se ao borne com o mesmo nome (13 com 13, A1 com A1). Numa peça de dois bornes sem nomes, liga pela ordem. Sem correspondência segura, a peça fica como estava, para não pôr um fio no borne errado. Os fios seguem os bornes e voltam a ficar a 90°.
   - Ao gravar de volta no mesmo `.qet`, o ficheiro continua com o elemento deles, no sítio onde estava, e com os condutores que tinha: os cantos novos não entram como condutores soltos.
   - FluidSIM: a bobina, os botões, os seletores, os contactos, a lâmpada e a sirene já entravam como as nossas peças ao importar `.ct` e ao colocar da paleta. Agora também se convertem nos projetos antigos que os guardaram como peças externas. Assim exportam para `.cad`.
   - A conversão corre em qualquer ficheiro aberto (`.json`, `.toml`, `.qet`, `.cad`, `.ct`). Os projetos de `Projetos/` são todos nossos e não mudam.
2. **Biblioteca sem duplicados.**
   - A bobina, o botão e o seletor do FluidSIM saíram da aba Pneumática: são as nossas peças do separador Elétrico.
   - Na procura, os elementos do QElectroTech com peça nossa equivalente não aparecem; aparece a nossa.
   - A Pneumática e a Hidráulica arrumam-se por função: Ar comprimido, Bombas e reservatório, Válvulas direcionais (as eletroválvulas incluídas), Outras válvulas, Cilindros e motores, Sensores e medição.
   - Os cilindros nativos 10500 a 10509 ficam no seu grupo: têm a eletroválvula embutida (bornes Y1+, Y1−) e simulam-se pelo lado elétrico, por isso não são o mesmo que os cilindros do FluidSIM.
3. **Revisão dos símbolos.**
   - Folha de prova com as 241 peças da biblioteca, desenhadas pelo mesmo caminho da exportação, em `Docs/folha-de-prova/`. Regenera-se com `RUSTSIMU_PROVA=<pasta> cargo test --test fase9_tests folha_de_prova -- --ignored`.
   - Corrigido: os fusíveis seccionadores 1P, 1P+N, 2P e 3P+N (5005, 5006, 5007, 5009) desenhavam-se como um interruptor ou um contactor, sem o fusível. Este era o "porta-fusíveis com símbolo de contactor". Agora levam o fusível na lâmina, como o 3P (5008).
   - Corrigido: o guardamotor 3P+N (6012) não tinha os elementos de disparo; leva-os como o 1P e o 1P+N.
   - Corrigido: as válvulas 5/3 com centro em escape e centro sob pressão (PVWE5E, PVWE5P) não se desenhavam (apareciam como um quadrado com "?").
   - Um teste desenha todas as peças da biblioteca e falha se alguma ficar sem desenho; foi confirmado que apanha o defeito das válvulas 5/3.
   - A miniatura da biblioteca passou a usar o mesmo desenho da folha. Antes, 16 botões e seletores iam buscar um ficheiro gerado à parte, que podia ser diferente.
4. **Pré-visualização grande.** Ao passar o rato por uma peça da biblioteca (nativa, de fluidos ou do QElectroTech na procura) aparece ao lado um cartão branco de 240 × 240 px com cantos arredondados e a peça a preto, igual nos dois temas, por cima de tudo e sem receber cliques. As miniaturas pequenas das peças de fluidos passaram a existir e a ler-se no tema escuro.

5. **Skill de símbolos** (`.claude/skills/simbolos-rustsimu/`, pedida a 18/12/2026). Serve para corrigir, adaptar e criar símbolos no nosso padrão.
   - **Referências:** as normas (IEC 60617, ISO 1219-1) e as folhas do Indutorial, em `Docs/refs-skill/`. Servem só para ver e conferir. Ficam fora do repositório, porque a licença do Indutorial não deixa republicar os ficheiros e as normas são pagas.
   - **Ferramentas:** um script para procurar e recortar uma referência, outro para registar um desenho novo no catálogo, e os passos para cada caminho de desenho: SVG, comandos ou kit dos fluidos.
   - **As válvulas seguem outro caminho:** são geradas em código com o kit de desenho, porque o carretel se move na simulação.
   - **Teste novo** (`tests/simbolos_padrao_tests.rs`): os bornes de cada SVG têm de estar onde a peça os tem, cada peça tem o seu próprio desenho, e os bornes ficam na grelha. Todos os SVG das peças estão no padrão; nenhuma peça usa já um ficheiro do QElectroTech.
   - **Já feitos com a skill:**
     - disjuntor termomagnético 3P e 4P (6003, 6004), que se desenhavam como guardamotor: agora têm a cruz no contacto e o comando tracejado;
     - bobina de solenoide (9003), que aparecia esticada: refeita com o padrão da bobina do contactor.
     - os 12 desenhos que apareciam esticados: guardamotores 2P e 3P (6008, 6009, agora com "I>" e elemento térmico), relé térmico 3P (6007), botões NA e NF (8000, 8001), fins de curso (8012, 8013), contactos do relé térmico (8016, 8017) e emergências (8030, 8033, 8034; as duas últimas não tinham estado acionado).
     - disjuntores como no CADe_SIMU (comparação com `crates/rustsimu-core/tests/fixtures/projetos/CADe_S1_disjuntores-teste.cad`): o "disjuntor termomagnético" do CADe_SIMU (guardamotores 6008–6012) com punho, térmico e magnético por polo; o "disjuntor" (6000–6004) com o quadrado cheio na lâmina; diferenciais (6005, 6006) com toroide; limitadores de sobretensão (6013, 6014). A etiqueta das peças com punho passa para a esquerda do punho.
     - corrigido no leitor: os SVG feitos com a skill eram tratados como símbolos externos e normalizados; um disjuntor 1P encolhia.
     - disjuntores 6000, 6003 e 6004 encurtados para a altura padrão de 96 px (a dos contactos, botões e contactores, e a do CADe_SIMU). Os projetos guardados religam os cabos ao abrir (grelha versão 2); o arranque direto de exemplo foi ajustado.
     - skill refeita à volta da grelha: medidas padrão (unidade, módulo, alturas, zonas dos números e da etiqueta), tabela de famílias CADe_SIMU ↔ catálogo, kit `scripts/desenho.py` com os modelos aprovados e passos para mudar pinos com migração.
     - relé térmico e contactos auxiliares (6007, 8016–8019) como no CADe_SIMU: degrau térmico em cada polo e bloco à esquerda; contactos com o "Π" do rearme, tracejado e degrau térmico. O duplo e o comutador passaram a ter desenho próprio.
     - etiqueta das peças com comando à esquerda (botões, emergências, relé térmico, guardamotores, diferenciais) alinhada pela direita, a acabar antes do comando, em todas as saídas (folha, SVG/PNG, DXF).
     - nomes trocados entre as duas famílias: 6000–6004 (quadrado na lâmina) são guardamotores e 6008–6012 (punho, térmico e magnético) são disjuntores termomagnéticos. As entradas acima usam os nomes antigos. Tipos, bornes e simulação não mudaram.

Limites conhecidos:

- Exportar para `.qet` um projeto feito no RustSimu grava as nossas peças com o nosso desenho (o QElectroTech abre-as e mostra as ligações). Não passam a ser os elementos da coleção do QElectroTech, porque o programa não traz as definições `.elmt` dessa coleção. Só um ficheiro que veio do QElectroTech volta com os elementos deles.
- Não há nenhum `.qet` de outro programa em `Projetos/`: a conversão está testada com um ficheiro mínimo nos testes. Falta experimentar com um projeto real do QElectroTech.
- Na folha de prova há desenhos que merecem um olhar teu: a bomba de vácuo (PAV1) e o estrangulamento com retenção (PVS4) têm arcos soltos; alguns textos de valores sobrepõem-se ao desenho (inversores).
- Se rodares uma peça convertida e gravares de volta no mesmo `.qet`, o elemento original pode ficar um pouco deslocado (o desvio guardado é o da orientação inicial).

### Fase 10: Tubos e válvulas (feita em 18/12/2026; por testar pelo utilizador)
Pedidos 3 e 5.

1. **Ferramenta Tubo**, separada do Fio, com ar e óleo. O tubo segue as mesmas regras do fio: só a 90°, cantos e junções.
2. **Cor pela pressão.** O motor já calcula a pressão de cada nó em kPa; hoje o tubo só mostra "com pressão", "escape" ou "sem pressão".
   - A cor passa a ser uma escala contínua, com a leitura em bar ao passar o rato.
   - O vácuo tem cor própria.
   - Um tubo ligado a peças de ar e de óleo ao mesmo tempo continua a cor de erro.

   Com isto vê-se logo se a pressão está certa e se o vácuo vai para o tubo certo.
3. **Válvula configurável.** É o trabalho mais delicado da fase: são muitas as combinações de corpos, pilotagens, acionamentos, retornos e inversões. Segue o modelo da janela "Configure Way Valve" do FluidSIM (capturas enviadas pelo utilizador em 18/12/2026). A biblioteca fica só com as formas mais comuns (3/2, 5/2, 5/3); depois de colocada, a válvula configura-se no painel de propriedades:
   - **Corpo:**
     - de 2 a 8 vias (as de 6 e 8 são raras, mas o modelo aceita-as);
     - até 4 posições, cada uma escolhida de uma lista de casas: fechada, passagem direta, cruzada, escape…;
     - a posição inicial;
     - se a válvula é reversível.
   - **Acionamento de cada lado**, esquerdo e direito, independentes:
     - retorno por mola;
     - pilotada, com ou sem alimentação externa;
     - mola pneumática, com ou sem alimentação externa;
     - manual: botão, cogumelo, alavanca, pedal…;
     - mecânico: apalpador, rolete, rolete escamoteável…;
     - pneumático ou elétrico: solenoide, piloto, solenoide com piloto.
   - **Sinal dominante**, quando os dois lados atuam ao mesmo tempo: esquerdo ou direito.
   - **Caudal nominal**, em l/min.
   - **Espelhar** na horizontal e na vertical, a partir do centro, como as outras peças.
   - **Descrição**, gerada a partir do resto e editável (por exemplo "Válvula 5/2 solenoide").

   O desenho e a simulação saem desta descrição. O motor passa a ter uma válvula genérica, guiada pela tabela de ligações de cada posição, em vez de uma classe por modelo. As válvulas atuais tornam-se predefinições; cada uma fica com um teste que confirma que a versão genérica se comporta como a antiga. A hidráulica usa o mesmo modelo, com os centros próprios das válvulas 4/3.

**O que foi feito**

- **Ferramenta Tubo.** Botão "Tubo" (tecla P), separado do Fio. Tem a escolha Ar, Óleo ou Nó e segue as regras de 90° do fio.
  - O tubo de óleo desenha-se castanho na edição.
  - Os tubos não entram na numeração automática dos fios.
- **Cor pela pressão.** A escala é contínua do claro ao escuro, até 10 bar no ar e 250 bar no óleo, e o escape tem cor própria.
  - O vácuo pinta-se a violeta. O motor marca os nós ligados a uma bomba de vácuo e sem saída para a atmosfera.
  - Ao passar o rato por um tubo, em simulação, aparece a leitura: "6,0 bar", "Vácuo", "Escape, 0 bar".
  - Um tubo de óleo ligado a peças de ar, ou o contrário, sai na cor de erro.
  - A exportação SVG/PNG usa as mesmas cores.
- **Válvula configurável** (`src/pneu/valvula.rs`). A configuração inteira guarda-se como um código de texto na peça (`VALV:…`). Por isso grava e lê em `.json`, `.toml` e `.qet` sem mudar o formato dos projetos.
  - O desenho gera-se a partir do código, com os bornes na grelha e fixos em todas as posições do carretel.
  - Os pilotos têm os nomes da ISO 5599 (14, 12, 10). As alimentações externas são 84/82 e as molas pneumáticas 81/83.
  - Na simulação, o motor usa uma válvula genérica guiada pela tabela de ligações de cada posição. Há um quarto estado do carretel para as válvulas de 4 posições. A hidráulica usa o mesmo modelo.
  - **Acionamentos que mexem o carretel:**
    - solenoide, pelos vínculos ou pela TAG, como as outras eletroválvulas;
    - piloto, pela pressão na via de piloto;
    - servopilotada, que só comuta com ar na alimentação;
    - manual, com clique em simulação: momentâneo se o outro lado tem mola, e a alavanca com retenção fica;
    - mecânico, pelo came do cilindro com a mesma TAG.
  - Dominante e molas decidem a posição. Com os dois lados ativos e sem dominante, a válvula fica onde está.
  - A biblioteca tem as predefinições 3/2, 5/2, 5/3, 4/2 e 4/3 em "Válvulas direcionais".
  - O painel de propriedades configura o resto:
    - meio, vias, posições, a casa de cada posição e a inicial;
    - reversível;
    - os acionamentos de cada lado;
    - o sinal dominante e o caudal;
    - espelhar;
    - a descrição gerada, que se pode editar.
  - Cada mudança no painel pode ser desfeita.
  - Um teste confirma que cada predefinição liga as mesmas vias que a válvula antiga em cada posição, incluindo os centros fechado, em escape, sob pressão e em circulação.
- **Skill.** A `simbolos-rustsimu` ganhou `references/fluidos.md`, com:
  - o formato do código;
  - a grelha da válvula;
  - os nomes dos pilotos;
  - o mapa posição → estado do motor;
  - as regras dos tubos.

Limites conhecidos:

- O caudal nominal e a marca "reversível" guardam-se e desenham-se, mas ainda não mudam a simulação.
- A alimentação externa da mola pneumática só se desenha. A da servopilotada (84/82) conta.
- As válvulas antigas, uma classe por modelo, continuam na biblioteca, porque são elas que a importação de `.ct` e os projetos antigos usam. Falta decidir se saem da biblioteca, ficando só as configuráveis.
- O painel foi visto a funcionar na aplicação, mas os cliques nos controlos só foram testados por código (a mensagem que cada um envia).

### Fase 11: Android (em curso desde 21/12/2026; decidida em 20/12/2026)
Levar o RustSimu para tablets e telemóveis Android, aproveitando o código Rust que já existe.

**Sem iPhone nem iPad** (decidido pelo utilizador em 23/12/2026): os sistemas ficam os que já temos, Windows, Linux, macOS e Android. O macOS do computador já foi testado e funciona.

**Porque não o Iced.** O Iced, versão 0.13, não tem suporte oficial para Android nem iOS; só há exemplos da comunidade.

**Escolha: Slint, com a licença GPLv3** (decidido em 21/12/2026), a confirmar com um protótipo. Se o protótipo falhar, a alternativa é Flutter com `flutter_rust_bridge` sobre o mesmo núcleo.
- **A favor:**
  - tudo continua em Rust, com as mesmas regras do `AGENTS.md`, os mesmos testes e o mesmo CI;
  - suporta Android (e iOS, que ficou fora do plano);
  - a mesma interface pode, mais tarde, substituir a do computador e dispensar o Iced;
  - o Slint pode usar-se com a licença GPLv3; por isso o RustSimu passou a ser GPL-3.0-or-later (ficheiro `LICENSE`, 21/12/2026), e os pacotes levam o texto da licença.
- **Riscos:**
  - o Slint não tem uma área de desenho livre como o canvas do Iced. Na aplicação, a folha é desenhada como imagem (SVG pelo `resvg`, noutra thread); no computador isso não chega, ver a Fase 12.
- **Opções postas de lado:**
  - Tauri 2: a interface seria refeita em HTML, e o próprio projeto disse que o telemóvel não era a prioridade;
  - Kotlin e Swift nativos com UniFFI: dariam duas interfaces para escrever e manter.

**Ferramentas já instaladas** (20/12/2026): o plugin `slint@slint` do Claude Code, com a documentação, a pré-visualização de ficheiros `.slint` e uma skill de referência, e o `slint-lsp` 1.19.1.

**Ponto de partida.** O código tem cerca de 76 mil linhas:
- cerca de 45 mil não dependem do Iced: `sim/`, `pneu/`, `ct/`, `crates/ct-parser`, `model.rs`, `io.rs`, `qet.rs`, `export.rs`, `symbols*.rs`, `svg_symbol.rs` e `parts.rs`;
- cerca de 24 mil são interface Iced, a refazer: `canvas_view.rs`, `ui/`, `app/` e `theme.rs`.

**Passos:**
1. **Separar o núcleo** numa biblioteca sem Iced (`rustsimu-core`), membro do workspace. **Feito em 21/12/2026:** `crates/rustsimu-core` tem tudo menos `app/`, `ui/`, `canvas_view.rs`, `theme.rs`, `icons.rs`, `layout.rs`, `app_icon.rs` e `wire_ink.rs` (as cores dos fios para o Iced, que saíram de `wires.rs`). O `item_bounds` passou do canvas para `transform.rs`. O núcleo não depende de `iced` nem de `rfd`; `paths.rs` e `recovery.rs` ficaram nele e ainda precisam da versão para telemóvel. É preciso em qualquer opção e não muda nada no programa de computador. Três peças precisam de uma alternativa no telemóvel:
   - as janelas de abrir e guardar ficheiros (`rfd`);
   - as pastas do sistema (`paths.rs`);
   - o bloqueio de ficheiros da recuperação (`File::try_lock`, em `recovery.rs`).
2. **Protótipo Slint**, de uma a duas semanas: abrir um `.json`, ver a folha, ampliar com dois dedos, simular e carregar num botão. Em Android.
   **Feito no computador em 21/12/2026** (`crates/rustsimu-app`, layout do mockup "Simulação Ativa" do tablet, em `Docs/mockups/`):
   - a folha é exportada pelo núcleo para SVG e desenhada com o `resvg`/`tiny-skia` só na parte visível, à resolução do ecrã; em release, no computador, exportar e desenhar leva 3 a 9 ms por imagem de 1488 × 2474 píxeis, com projetos até 250 peças (`--example tempo_de_desenho`); em depuração chega a 250 ms;
   - a nova opção `ExportOptions::simulation` do núcleo mostra os fios com tensão, os contactos e aparelhos acionados e as avarias;
   - zoom com dois dedos (`ScaleRotateGestureHandler`) ou com a roda, arrastar com um dedo, premir comandos na folha ou no painel;
   - a lista de comandos e proteções e a leitura do estado passaram para `sim::commands`, partilhada com o painel do computador.
   **APK compilado em 21/12/2026** com `packaging/android/build-apk.sh` (arm64, Android 8 ou mais recente, 23 MB, assinado com uma chave de testes). Leva `symbols_qet/`, copiado para a área privada da aplicação no primeiro arranque.
   **Testado num tablet Android 16 (1440 × 2200) em 21/12/2026:** arranca em 2,5 s na primeira vez e em 0,9 s depois; arrastar, tocar num botão da folha e simular funcionam; cada imagem da partida direta levou 25 a 76 ms (três leituras, com a bateria a 1 %), acima dos 40 ms de um passo em alguns casos.
   **Atraso nos gestos:** o utilizador achou o arrastar e o zoom muito lentos no tablet e no telefone. A folha era redesenhada na thread da interface a cada movimento (20 a 22 imagens por segundo no tablet). Agora o gesto só move e estica as imagens que já existem, o desenho corre noutra thread (`worker.rs`) e os textos ficam guardados já interpretados: num passo da simulação, interpretar a folha passou de 58 para 7 ms (44 peças) e de 108 para 9 ms (250 peças), e desenhá-la leva 22 a 30 ms, tudo fora da interface.
   O utilizador confirmou que ficou fluido: no tablet, o arrastar passou para 69 a 113 imagens por segundo.
   **Abrir projetos:** o menu "Projetos" abre ficheiros do aparelho com o seletor do Android (`RustSimuActivity.java`, `picker.rs`), guarda uma cópia na área privada e lista os já abertos. Projetos com várias folhas têm separadores e simulam todas as folhas juntas. No computador, `cargo run -p rustsimu-app -- pasta/` mostra os projetos dessa pasta.
   **Layout de telemóvel:** no mesmo APK; decide a largura da janela, não o aparelho. Abaixo de 600 px, os comandos ficam por baixo da folha durante a simulação; abaixo de 500 px de altura (telemóvel deitado), as barras de cima juntam-se numa. Em ecrãs pequenos a vista ajusta-se ao desenho, e o botão de ajustar alterna com a folha inteira. Para experimentar no computador: `RUSTSIMU_JANELA=390x844`. O utilizador confirmou-o no telefone em 21/12/2026: reage bem e os botões estão no tamanho certo.
   **Edição, peças, lista e comandos de todas as folhas** (21/12/2026), testados no tablet; no tamanho de telemóvel, só no computador:
   - **Comandos do projeto inteiro ao simular**, agrupados por folha, sem mudar a folha à vista. Caso de aceitação confirmado no tablet: na "Prensa Eletro-hidráulica", com a folha "Hidráulica" à vista, ligar o -Q1, premir o -S1 e o -S2 leva o cilindro a 100 %.
   - **Edição:** Selecionar (um toque seleciona; arrastar o que está selecionado move-o com os fios), Fio e Tubo (arrastar de borne a borne ou tocar num e noutro, com escolha do tipo), Texto, desfazer e refazer (50 passos, em todas as folhas), rodar, espelhar, apagar, nova folha.
   - **Peças:** a biblioteca por domínio e grupo, as peças usadas e a procura, também nos símbolos do QElectroTech.
   - **Lista:** modelo, marca, preço, linhas manuais, moeda, total e exportação em CSV.
   - **Gravação:** em `.json` ou `.toml`; um `.cad` ou `.qet` passa para um `.toml` novo, o formato base, para não perder nada. Trocar de projeto com alterações por salvar pergunta primeiro. No Android há uma cópia de recuperação a cada 3 s e "Salvar no aparelho…" põe um `.toml` na pasta que o utilizador escolher. A exportação para PNG, PDF e os outros formatos chegou na Fase 12.
   - **Folha escura e tema claro:** segue o tema do aparelho até o utilizador o trocar no menu "Projetos". As cores da folha são convertidas em `sheet.rs`.
   - A lógica da edição e da biblioteca saiu da interface Iced para `rustsimu_core::editing` e `rustsimu_core::library`: os dois programas usam as mesmas regras.

   **Primeiros testes do utilizador** (21/12/2026), o que mudou:
   - **Formato base `.toml`**, também por omissão no programa do computador. Um `.json` aberto continua a ser gravado em `.json`.
   - **Propriedades:** dois toques, o dedo parado meio segundo ou o lápis abrem o painel do elemento. No tablet deitado fica à direita; na vertical, sobre a biblioteca; no telefone, no lugar da folha. Fecha no X ou ao tocar na folha. Edita nome, função, valor, bornes e numerações normalizadas, temporizadores, sensores, atuadores, fontes de ar, válvulas configuráveis, lâmpadas, fios, textos e os dados da lista de peças. Um segundo separador mostra os contactos e as ligações, com "Ir". As regras estão em `rustsimu_core::editing::properties`, usadas pelos dois programas.
   - **Cores dos condutores** ligadas por omissão, iguais às do computador (`WireInk` em `export.rs`). Desligam-se no menu "Projetos" da aplicação e em "Ver" no computador (preferência `plain_wires`).
   - **Exemplos:** os tubos da prensa passaram a tubos de óleo e o segundo motor de "Exemplo Desconexão" a M2. `tests/exemplos_tests.rs` não deixa repetir TAGs nos exemplos; fica de fora "Ligação três motores", com três relés térmicos F7 para um só contacto.

   **Línguas:** a aplicação usa o mesmo catálogo do computador (pt-BR, pt-PT, es, en). Na primeira abertura, os dois seguem a língua do sistema (inglês se não for nenhuma das quatro); a escolhida no menu fica guardada. `crates/rustsimu-app/tests/traducao.rs` falha se um texto ficar fora do catálogo.

   **Falta (depois):** apagar e mudar o nome de projetos e folhas; selecionar várias peças.

   **TAGs repetidas entre folhas:** decidido em 21/12/2026 que são cuidado de quem desenha. O programa não avisa nem corrige, até os testadores o pedirem.
3. **Decidir** entre Slint e Flutter com base no protótipo. **Decidido: Slint** (o protótipo correu bem no tablet e no telefone).
4. **Primeira versão para tablet.** O telemóvel também edita, com o mesmo programa e os ecrãs dos mockups.

**Requisitos das lojas** (vêm do conhecimento de 2025 e não foram verificados; confirmar antes de criar as contas):
- Android: conta Google Play, 25 USD pagos uma vez.
  - As contas pessoais novas fazem um teste fechado com 12 pessoas durante 14 dias antes de publicar.
  - A Google anunciou que, a partir de 2026, o Brasil é um dos primeiros países onde um APK instalado fora da Play Store tem de vir de um programador verificado.

### Fase 12: O computador em Slint (planeada em 23/12/2026)
Uma só interface, em Slint, para Windows, Linux, macOS e Android. **Web, iPhone e iPad ficam de fora.**

**O Iced fica até o Slint fazer tudo o que ele faz.** Durante a passagem, o Iced só recebe correções, nada novo, e a release continua a sair dele até à troca.

**Uma só aplicação.** `crates/rustsimu-app` (antes `rustsimu-mobile`) passa a ser a aplicação de todos os sistemas. Tem três disposições, escolhidas pelo tamanho da janela e pela entrada: telefone, tablet e computador. A do computador junta a barra de menus, os atalhos de teclado, o rato (passar por cima, botão direito, roda para ampliar, retângulo para selecionar) e as janelas de diálogo. Os diálogos de ficheiros continuam com o `rfd`.

**Desenho da folha, a partir do certo.** O Iced redesenha a folha inteira em vetores na placa gráfica a cada imagem (`canvas::Program::draw`, em `canvas_view.rs`, sem cache), e por isso é rápido. A imagem SVG da aplicação de telefone seria um remendo no computador. Por isso:
1. **O que desenhar passa para o núcleo.** As 3714 linhas de `canvas_view.rs` misturam o que desenhar (símbolos, fios, legenda, grelha, seleção, estados da simulação, leituras) e o Iced. A primeira parte passa a um módulo do núcleo que dá uma lista de formas em coordenadas da folha: linha, caminho, círculo, arco, texto e preenchimento, com cor e espessura. O Iced passa a desenhar essa lista; os testes confirmam que nada mudou antes de o Slint a usar.
2. **O Slint desenha a mesma lista na placa gráfica.** O Slint 1.19 mostra uma textura wgpu como imagem (opção `unstable-wgpu-29/30`). Para desenhar nela, a escolha é o femtovg, que faz vetores e texto, tem versão wgpu e já faz parte do Slint: Vulkan ou GLES no Android, Metal no macOS, DirectX ou Vulkan no Windows e Linux. A alternativa (um elemento `Path` do Slint por peça) fica de reserva, porque um projeto grande tem milhares de peças. **Risco:** "unstable" quer dizer que a ligação ao wgpu pode mudar entre versões do Slint; fixar as versões do Slint e do wgpu.
3. **Medir antes de construir o resto.** Um protótipo desenha a prensa e o maior projeto de exemplo, no computador e no tablet, e mede o tempo de cada imagem ao arrastar e ao ampliar, ao lado do Iced. Só se avança se ficar ao nível do Iced. A aplicação de telefone passa a usar o mesmo desenho.

**Passos:**
1. **Lista do que o computador faz**, tirada do código Iced (menus, atalhos, diálogos, seleção de várias peças, copiar e colar, propriedades do projeto e da legenda, exportar PDF, PNG e CSV, importar `.cad`, `.qet` e `.ct`, recuperação, preferências, réguas e grelha, editor de símbolos, painel de válvulas…). É ela que diz quando o Slint chegou aos 100 %.
   **Lista de verificação** (tirada do código Iced em 23/12/2026: `Message` em `src/app.rs`, `ui/menu.rs`, `ui/context_menu.rs`, `ui/modals.rs`, `app/shortcuts.rs` e os eventos do rato em `canvas_view.rs`). `[x]` a aplicação Slint já faz; `[~]` faz em parte; `[ ]` falta.

   *Barra de menus*
   - [x] No computador, a barra de menus completa do Iced (Arquivo, Editar, Inserir, Folha, Simular, Exibir, Ajuda) com o `MenuBar` do Slint (no macOS vai para o menu do sistema), no lugar do botão Projetos. O que ainda não existe na aplicação Slint aparece por ativar e passa a ativo à medida que cada parte for feita. No telemóvel e no tablet fica escondida e continua o menu Projetos.

   *Arquivo*
   - [x] Novo, Abrir (`.json`, `.toml`, `.qet`, `.cad`, `.ct`) com a janela do sistema, exemplo da partida direta, Salvar (`.toml`, `.json` ou, no computador, `.qet`)
   - [x] Recentes: os 12 últimos abertos ou salvos, guardados entre sessões; Arquivo › Recentes › Remover dos recentes e Limpar a lista (23/12/2026)
   - [x] Salvar como e Salvar uma cópia (`.toml`, `.json`, `.qet`), com a janela do sistema; Salvar tudo e Fechar (Ctrl+W) feitos em 23/12/2026. O `.cad` não é formato de salvamento (só leva uma folha, ver AGENTS.md): sai por Exportar, com o aviso do que fica de fora
   - [x] Exportar… (Ctrl+E; PNG, JPG, BMP, SVG, DXF, `.cad` e PDF; folha, seleção, área desenhada ou projeto, com ou sem carimbo, bornes, monocromático), com o relatório do que fica de fora no `.cad`
   - [x] Exportar a área desenhada (PNG, BMP)
   - [x] Imprimir (Ctrl+P), Visualizar impressão, Salvar PDF de impressão (com lista de peças), com a prévia da folha
   - [x] Relatório de conversão ao abrir (peças não suportadas) e ao exportar para `.cad`
   - [x] Enviar o relatório ao programador: issue no GitHub já preenchida e, se o utilizador quiser, um `.zip` com o ficheiro original (só se marcar) e imagens das peças
   - [x] No Android: relatório ao abrir, seletor só de imagens (abre em "Imagens") e a issue no navegador
   - [x] Recuperação de alterações por salvar, também no computador; escolher recuperar, descartar ou decidir depois
   - [x] Propriedades do projeto (título, entidade, autor, versão, gravação automática)
   - [x] Fechar a janela pergunta antes de perder alterações

   *Editar*
   - [x] Desfazer e refazer, rodar, espelhar, apagar
   - [x] Girar no sentido anti-horário (Shift+R), espelhar na vertical (V), alinhar à grade
   - [x] Recortar, copiar, colar, colar na mesma posição, duplicar, duplicar com Ctrl + arrastar
   - [x] Copiar e colar a TAG e os bornes (Ctrl+Alt+C / V)
   - [x] Selecionar tudo, desmarcar, inverter a seleção, seleção por retângulo (rato no vazio), Ctrl ou Shift + clique para juntar à seleção; com o rato, arrastar uma peça por selecionar move-a logo; o botão do meio move a folha
   - [x] Agrupar e desagrupar (um grupo seleciona-se e anda inteiro)
   - [x] Mover com as setas (Shift: 5 passos), repetir a última peça (Enter)
   - [x] Menu do botão direito (cortar, copiar, colar, duplicar, girar, espelhar, excluir, editar TAG e valor, contactos e peças da TAG, propriedades da folha)

   *Inserir e desenhar*
   - [x] Peças da biblioteca (domínios, grupos, procura, QElectroTech, usadas), fio, tubo de ar ou de óleo, texto
   - [x] Arrastar uma peça da biblioteca para a folha
   - [x] Nó de conexão; formas (linha, retângulo, círculo, arco), imagem, campo de texto
   - [x] Cor e preenchimento de um elemento (balde), estilo e espessura de linha, cantos arredondados, ângulos do arco
   - [x] Editor de texto: conteúdo, modo (uma linha ou caixa de texto), tamanho (P, M, G, GG e −/+ 0,4 u), negrito, orientação (0°, 90°, 180°, 270°) e cor, no painel de propriedades (23/12/2026)
   - [x] Ligar fios ao inserir e desligar ao mover (opções)
   - [x] Biblioteca CADe_SIMU, famílias canónicas e classes FluidSIM, como no painel do computador

   *Folhas*
   - [x] Separadores, nova folha (a seguir à que está à vista, como no Iced)
   - [x] Inserir antes ou depois, apagar, mudar o nome e o número (que a move), menu do separador (botão direito; no tablet, um toque longo), folha anterior e seguinte (Ctrl+PgUp / PgDn); tudo isto se desfaz com Ctrl+Z
   - [x] Mover uma folha arrastando o separador
   - [x] Propriedades da folha: nome, formato e tamanho em mm, estilo e campos do carimbo, linhas e colunas (menu Folha)
   - [x] Apagar a única folha fecha o projeto, perguntando antes se há alterações por salvar

   *Exibir*
   - [x] Ajustar à folha, tema claro e escuro, cores dos condutores, língua
   - [x] Zoom: com a roda e os dedos, Ctrl + / −, 100 %, zoom anterior, zoom numa área, centrar no cursor, tamanho real da folha
   - [x] Tema do sistema, fundo da folha, espaçamento e grade (mostrar, mover pela grade), grade de texto
   - [x] Guias de alinhamento, mira em toda a folha, limites das células, cabeçalhos sempre visíveis
   - [x] Mostrar TAGs e textos, números dos bornes, carimbo
   - [x] Espessura dos fios (fino, médio, largo)
   - [x] Painéis laterais recolhíveis, ecrã só com a folha
   - [x] Leitura do tubo ao passar o rato, coordenadas X e Y na barra de estado

   *Propriedades*
   - [x] Nome, função, valor, bornes e numerações normalizadas, temporizadores, sensores, atuadores, fontes de ar, válvulas configuráveis, lâmpadas, fios, textos, dados da lista de peças, contactos e ligações com "Ir"
   - [x] Padrão da bobina, temporizador cíclico, predefinições rápidas do temporizador
   - [x] Renumerar uma régua de bornes ou todas
   - [x] Procurar referências cruzadas
   - [x] Unidades de pressão e vazão

   *Simulação*
   - [x] Simular, pausa, um passo, parar, comandos de todas as folhas, premir na folha
   - [x] Simular todas as folhas ou só a visível (opção)
   - [x] Teste do diferencial, sobretensão, janela do variador (setpoint, marcha)
   - [x] Atalhos F5, F6, F7 e Esc

   *Lista de peças*
   - [x] Modelo, marca, preço, linhas manuais, moeda, total, CSV

   *Ferramentas e preferências*
   - [x] Configurações (tema, gravação automática e o resto de `OpenSettingsModal`)
   - [x] Editar as cores dos condutores (hex, cores personalizadas, risca do PE, repor)
   - [~] Bibliotecas `.lib` e editor de símbolos (**as bibliotecas em `.toml` e o editor foram feitos em 25/12/2026**, ver `ROADMAP.md`; ler e gravar `.lib` ficou de fora, e o código que havia para isso saiu na limpeza da 0.0.3. O texto seguinte é o de 23/12/2026: fica para depois, decidido em 23/12/2026: no Iced o gestor e o editor só trabalham em memória, as bibliotecas nunca se leem nem se gravam no disco, embora `LibraryManager::load_from_dir`/`save_to_dir` existam no núcleo, e um símbolo desenhado não se pode pôr numa folha; antes de os passar para o Slint é preciso decidir se se gravam e se vão para as folhas, o que muda o modelo)
   - [x] Atalhos de teclado e rato (janela de ajuda) e Sobre o RustSimu
   - [x] Atalhos: os que têm modificador ou são teclas F ficam nas entradas da barra de menus (e aparecem nelas); as teclas sem modificador ficam num `KeyBinding` dentro de um `FocusScope` à volta da janela, para uma caixa de texto com o cursor ficar com as letras. Feitos Ctrl+N, O, S, Shift+S, Alt+S, T, Z, Y, Shift+Z, 9, + e −, PgUp, PgDn; W, P, T, R, H, F; Delete e Backspace, Esc, F5, F6, F7. Feitos também Ctrl+X, C, V, Shift+V, D, A, Shift+A, G, Shift+G, Alt+C, Alt+V; setas, Shift+R, V. Feitos depois Ctrl+P, E, 0, 8, Enter, clique duplo para as propriedades e, em 23/12/2026, Ctrl+W, F1 e "/". Os gestos do rato que faltavam foram feitos em 23/12/2026: Espaço + arrastar desloca a folha, Shift + roda desloca na horizontal, Alt + clique escolhe a peça de baixo e Shift ao desenhar formas endireita a linha ou deixa o retângulo e o círculo quadrados
2. **Desenho da folha no núcleo e protótipo na placa gráfica**, como acima.
   **Primeira metade feita em 23/12/2026:** o desenho saiu de `canvas_view.rs` (agora 1185 linhas, só interação) para `rustsimu_core::sheet::sheet_view` (`SheetView::draw`), que escreve numa lista de formas de `rustsimu_core::base::scene` com a API do `canvas` do Iced. O Iced reproduz a lista (`canvas_view::replay`). A janela antiga e a nova deram a mesma imagem, píxel a píxel, no exemplo da partida direta (tema escuro, sem simulação). **Protótipo na placa gráfica feito em 23/12/2026** (`crates/rustsimu-app/src/app/gpu.rs`): no aviso de desenho do Slint, o femtovg 0.28 (o mesmo que o Slint usa) desenha as formas de `SheetView` numa textura OpenGL do contexto do Slint, mostrada com `BorrowedOpenGLTextureBuilder` (origem em baixo). Não precisou das opções "unstable" do wgpu. Sem OpenGL (testes por software) ou com `RUSTSIMU_GPU=0`, fica o desenho antigo por SVG. `RUSTSIMU_TEMPOS=1` escreve o tempo de cada imagem.
   - **Medido no computador** (release, prensa eletro-hidráulica, 1280 × 800, a ampliar com a roda e a arrastar): 108 imagens, mediana de 1,2 ms, 95 % abaixo de 4,3 ms, máximo de 5,8 ms, contra 57 ms do desenho por SVG. O tempo é o do processador (formas e envio ao OpenGL).
   - A folha sai com o aspeto do programa Iced (legenda, letras, cores do tema).
   - **Medido no tablet** (Android 16, 2200 × 1440, a arrastar com o dedo): 100 a 122 imagens por segundo, cerca de 3 ms por imagem e no máximo 4,8 ms, na partida direta e na prensa. Antes, o arrasto movia uma imagem já feita (69 a 113 imagens por segundo) e a folha nítida só vinha depois, em 22 a 30 ms.
   - **Medido num telefone antigo** (Android 8.1, 1080 × 2160, partida direta): cerca de 40 a 44 imagens por segundo, 15 a 16 ms por imagem, das quais 2,4 ms a fazer as formas, cerca de 4 ms os textos e cerca de 9 ms os caminhos no femtovg. Juntar num só caminho os traços seguidos com o mesmo traço baixou de 17 para 15 ms.
   - **Textura maior que a vista** (feito): a folha é desenhada com meia vista de margem para cada lado e, ao arrastar dentro dela, o Slint só desloca a imagem. Volta a desenhar-se quando o arrasto sai da margem, quando muda o zoom ou o tamanho, ou quando o projeto muda (`gpu_dirty`). No telefone antigo o arrasto passou a 58–60 imagens por segundo; o redesenho ao sair da margem leva 10 a 17 ms. Os primeiros desenhos depois de abrir a aplicação levam 130 a 440 ms (o OpenGL a preparar-se), uma vez só.
   - **No Android o Slint desenha com o Skia**, que guarda o estado do OpenGL: sem repor esse estado depois do femtovg (`GlState` em `gpu.rs`), a interface ficava com letras e ícones pretos. No computador o Slint usa o femtovg e não se notava.
   - **Zoom:** durante um gesto (dois dedos ou roda) a textura pronta só se estica, e a folha nítida vem quando o gesto para; o tamanho das letras anda em passos de meio píxel lógico, porque o femtovg prepara as letras para cada tamanho (um passo de zoom no tablet baixou de 82 para 4–11 ms). A primeira vez que se abre uma folha leva mais (56–96 ms no tablet, na LE01), pela mesma razão; depois fica em 8–9 ms.
   - **Letras:** Inter, Inter SemiBold para o negrito e JetBrains Mono, em `assets/fonts` com as licenças OFL.
   - **Seleção e fio a meio ficam no Slint**, por cima da textura: no desenho do núcleo, cada movimento do dedo obrigaria a redesenhar a folha.
   - **Cores do utilizador no tema escuro:** a regra que as clareia (`sheet_view::ink_on_dark`) passou do desenho por SVG para o núcleo, e serve também o Iced; antes, os textos azuis escuros da LE01 não se liam no Iced nem na placa gráfica.
   - **Falta:** tirar o desenho por SVG quando o da placa gráfica estiver confirmado (fica, por agora, para aparelhos sem OpenGL e com `RUSTSIMU_GPU=0`).
3. **Por partes, pela ordem da lista:** primeiro abrir, salvar, editar e simular; depois o resto. Antes de cada parte, a lógica que ainda está no Iced passa para o núcleo (como as regras de edição e as propriedades). Cada parte fecha com testes e com uma verificação ao lado do Iced.
   **Nome e versão** (feito em 23/12/2026): o crate `rustsimu-mobile` chama-se agora `rustsimu-app` e é o que `cargo run` abre; entrou nos membros por omissão, por isso o CI dos três sistemas compila-o e testa-o. A versão é uma só, 0.0.2, em `[workspace.package]`. O README está em português de Portugal, com traduções para português do Brasil, espanhol e inglês. A lista de atalhos ganhou `Ctrl + 8` e `Ctrl + F`.

   **Pacotes com o Slint** (feito em 23/12/2026): `release.yml` compila o `rustsimu-app`; o manifesto, o ícone e a versão do Windows passaram para o `build.rs` dele. O programa ganhou *Ficheiro > Exemplos* (os projetos de `Projetos/`, abertos sem ficheiro para o Salvar não escrever na pasta do programa), o registo de falhas e o nome que liga a janela ao ícone no Linux, e abre com 1280 × 720. O Iced já não sai em nenhum pacote. *Falta aqui:* o editor de símbolos e as bibliotecas `.lib`; associar os ficheiros de projeto ao programa.

   **APK na release** (feito em 23/12/2026): o CI e a release fazem `RustSimu-android-arm64.apk` com `android.yml`; os README explicam como o instalar fora da Play Store. *Corrigido:* a parte só do Android não compilava desde os exemplos. *Falta:* guardar a chave de assinatura nos segredos do repositório, e decidir se se regista a aplicação na verificação de programadores da Google.

   **Revisão visual do Slint, barra de cima** (feito em 23/12/2026): o nome «RustSimu» saiu da barra; no lugar dele está o do projeto, com «por salvar» ou «Edição bloqueada» por baixo. Telemóvel e tablet usam a mesma barra, com o menu de três riscos à esquerda (o tablet tinha um botão «Projetos») e o Salvar em ícone. No tablet deitado (1120 px ou mais) há uma só barra, como no computador. `RUSTSIMU_APARELHO=1` mostra no computador a interface dos aparelhos.

   **Revisão visual do Slint, simulação** (feito em 23/12/2026): *Comandos* em linhas baixas no computador (cartões nos aparelhos), e uma proteção disparada ou queimada aparece a vermelho (`Command.alert`), em vez da cor de um interruptor ligado. *Estado* com um sinal cheio ou vazio por aparelho e fixo por baixo dos comandos, com deslize próprio: em projetos de muitas folhas ficava escondido no fim da lista. A janela do variador usa a moldura das outras (`Card`), e o modo escolhido fica a azul. *Outros programas:* os nomes QElectroTech, FluidSIM, CADe_SIMU e PC_SIMU saíram da interface (Slint e Iced), exceto em abrir, salvar, importar, exportar e no Sobre; na procura, os símbolos sem peça nossa vêm sob «Mais símbolos», e o rodapé da biblioteca desapareceu. Projetos novos têm «RustSimu» na legenda.

   **Revisão visual do Slint, biblioteca de peças** (feito em 23/12/2026): *No computador* as linhas têm a altura para o rato (grupos 34 px, peças 40 px; nos aparelhos continuam 44 e 52), sem riscos entre as peças; os doze grupos elétricos cabem todos a 800 px de altura. As peças usadas são seis desenhos numa linha, com o nome ao parar o rato (nos aparelhos continuam pastilhas com o nome). A peça que se está a pôr na folha fica destacada nas usadas e na lista (`library-held`). A procura tem um X para a limpar, a lista mostra uma barra de posição e a dica de baixo só aparece com o projeto vazio. *Corrigido:* depois de simular, o campo da procura aparecia vazio com a lista ainda filtrada; as usadas não mostravam a peça escolhida.

   **Revisão visual do Slint, janelas e formulários** (feito em 23/12/2026): todas as janelas usam a mesma moldura (`Card`): título e, nas que são só para ver (ajuda, Sobre, referências cruzadas, cores), um X; tocar fora também as fecha. No computador ficam ao centro; nos aparelhos ficam em cima, por causa do teclado. *Formulários:* as opções são botões seguidos (`OptionChip`) em vez de uma linha inteira cada. *Perguntas:* Salvar/Não salvar e Recuperar têm os botões numa linha (empilhados no telemóvel), com o que deita fora a vermelho; o botão principal das janelas é azul. *Ajuda:* duas colunas a partir de 900 px (`help::columns`). *Propriedades:* os − e + têm o valor no meio (`Row::Stepper`). *Corrigido:* ao fechar uma janela com o cursor num campo, os atalhos deixavam de responder até clicar na folha; os menus podiam abrir uma janela por cima de outra; as cores dos condutores ficavam cortadas em 390 px.

   **Revisão visual do Slint, primeira ronda** (feito em 23/12/2026): *Corrigido:* no tema escuro os textos da barra de menus ficavam pretos sobre preto (`Palette.color-scheme` segue agora o tema); o separador da folha ativa aparecia esmagado; as linhas da lista de peças ficavam baixas demais; "desligado" e "em repouso" apareciam na cor de aviso (`Reading.active`, no núcleo, também usado pelo Iced). *Tema:* `hover`, `selected`, `live` e `motion` no `Theme`; o que está escolhido é sempre azul sobre fundo azul claro, e o laranja fica para Simular/Parar e para o que está ligado. *Barra:* no computador, a partir de 1080 px, o título e as ferramentas são uma só barra (menos 48 px), com grupos separados por riscos; mais estreito, Simular/Parar fica na barra de título e as ferramentas cabem todas em 800 px. *Peças:* a lista é uma tabela com cabeçalho; a procura tem a lupa; os botões só com ícone mostram o nome ao parar o rato; a barra de estado da simulação é um fundo claro em vez de laranja cheio. Visto pelo servidor MCP a 1280x800 (claro e escuro), 800x1100, 390x844 e 844x390.

   **Itens feitos em parte** (feito em 23/12/2026): o que faltava nas quatro linhas marcadas `[~]`. *Recentes:* as regras da lista (pôr no topo sem repetir, guardar 12, esquecer um) passaram para `rustsimu_core::files::recents`; no Slint, Arquivo › Recentes tem "Remover dos recentes" (um submenu com os recentes; o ficheiro fica onde está) e "Limpar a lista", que estava desligado. Recentes continua a mostrar, depois dos recentes, os projetos da pasta aberta. *Salvar:* "Salvar tudo" grava o projeto, como no Iced (todas as folhas vão num ficheiro); o `.cad` fica só em Exportar, porque só leva uma folha. *Texto:* o núcleo ganhou `Change::TextMode`, `TextSizeAdjust` e `TextOrientation`, `TEXT_SIZES`, `TEXT_SIZE_STEP` e `text_height` (2 a 16 u), que o Iced também usa; o painel do Slint tem o modo, o tamanho com o valor e −/+, e a orientação, além do que já tinha (conteúdo, tamanhos, negrito, cor). *Rato:* o Alt + clique e o Shift das formas estavam dentro do desenho do Iced (`SheetView`) e passaram para `editing::cycle_hit` e `editing::constrain_shape`, que o `SheetView` chama. No Slint o `sheet-down` recebe agora as teclas (`KeyboardModifiers`): Alt + clique escolhe a peça de baixo, Shift endireita a forma, o Espaço premido faz o arrasto deslocar a folha (como o botão do meio) e Shift + roda desloca na horizontal. Com isto a ajuda do Slint mostra os mesmos atalhos que a do Iced (`help::ICED_ONLY` saiu). Testado pelo servidor MCP: remover A.toml dos recentes e limpar a lista mudam o ficheiro `recentes`; um texto passa a caixa de texto, 3,6 u e 90°; Espaço + arrastar desloca a folha; uma linha arrastada com Shift fica horizontal. O Alt + clique e o Shift + roda só têm os testes do núcleo (o servidor MCP não junta teclas à roda nem põe peças umas por cima das outras com facilidade). No tablet não foi testado: não estava ligado.

   **Atalhos e Sobre o RustSimu** (feito em 23/12/2026): a lista dos atalhos e os textos de "Sobre" saíram da janela do Iced para `rustsimu_core::text::help` (`SHORTCUTS`, por grupos, `TOUCH` com os gestos dos dedos, `ABOUT_*` e `version_line`, "Versão 0.4.0 · Licença GPL-3.0-or-later"); o Iced mostra-os de lá e passou a mostrar também a versão. `ICED_ONLY` diz os gestos do rato que o Slint ainda não tem (Shift ao desenhar formas, Espaço ou botão do meio a arrastar, Shift + roda, Alt + clique), e o Slint não os mostra. No Slint, a ajuda abre com F1 ou por Ajuda › Atalhos (computador) e "Ajuda e atalhos..." no menu Projetos (tablet e telemóvel, onde começa pelos gestos dos dedos e não mostra o rato); "Sobre o RustSimu" está nos dois menus. Os atalhos que o Iced tinha e o Slint não passaram a existir: "/" põe o cursor na procura de peças, F1 abre a ajuda e Ctrl+W (Arquivo › Fechar, que estava desligado) fecha o projeto, perguntando antes se há alterações. Um teste no núcleo vigia que todos os textos da ajuda estão no catálogo. Testado pelo servidor MCP: F1 abre a lista e Esc fecha-a, Sobre mostra a versão, "/" seguido de "mo" procura "mo" e Ctrl+W deixa um projeto novo. No tablet não foi testado: não estava ligado.

   **Cores dos condutores** (feito em 23/12/2026): o que o Iced fazia à mão passou para `wires::WireColors`: `set_hex` (o campo só muda a cor quando o código tem os seis algarismos), `swap_pe_stripe` (troca a cor do terra com a da risca) e `to_text`/`from_text` (uma linha por condutor, `L1=#8B5A2B`, e `PE2` para a risca; o que não se percebe fica com a cor de partida). O Iced usa `set_hex` e `swap_pe_stripe`. O Slint desenhava sempre com as cores de partida; agora as cores escolhidas ficam em `Look::colors`, servem a folha e o SVG exportado, e guardam-se no ficheiro `cores-condutores` das preferências. A janela "Cores dos condutores" (`conductors.rs`, `WireColorsDialog`) tem, por condutor, a amostra, o código hexadecimal e as doze amostras para escolher; no terra, tocar na segunda amostra troca as duas cores; "Restaurar cores padrão" repõe as de partida. Ao escrever, o campo não se refaz (só a amostra muda), para não perder o que se escreve; escolher uma amostra refaz as linhas. Abre-se pelo menu Exibir do computador (o item estava desligado) e pelo menu Projetos do tablet e do telemóvel. Testado pelo servidor MCP: L1 em vermelho pela amostra, o neutro em `#00AA00` pelo campo e a troca do terra mudam a folha logo e ficam gravados; depois de fechar e abrir o programa as cores mantêm-se; "Restaurar" volta ao castanho; a janela cabe num telemóvel de 390 px. No tablet não foi testado: não estava ligado.

   **Configurações** (feito em 23/12/2026): cada escolha já existia aos bocados (o menu Exibir do computador, a janela "Exibir..." do tablet, o idioma, a gravação automática nas propriedades do projeto); a janela "Exibir..." passou a "Configurações gerais", como a do Iced, e junta o idioma, o tema, a gravação automática, a grelha (mostrar, encaixe, espaçamento, grade de texto), o fundo da folha, as guias, os limites das células, os cabeçalhos, a mira em toda a folha, os textos, os números dos bornes, o carimbo, a espessura dos fios, a biblioteca e "Apenas a folha". As linhas têm uma ordem fixa (`SETTINGS` em `screens.rs`), e ao aceitar cada uma muda só o que é dela; a língua vai por último, porque refaz os textos. Abre-se por "Configurações..." no menu Projetos (tablet e telemóvel) e no menu Exibir do computador, como no Iced. Não houve nada novo para o núcleo: as escolhas já lá estavam (`GridDensity`, `SHEET_BACKGROUNDS`, `WIRE_THICKNESSES`, `AppLanguage`). Testado pelo servidor MCP: escolher Português (Brasil), ligar a gravação automática e a mira e aceitar muda a interface para português e grava `gravar=sim` e `mira=sim`; reaberta, a janela mostra o que se escolheu. No tablet não foi testado: não estava ligado.

   **Testes das proteções e janela do variador** (feito em 23/12/2026): os disparos e os comandos do variador já estavam no núcleo; o que ainda estava no Iced passou para `sim::commands`: `SimTest` (o botão T do diferencial 6005/6006 e a sobretensão da IGA + POP 9044/9045, com o texto do botão, a mensagem e o disparo), `drive_for` (o variador que uma peça abre, o principal com a mesma TAG num acessório), `drive_at`, `sheet_drives` e `DriveView` (título, unidade, limites, referência, saída e comando; a referência arredonda a meia unidade). O Iced usa `drive_for` e `DriveView` na janela do variador. No Slint, como as propriedades fecham durante a simulação, o teste fica por baixo da proteção no painel da simulação (diz "A proteção já está aberta." se não estiver armada), e os variadores têm uma secção "Variadores" com o botão "Abrir"; tocar num variador na folha também abre a janela, com a saída, a referência num deslizador (0–120 Hz, ou ±240 V nos CC de quatro quadrantes) e Avanço, Parar, Reverso e Auto (bornes). A janela atualiza-se a cada passo e fecha ao parar a simulação. Testado pelo servidor MCP com um variador, um diferencial e uma IGA + POP postos numa cópia da estrela-triângulo: o teste com o DR aberto avisa, armado dispara; o POP abre a proteção; a janela abre pela folha e pelo painel, a referência passa de 40 para 60 Hz e o Avanço fica escolhido. No tablet não foi testado: não estava ligado.

   **Simular todas as folhas ou só a visível** (feito em 23/12/2026): o núcleo ganhou `sim::simulated_pages` (as folhas que correm: todas, ou só a que está à vista) e `sim::step_project` (o passo dessas folhas; só com todas é que passam o estado de umas às outras). O Iced usa-os em `run_sim_step` e `sim_command_pages`, e continua sem copiar a folha inteira a cada passo quando só há uma a correr. No Slint, Simular › Simular todas as folhas (marcado por omissão, como no Iced, e não guardado) e uma caixa no topo do painel da simulação, quando o projeto tem mais de uma folha, fazem o mesmo. Só a folha à vista: os comandos são só os dela, e ao mudar de folha passa a correr a nova. Sem comandos, o painel diz "Esta folha não tem botões nem interruptores." Testado pelo servidor MCP com a LE01: na folha 04, só com a visível, a lista fica sem comandos e com o estado da folha; a caixa e o menu ligam e desligam a opção. Ficou à vista que, na versão de desenvolvimento, simular as 16 folhas da LE01 ocupa um processador inteiro (99 %, contra 8 % só com a folha à vista), ao ponto de o servidor MCP deixar de responder com um menu aberto. Já era assim antes, porque o Slint simulava sempre todas as folhas. Na versão de lançamento, no computador, é 58 % de um processador com todas as folhas e 2 % só com a visível: o passo das várias folhas (`step_simulation_pages`, até quatro voltas por todas as folhas a cada passo) merece ser revisto, sobretudo para o tablet. No tablet não foi testado: não estava ligado.

   **Unidades de pressão e vazão** (feito em 23/12/2026): as unidades (MPa, bar e PSI; l/min, galões US e UK, g/s), as conversões e a escolha da unidade já estavam no núcleo e no Slint. Faltavam os botões − e +, com o passo de cada unidade (0,1 MPa, 1 bar, 10 PSI; 100 l/min, 25 e 20 galões, 2 g/s), e a linha com o valor efetivo. O núcleo ganhou `properties::pressure_readout` (MPa, bar e PSI, com as conversões do modelo) e `flow_readout` (L/min), usados pelo painel do Iced e pelo Slint. Testado pelo servidor MCP com a fonte -AR da folha 08 da LE01, encontrada pela janela das referências cruzadas: 0,6 → 0,7 MPa, mudança para bar (7 bar), +1 bar (0,80 MPa / 117,6 PSI) e +100 l/min (1100 L/min). No tablet não foi testado: não estava ligado.

   **Procurar referências cruzadas** (feito em 23/12/2026): o núcleo ganhou `ProjectXrefDirectory::find` (os aparelhos cuja TAG contém o que se escreveu, sem ligar às maiúsculas nem ao hífen do início: `k11` encontra `-K11`) e `ApparatusXrefGroup::entries` (o aparelho, os contactos e as outras peças do grupo, cada uma com o seu papel). O diretório do Iced passou a usar `find`. No Slint, Editar › Procurar referências cruzadas... (Ctrl+F; no tablet, no menu Projetos) abre uma janela com a procura, o número de TAGs e de folhas e, por TAG, cada peça com a folha, a célula e os bornes; avisa "Sem bobina" e "Bobina duplicada". Tocar numa peça fecha a janela, mostra a folha dela, seleciona-a, põe-na no meio da vista e abre as suas ligações. Mostra no máximo 400 linhas. Testado pelo servidor MCP com a LE01 (181 TAGs em 16 folhas; "k11" dá o -K11 com a bobina e cinco contactos; o contacto NC leva à folha 07). No tablet não foi testado: não estava ligado.

   **Renumerar réguas de bornes** (feito em 23/12/2026): o núcleo ganhou `xref::renumber_strip`, `renumber_all_strips` e `strip_tags`, que trabalham só com as folhas e dizem se algo mudou. As funções antigas do Iced, com a folha à vista guardada à parte, passaram a chamá-las. A ordem é a de sempre: folha, depois de cima para baixo e da esquerda para a direita. Corrige uma falha das duas interfaces: só mudava o primeiro borne da peça, e o outro lado do borne ficava com o número antigo; agora todos os bornes que tinham o número antigo recebem o novo. No Slint, as propriedades de um borne têm "Renumerar régua 'TAG'" e "Renumerar todas (1..N)". Tudo se desfaz de uma vez (novo `Editor::edit_pages`, que não larga a seleção), e a barra de estado avisa quando os bornes já estavam numerados. Testado pelo servidor MCP com três bornes -X1 (9, 5 e 5) postos numa cópia da estrela-triângulo: ficaram 1, 2 e 3 dos dois lados, e um desfazer repôs 9, 5 e 5. No tablet não foi testado: não estava ligado.

   **Lâmpada, bobina e temporizadores** (feito em 23/12/2026): a lâmpada intermitente com a duração do pulso, o padrão da bobina e os tempos predefinidos já estavam no Slint. Faltavam os botões de passo (−5, −1, −0,5, +0,5, +1 e +5 s no tempo base; −1 a +1 s no T_OFF), o tempo efetivo em milissegundos, o resumo do ciclo (período, frequência e razão cíclica) e o acompanhamento durante a simulação. O núcleo ganhou `sim::timers::TimerStatus` (em repouso, a contar, disparado, ligado à espera de desligar, ou a fase do ciclo e o tempo nela), `cycle_summary` e `reset_timer`, usados pelo painel do Iced e pelo Slint. Como o Slint fecha as propriedades durante a simulação, o tempo do temporizador aparece na lista "Estado" do painel da simulação, com um botão para o reiniciar. A lista "Estado" passou a escolher, de cada TAG, a peça que tem leitura (a bobina do temporizador, e não um contacto). Corrige também uma leitura do Iced: depois de se desligar a bobina, o temporizador ao repouso aparecia "em repouso" enquanto ainda contava; agora mostra o tempo. Testado pelo servidor MCP: na LE01, os passos do -T1 cíclico (T_ON 2,7 s, T_OFF 2 s, ciclo de 4,7 s a 0,21 Hz com razão de 57 %); na estrela-triângulo, o K6 a contar, a recomeçar no botão e a passar a triângulo aos 5 s. No tablet não foi testado: não estava ligado.

   **Zoom** (feito em 23/12/2026): a vista do Slint (zoom e deslocamento, ajustar à folha ou a uma área, ampliar à volta de um ponto) passou para o núcleo em `rustsimu_core::sheet::viewport`, com o que faltava: `zoom_to_rect` (zoom numa área), `center_on`, `ZoomHistory` (as últimas vinte vistas), `real_size_zoom` (1 unidade = 0,9 mm, a 96 píxeis por polegada, por isso aproximado) e `zoom_percent`. No Slint, o menu Exibir tem Zoom 100 % (Ctrl+0), Tamanho real da folha, Ampliar e Reduzir (Ctrl + / −), Ajustar ao desenho (Ctrl+8), Zoom em uma área (o próximo arrasto, com o rato ou o dedo, escolhe a área; Esc desiste), Zoom anterior e Centrar no cursor (o último ponto do rato, senão a peça escolhida, senão o meio da folha). O Iced ganhou Tamanho real da folha e a entrada Centrar no cursor, cuja mensagem já existia sem menu. O Iced continua com as suas contas e o seu 100 % (zoom 3,2; o do Slint é 3,0). No tablet e no telemóvel ficam os dedos e o botão de ajustar; estes comandos não têm lá entrada. Testado pelo servidor MCP com a LE01 (tamanho real 113 %, 100 %, dois zooms anteriores, ajustar ao desenho, zoom numa área a 278 %, centrar no cursor).

   **Leitura do tubo e coordenadas** (feito em 23/12/2026): o núcleo ganhou `sheet_view::tube_reading_at` (o texto da leitura do tubo num ponto da folha, a simular), usado pelo desenho do Iced e pelo Slint. No Slint, com rato, a barra de estado mostra "X · Y" no ponto da grelha (como o Iced), e a simular um cartão junto ao cursor dá a pressão, o vácuo ou a mistura do tubo que está por baixo. A leitura só se atualiza quando o rato se move. No tablet e no telemóvel não há rato a pairar, por isso nada disto aparece lá. Testado pelo servidor MCP com a folha 08 da LE01 (coordenadas certas; "6,0 bar" na linha da fonte, "Escape, 0 bar" na linha principal com a válvula fechada).

   **Painéis recolhíveis e só a folha** (feito em 23/12/2026): como no Iced, Exibir › Biblioteca recolhe o painel da esquerda e Exibir › Apenas a folha esconde a biblioteca, o painel da simulação e as propriedades; Esc repõe-nos. Os menus, a barra de ferramentas e a de estado ficam. A biblioteca recolhida fica guardada em `edicao`; "Apenas a folha" não. No tablet estão no fim da janela "Exibir...". Com a biblioteca recolhida, a simulação continua a mostrar o seu painel, e as propriedades abrem como antes. O item do plano falava em F6/F7, mas no Iced essas teclas são da simulação (pausa e um passo), por isso não foram usadas aqui. Testado pelo servidor MCP com a LE01 (biblioteca, só a folha, Esc) e no tablet (biblioteca recolhida com as propriedades a abrir; só a folha; escolhas repostas).

   **Espessura dos fios** (feito em 23/12/2026): o núcleo ganhou `wires::WIRE_THICKNESSES` (fino 1, médio 2, largo 4, o de um projeto novo) e `wires::base_width`, a única conta da largura do traço: a espessura do próprio fio (`extra_int1`, do painel do Iced) ou a do projeto (`settings.line_thickness`). O desenho de `sheet_view` usa-a, e a exportação SVG também, que até aqui desenhava sempre 1,6 px; com as cores dos condutores o traço fica na mesma proporção. É do projeto e desfaz-se com Ctrl+Z: Exibir › Espessura dos fios no Iced e no Slint, e no fim da janela "Exibir..." do tablet. Foram retiradas três entradas desativadas que tinham ficado no menu Exibir do Slint (TAGs, bornes, carimbo), repetidas das que já funcionam. Testado pelo servidor MCP com a LE01 (fino muda o desenho, Ctrl+Z repõe) e no tablet com GPU (fino e desfazer; projeto descartado).

   **TAGs e textos, números dos bornes, carimbo** (feito em 23/12/2026): `SheetView` ganhou `show_pin_numbers`, separado de `show_texts` (TAGs, valores e números). No Iced, "Números dos bornes" esconde agora os círculos e também os números, como o nome diz. Para quem desenha a folha pela exportação (o Slint sem GPU), `sheet_view::hide_for_view` dá uma cópia do projeto com esses sinais desligados, ou o próprio projeto quando nada se esconde. No Slint estão no topo do menu Exibir e no fim da janela "Exibir..." do tablet, e ficam guardados em `edicao`. São só da vista: não mudam o projeto nem a exportação. Testado pelo servidor MCP com a LE01 (cada opção muda o desenho SVG) e no tablet com GPU (sem carimbo nem números dos bornes; escolhas repostas).

   **Guias, mira, limites das células e cabeçalhos** (feito em 23/12/2026): o núcleo ganhou `xref::CellGrid` (colunas e linhas da régua: bordas, meios e nomes) e `editing::alignment_guides` (traços até aos elementos na mesma coluna ou linha), usados pelo desenho de `sheet_view` e pelo Slint. No Slint estão em Exibir › Guias e ajudas (mira, guias, grade de texto, cabeçalhos, limites das células) e, no tablet, na janela "Exibir..." (sem a mira, que precisa de rato). Os limites das células desenham-se com a folha (também no caminho SVG); a mira, as guias e os cabeçalhos ficam por cima, no Slint, sem refazer a folha. As guias seguem o rato pela grelha e, ao arrastar, a origem da peça. Ficam guardados em `edicao`. Testado pelo servidor MCP com a LE01 (mira, guia, cabeçalhos ao ampliar, limites, preferências guardadas) e no tablet (limites, cabeçalhos ao deslocar a folha; escolhas repostas e projeto descartado). A guia ao arrastar pelo dedo não foi vista no tablet: nenhuma peça do exemplo tinha a origem alinhada com a lâmpada arrastada.

   **Tema do sistema, grelha e fundo da folha** (feito em 23/12/2026): o núcleo ganhou `editing::snap_point` (com "Ajustar à grade" desligado, o ponto cai na unidade mais próxima), `pages::SHEET_BACKGROUNDS` e os nomes curtos e códigos de `GridDensity`; o menu do Iced usa-os. No Slint, o tema tem três modos (`Theme.mode`): o do sistema segue `Palette.color-scheme` e muda com ele. O menu Exibir do computador tem mostrar grade, ajustar à grade, espaçamento (fino, médio, largo), Guias e ajudas › Grade de texto, fundo da folha (do tema, branco, creme, azul claro) e os três temas. No tablet e no telemóvel, sem barra de menus, a entrada "Exibir..." do menu Projetos abre uma janela com as mesmas opções. A grelha, o encaixe e a grade de texto ficam guardados no ficheiro privado `edicao`, ao contrário do Iced, que os esquece ao fechar. O fundo é do projeto e desfaz-se com Ctrl+Z. Sem GPU, a folha desenha-se por SVG, e a grelha desse caminho passou também a seguir estas opções. Testado pelo servidor MCP com a LE01 (cada opção muda o desenho; preferências guardadas) e no tablet (janela Exibir, grelha larga e grade de texto; as escolhas do tablet foram repostas).

   **Biblioteca como no painel do computador** (feito em 23/12/2026): o painel que o Iced mostra é a biblioteca única (domínios, grupos das peças nativas e das classes FluidSIM, procura com o QElectroTech, peças usadas), e o Slint já tinha esse conteúdo. A antiga "Biblioteca CADe_SIMU" com o filtro de famílias canónicas e as páginas de 35 símbolos (`SelectCanonicalFamily`, `SelectCadeCategoryFilter`, `SetLibraryModeCade`, `get_subdivisions_for_family`) já não aparece em nenhum ecrã do Iced; só os testes a chamam, por isso não passou para o Slint. Faltava o que se vê no computador: a nota à direita das peças ("elétrica" nas do FluidSIM com comando elétrico, "desenho" nos símbolos do QElectroTech sem bornes) e o rodapé "Busque mais símbolos … do QElectroTech." (`library::{fluid_note, qet_note, more_in_qet}`, usadas pelas duas interfaces), e, só no computador, o cartão branco de 240 px com o desenho da peça ao passar o rato. Testado pelo servidor MCP com a LE01 (cartão, notas e a cor de um texto novo) e no tablet (notas e rodapé).

   **Cor, balde, traço, cantos e arco** (feito em 23/12/2026): o que estas opções alteram passou para o núcleo (`properties::Change::{Color, LineStyle, StrokeWidth, StrokeAdjust, Fill, Rounded, ArcStart, ArcSweep, ArcSweepDegrees}`, `properties::ELEMENT_COLORS`, `arc_angles`), tal como a figura fechada que o balde pinta (`editing::closed_shape_at`). O Iced passou a usar as mesmas regras. Tirar o preenchimento a uma figura pintada com o balde deixa-a mesmo vazia, o que antes não acontecia, e os ângulos de arco só mudam num arco. No Slint, as formas, os textos e as imagens abrem o painel de propriedades: cor (as 12 do computador), estilo e espessura do traço, preenchimento, cantos arredondados e, no arco, ângulo inicial, varredura e os atalhos 90°, 180°, 270° e Inverter. O balde ("Preencher") está no menu das formas e usa a última cor que se deu a um elemento. Testado pelo servidor MCP (painel do retângulo e do arco) e no tablet (círculo pintado com o balde).

   **Nó, formas, imagem e campo de texto** (feito em 23/12/2026): criar estes objetos passou para o núcleo (`editing::{place_junction, place_shape, Shape, image_size, place_image}`), e o Iced usa as mesmas regras para o nó e a imagem. No Slint estão no menu Inserir e, para o tablet e o telemóvel, que não têm barra de menus, no botão "Formas" da barra de ferramentas. O nó põe-se com um toque, e a ferramenta continua ativa. Uma forma desenha-se com dois toques (início e fim), como no Iced, ou a arrastar, e a caixa onde fica aparece durante o gesto. O campo de texto tocado uma só vez fica com o tamanho de partida e pede logo o texto. A imagem vem do seletor do sistema e fica no centro da folha à vista. No aparelho guarda-se uma cópia na pasta privada, porque o ficheiro que o seletor entrega é temporário. A folha mostra a imagem como no Iced, numa moldura com o nome; os píxeis só aparecem ao exportar. Testado pelo servidor MCP (formas e nó) e no tablet (círculo com o dedo e imagem).

   **Arrastar uma peça da biblioteca** (feito em 23/12/2026): quando a folha está ao lado da biblioteca (computador e tablet; no telemóvel a biblioteca ocupa o ecrã), puxar uma peça de lado leva-a para a folha, com o nome a seguir o rato ou o dedo, e larga-a onde se soltar. Tocar e depois tocar na folha continua a funcionar, e Enter repete a peça. O arrasto é feito à mão e não com o `DragArea` do Slint, que passa os dados pelo sistema. Durante o arrasto, a lista não desliza; sem isso ficava com o gesto. Com o dedo, o gesto tem de começar de lado: um arrasto em diagonal desliza a lista. Testado pelo servidor MCP e no tablet.

   **Escolher o que fazer com a recuperação** (feito em 23/12/2026): o Slint já não recupera sozinho. Ao abrir, se a sessão anterior deixou alterações por salvar, pergunta como o Iced: "Recuperar", "Decidir depois" ou "Descartar", com o nome, as folhas, os elementos e há quanto tempo. Recuperar abre o projeto sem ficheiro ("… (recuperado)"), para salvar não substituir o original. A cópia antiga só sai depois de a nova estar no disco. Decidir depois deixa a cópia para a próxima sessão. Testado pelo servidor MCP, fechando a aplicação à força.

   **Editar e Folhas, o que faltava** (feito em 23/12/2026): Ctrl + arrastar uma peça leva uma cópia dela, ou da seleção se for dela. Soltar é um só passo de desfazer, e a cópia não leva os fios do original, que estão nos mesmos bornes quando ela nasce (`DragAttachments::only`; o Iced tinha o mesmo erro e também ficou corrigido). Enter volta a pegar na última peça escolhida na biblioteca. O menu do botão direito tem as entradas do Iced: sobre uma peça, editar TAG e valor, girar, espelhar, copiar, recortar, duplicar, contactos e peças da TAG e excluir; no vazio, colar, selecionar tudo, ajustar à folha e propriedades da folha. No tablet abre com um toque longo, ao levantar o dedo; as propriedades da peça continuam a abrir com dois toques. Arrastar um separador de folha muda-a de lugar, com o rato e com o dedo; se os separadores não couberem na barra, o dedo talvez desloque a barra em vez de mover a folha (não testado). Testado pelo servidor MCP e no tablet.

   **Propriedades do projeto** (feito em 23/12/2026): título, entidade, autor e revisão valem para todas as folhas (`pages::ProjectInfo`, usado também pelo Iced), e no Slint mudam-se com desfazer. A mesma janela tem "Autoconectar fios ao posicionar sobre terminais" e "Desconectar fios automaticamente ao mover elementos", que também estão no menu Editar, e "Habilitar salvamento automático de segurança". Ao contrário do Iced, onde essa caixa não faz nada, no Slint um projeto com ficheiro próprio (`.toml`, `.json`; `.qet` só no computador) e alterações salva-se sozinho a cada 30 s, fora da simulação; um projeto sem ficheiro fica só na cópia de recuperação. As três escolhas valem para todos os projetos e guardam-se no ficheiro `edicao` da pasta privada. Testado pelo servidor MCP: o título chegou ao `.toml` pela gravação automática.

   **Relatório de conversão** (feito em 23/12/2026): saber se um ficheiro aberto tem relatório (`.cad`, `.ct`, `.qet` de outro programa) passou para `conversion::after_opening`, e o Iced usa as mesmas regras. "Enviar ao programador" (`rustsimu_core::files::report`) abre uma issue em `caiojordao84/RustSimu` com o relatório, um comentário e a versão; o GitHub não aceita anexos pelo endereço, por isso o ficheiro original e as imagens vão num `.zip` que o utilizador guarda e arrasta para a issue. O ficheiro original só entra se o utilizador marcar a caixa, porque pode ser um projeto confidencial. Só o Slint tem o envio; o Iced mostra o relatório como antes. Testado pelo servidor MCP com `tests/fixtures/pecas_removidas.cad` (63 peças só como desenho; `.zip` válido com o relatório e o `.cad`) e no tablet (relatório, seletor de imagens, issue no Chrome).
   O seletor do Android volta ao último sítio usado, e "aparelho › Download › …" (pelo armazenamento interno, onde o seletor de salvar costuma ficar) aparece vazio ao abrir ficheiros, embora os tenha. Por isso abrir e salvar começam na raiz "Downloads", e as imagens na raiz "Imagens" (`EXTRA_INITIAL_URI`).
   **Imprimir** (feito em 23/12/2026): o PDF da impressão (folha, ou projeto com a lista de peças no fim, sem bornes) vem de `ExportJob::print` no núcleo, que o Iced também usa. A janela do Slint mostra a prévia da folha, que muda com as escolhas. No computador o PDF abre no visualizador do sistema, como no Iced. No Android vai para o serviço de impressão do sistema (`PrintManager`, em `RustSimuActivity.printFile`), que escolhe a impressora ou grava em PDF. Testado pelo servidor MCP (prévia, PDF de 2 páginas com a lista) e no tablet, até ao ecrã de impressão do Android.
   **Exportar** (feito em 23/12/2026): o que cada formato e conteúdo grava e o nome sugerido passaram para `rustsimu_core::export::ExportJob`, que o Iced também usa (`tests/exportar_tests.rs`). No Slint, a janela é o formulário com escolhas e caixas a marcar; mudar o formato atualiza os conteúdos que ele aceita. O ficheiro é feito noutra thread, porque o PDF de um projeto grande demora, e depois entregue como o CSV: no computador, a janela do sistema; no Android, o seletor de ficheiros. No telemóvel e no tablet está no menu Projetos. Testado pelo servidor MCP (SVG) e no tablet (PDF do projeto até ao seletor do Android).
   **Folhas** (feito em 23/12/2026): inserir, apagar, mover, numerar, as propriedades da folha e as linhas e colunas da grelha passaram para `rustsimu_core::sheet::pages`, e o Iced usa-as. No editor Slint, o histórico guarda também as folhas inteiras (`Snapshot::Pages`), por isso juntar, apagar, mover ou renomear uma folha desfaz-se como o resto. O formulário passou a ter campos de escolha (formato e carimbo) e desliza quando tem muitos campos. O `ContextMenuArea` não abre com um toque longo por cima de um botão no Android: o separador abre-o ele mesmo ao levantar o dedo. Testado pelo servidor MCP do Slint (botão direito, A3, inserir, mudar o nome, desfazer) e no tablet (toque longo e inserir).
   **Editar** (feito em 23/12/2026): as regras de seleção, grupos, copiar, colar, duplicar e alinhar passaram de `src/app/edit.rs` para `rustsimu_core::editing::selection`, e o Iced usa-as. Na aplicação Slint, o editor guarda a seleção inteira (`Editor::chosen`) além da peça das propriedades; a área de transferência fica no estado, e por isso cola-se também noutro projeto. Um dedo no vazio continua a mover a folha; o rato (`touch-finger-id` 0) faz o retângulo. Testado pelo servidor MCP do Slint (retângulo, botão do meio, Ctrl+A, C, V, D, Z) e no tablet (arrastar com o dedo).
   **Arquivo no computador** (feito em 23/12/2026, `crates/rustsimu-app/src/app/desktop.rs`): abrir, salvar como e salvar uma cópia com as janelas do sistema (`rfd`, sem bloquear a interface); no computador o projeto abre-se no próprio sítio, sem cópia (`Folders::device` distingue o Android). Preferências, recentes e cópias de recuperação ficam em `~/.local/state/rustsimu/slint` (a pasta de estado do núcleo), à parte das do Iced. Os atalhos e o pedido ao fechar a janela foram testados pelo servidor MCP do Slint; as janelas do sistema não foram vistas, porque o portal do KDE fica fora da captura.
4. **Troca:** com a lista completa, a release passa a gerar a versão Slint como `RustSimu`, com os mesmos pacotes (zip e instalador Windows, tar.gz, AppImage, deb, rpm, dmg universal) e o APK. Durante uma ou duas versões, o Iced ainda sai como "RustSimu clássico"; depois sai do repositório, com `vendor/iced_tiny_skia`. **Feito em 25/12/2026**, já sem versão clássica: o Iced saiu do repositório (ver `ROADMAP.md`); o código fica no histórico até `f282d3bf`.

## Decisões em aberto

| Decisão | Assumido até indicação em contrário |
|---|---|
| Os símbolos de instalação residencial ficam? | Sim, por enquanto |
| Exportar para FluidSIM (`.ct`) justifica a reparação? | Sim, mas só na Fase 6 |
| Que travamentos acontecem na prática? | Por identificar com o utilizador |
| O que faz uma bobina normal (9000) com o padrão "Retenção" das propriedades? Desde 24/12/2026 mostra a faixa da biestável, mas o simulador larga-a quando falta a tensão (`sim/solver.rs` trata a 9000 sem ver o `subvariant` 1), e com dois bornes não há por onde a desligar. | Adiado em 24/12/2026: fica como está. Proposta: escolher "Retenção" passa a peça a biestável (9001), com os bornes de set (A1, A2) e de reset (A3, A4) |
| A caixa "Sinalizador intermitente" das lâmpadas, com o tempo de pulso, não fazia nada na simulação. | Tirada a 24/12/2026 das duas interfaces. O piloto intermitente (9009) é uma peça própria e pisca a cada 0,5 s; ao abrir projetos antigos, a marca e o tempo são limpos |
| O contactor disjuntor (2008) aparecia em "Comandos" com um botão que a simulação ignorava. | Decidido a 24/12/2026: simula o disparo. Está em "Proteções" (armado/disparado); o clique ou um curto-circuito abrem os polos e os contactos da mesma etiqueta com a bobina alimentada, e outro clique rearma |
