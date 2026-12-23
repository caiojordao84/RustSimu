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
- Ao religar um projeto antigo, o cabo pode chegar ao borne ligeiramente na diagonal.
- Os ficheiros `.qet` já gravados com o esquema encolhido não são recuperados.
- O estado das janelas (exportar, imprimir, propriedades da folha e do projeto, textos) continua todo em `CadeSimuApp`. Fica para a Fase 7, que refaz essas janelas.

Testes em `tests/grelha_tests.rs`, que percorre o catálogo inteiro.

### Fase 4: Pneumática e hidráulica (concluída em 17/12/2026)
1. O motor pneumático passou a motor de fluidos (`MotorFluidos`), com ar e óleo em circuitos separados. O cálculo do óleo está em `crates/ct-parser/src/oleo.rs`. Um tubo que junte os dois meios fica sem pressão e é assinalado com a cor de erro.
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

Testes em `tests/fluidos_tests.rs` e `crates/ct-parser/tests/oleo.rs`.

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
     - disjuntores como no CADe_SIMU (comparação com `Projetos/CADe_S1_disjuntores-teste.cad`): o "disjuntor termomagnético" do CADe_SIMU (guardamotores 6008–6012) com punho, térmico e magnético por polo; o "disjuntor" (6000–6004) com o quadrado cheio na lâmina; diferenciais (6005, 6006) com toroide; limitadores de sobretensão (6013, 6014). A etiqueta das peças com punho passa para a esquerda do punho.
     - corrigido no leitor: os SVG feitos com a skill eram tratados como símbolos externos e normalizados; um disjuntor 1P encolhia.
     - disjuntores 6000, 6003 e 6004 encurtados para a altura padrão de 96 px (a dos contactos, botões e contactores, e a do CADe_SIMU). Os projetos guardados religam os cabos ao abrir (grelha versão 2); o arranque direto de exemplo foi ajustado.
     - skill refeita à volta da grelha: medidas padrão (unidade, módulo, alturas, zonas dos números e da etiqueta), tabela de famílias CADe_SIMU ↔ catálogo, kit `scripts/desenho.py` com os modelos aprovados e passos para mudar pinos com migração.
     - relé térmico e contactos auxiliares (6007, 8016–8019) como no CADe_SIMU: degrau térmico em cada polo e bloco à esquerda; contactos com o "Π" do rearme, tracejado e degrau térmico. O duplo e o comutador passaram a ter desenho próprio.
     - etiqueta das peças com comando à esquerda (botões, emergências, relé térmico, guardamotores, diferenciais) alinhada pela direita, a acabar antes do comando, em todas as saídas (folha, SVG/PNG, DXF).
     - nomes trocados entre as duas famílias: 6000–6004 (quadrado na lâmina) são guardamotores e 6008–6012 (punho, térmico e magnético) são disjuntores termomagnéticos. As entradas acima usam os nomes antigos. Tipos, bornes e simulação não mudaram.

Limites conhecidos:

- Exportar para `.qet` um projeto feito no RustSimu grava as nossas peças com o nosso desenho (o QElectroTech abre-as e mostra as ligações). Não passam a ser os elementos da coleção do QElectroTech, porque o programa não traz as definições `.elmt` dessa coleção. Só um ficheiro que veio do QElectroTech volta com os elementos deles.
- Não há nenhum `.qet` de outro programa em `Projetos/`: a conversão está testada com um ficheiro mínimo nos testes. Falta experimentar com um projeto real do QElectroTech.
- Na folha de prova há desenhos que merecem um olhar teu: a bomba de vácuo (PAV1) e o estrangulamento com retenção (PVS4) têm arcos soltos; alguns textos de valores sobrepõem-se ao desenho (10550, inversores).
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

### Fase 11: Android e iOS (em curso desde 21/12/2026; decidida em 20/12/2026)
Levar o RustSimu para tablets e telemóveis Android e iOS, aproveitando o código Rust que já existe.

**Porque não o Iced.** O Iced, versão 0.13, não tem suporte oficial para Android nem iOS; só há exemplos da comunidade.

**Escolha: Slint, com a licença GPLv3** (decidido em 21/12/2026), a confirmar com um protótipo. Se o protótipo falhar, a alternativa é Flutter com `flutter_rust_bridge` sobre o mesmo núcleo.
- **A favor:**
  - tudo continua em Rust, com as mesmas regras do `AGENTS.md`, os mesmos testes e o mesmo CI;
  - suporta Android e iOS (iOS desde a versão 1.12, de 2025, melhorado em 2026);
  - a mesma interface pode, mais tarde, substituir a do computador e dispensar o Iced;
  - o Slint pode usar-se com a licença GPLv3; por isso o RustSimu passou a ser GPL-3.0-or-later (ficheiro `LICENSE`, 21/12/2026), e os pacotes levam o texto da licença.
- **Riscos:**
  - o suporte a iOS ainda é recente;
  - o Slint não tem uma área de desenho livre como o canvas do Iced. A ideia é desenhar a folha com o `tiny-skia`, que já usamos, e mostrá-la como imagem.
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
2. **Protótipo Slint**, de uma a duas semanas: abrir um `.json`, ver a folha, ampliar com dois dedos, simular e carregar num botão. Primeiro em Android, depois em iPad.
   **Feito no computador em 21/12/2026** (`crates/rustsimu-mobile`, layout do mockup "Simulação Ativa" do tablet, em `Docs/mockups/`):
   - a folha é exportada pelo núcleo para SVG e desenhada com o `resvg`/`tiny-skia` só na parte visível, à resolução do ecrã; em release, no computador, exportar e desenhar leva 3 a 9 ms por imagem de 1488 × 2474 píxeis, com projetos até 250 peças (`--example tempo_de_desenho`); em depuração chega a 250 ms;
   - a nova opção `ExportOptions::simulation` do núcleo mostra os fios com tensão, os contactos e aparelhos acionados e as avarias;
   - zoom com dois dedos (`ScaleRotateGestureHandler`) ou com a roda, arrastar com um dedo, premir comandos na folha ou no painel;
   - a lista de comandos e proteções e a leitura do estado passaram para `sim::commands`, partilhada com o painel do computador.
   **APK compilado em 21/12/2026** com `packaging/android/build-apk.sh` (arm64, Android 8 ou mais recente, 23 MB, assinado com uma chave de testes). Leva `symbols_qet/`, copiado para a área privada da aplicação no primeiro arranque.
   **Testado num tablet Android 16 (1440 × 2200) em 21/12/2026:** arranca em 2,5 s na primeira vez e em 0,9 s depois; arrastar, tocar num botão da folha e simular funcionam; cada imagem da partida direta levou 25 a 76 ms (três leituras, com a bateria a 1 %), acima dos 40 ms de um passo em alguns casos.
   **Atraso nos gestos:** o utilizador achou o arrastar e o zoom muito lentos no tablet e no telefone. A folha era redesenhada na thread da interface a cada movimento (20 a 22 imagens por segundo no tablet). Agora o gesto só move e estica as imagens que já existem, o desenho corre noutra thread (`worker.rs`) e os textos ficam guardados já interpretados: num passo da simulação, interpretar a folha passou de 58 para 7 ms (44 peças) e de 108 para 9 ms (250 peças), e desenhá-la leva 22 a 30 ms, tudo fora da interface.
   O utilizador confirmou que ficou fluido: no tablet, o arrastar passou para 69 a 113 imagens por segundo.
   **Abrir projetos:** o menu "Projetos" abre ficheiros do aparelho com o seletor do Android (`RustSimuActivity.java`, `picker.rs`), guarda uma cópia na área privada e lista os já abertos. Projetos com várias folhas têm separadores e simulam todas as folhas juntas. No computador, `cargo run -p rustsimu-mobile -- pasta/` mostra os projetos dessa pasta.
   **Layout de telemóvel:** no mesmo APK; decide a largura da janela, não o aparelho. Abaixo de 600 px, os comandos ficam por baixo da folha durante a simulação; abaixo de 500 px de altura (telemóvel deitado), as barras de cima juntam-se numa. Em ecrãs pequenos a vista ajusta-se ao desenho, e o botão de ajustar alterna com a folha inteira. Para experimentar no computador: `RUSTSIMU_JANELA=390x844`. O utilizador confirmou-o no telefone em 21/12/2026: reage bem e os botões estão no tamanho certo.
   **Edição, peças, lista e comandos de todas as folhas** (21/12/2026), testados no tablet; no tamanho de telemóvel, só no computador:
   - **Comandos do projeto inteiro ao simular**, agrupados por folha, sem mudar a folha à vista. Caso de aceitação confirmado no tablet: na "Prensa Eletro-hidráulica", com a folha "Hidráulica" à vista, ligar o -Q1, premir o -S1 e o -S2 leva o cilindro a 100 %.
   - **Edição:** Selecionar (um toque seleciona; arrastar o que está selecionado move-o com os fios), Fio e Tubo (arrastar de borne a borne ou tocar num e noutro, com escolha do tipo), Texto, desfazer e refazer (50 passos, em todas as folhas), rodar, espelhar, apagar, nova folha.
   - **Peças:** a biblioteca por domínio e grupo, as peças usadas e a procura, também nos símbolos do QElectroTech.
   - **Lista:** modelo, marca, preço, linhas manuais, moeda, total e exportação em CSV.
   - **Gravação:** em `.json` ou `.toml`; um `.cad` ou `.qet` passa para um `.toml` novo, o formato base, para não perder nada. Trocar de projeto com alterações por salvar pergunta primeiro. No Android há uma cópia de recuperação a cada 3 s e "Salvar no aparelho…" põe um `.toml` na pasta que o utilizador escolher. Não há exportação para outros formatos: tornaria a aplicação mais pesada.
   - **Folha escura e tema claro:** segue o tema do aparelho até o utilizador o trocar no menu "Projetos". As cores da folha são convertidas em `sheet.rs`.
   - A lógica da edição e da biblioteca saiu da interface Iced para `rustsimu_core::editing` e `rustsimu_core::library`: os dois programas usam as mesmas regras.

   **Primeiros testes do utilizador** (21/12/2026), o que mudou:
   - **Formato base `.toml`**, também por omissão no programa do computador. Um `.json` aberto continua a ser gravado em `.json`.
   - **Propriedades:** dois toques, o dedo parado meio segundo ou o lápis abrem o painel do elemento. No tablet deitado fica à direita; na vertical, sobre a biblioteca; no telefone, no lugar da folha. Fecha no X ou ao tocar na folha. Edita nome, função, valor, bornes e numerações normalizadas, temporizadores, sensores, atuadores, fontes de ar, válvulas configuráveis, lâmpadas, fios, textos e os dados da lista de peças. Um segundo separador mostra os contactos e as ligações, com "Ir". As regras estão em `rustsimu_core::properties`, usadas pelos dois programas.
   - **Cores dos condutores** ligadas por omissão, iguais às do computador (`WireInk` em `export.rs`). Desligam-se no menu "Projetos" da aplicação e em "Ver" no computador (preferência `plain_wires`).
   - **Exemplos:** os tubos da prensa passaram a tubos de óleo e o segundo motor de "Exemplo Desconexão" a M2. `tests/exemplos_tests.rs` não deixa repetir TAGs nos exemplos; fica de fora "Ligação três motores", com três relés térmicos F7 para um só contacto.

   **Línguas:** a aplicação usa o mesmo catálogo do computador (pt-BR, pt-PT, es, en). Na primeira abertura, os dois seguem a língua do sistema (inglês se não for nenhuma das quatro); a escolhida no menu fica guardada. `crates/rustsimu-mobile/tests/traducao.rs` falha se um texto ficar fora do catálogo.

   **Falta (depois):** apagar e mudar o nome de projetos e folhas; selecionar várias peças; o iPad.

   **TAGs repetidas entre folhas:** decidido em 21/12/2026 que são cuidado de quem desenha. O programa não avisa nem corrige, até os testadores o pedirem.
3. **Decidir** entre Slint e Flutter com base no protótipo.
4. **Primeira versão para tablet.** O telemóvel também edita, com o mesmo programa e os ecrãs dos mockups.

**Requisitos das lojas** (vêm do conhecimento de 2025 e não foram verificados; confirmar antes de criar as contas):
- iOS: conta Apple Developer, 99 USD por ano. Assinar e publicar exige um Mac ou o runner macOS do GitHub, que o CI já usa.
- Android: conta Google Play, 25 USD pagos uma vez.
  - As contas pessoais novas fazem um teste fechado com 12 pessoas durante 14 dias antes de publicar.
  - A Google anunciou que, a partir de 2026, o Brasil é um dos primeiros países onde um APK instalado fora da Play Store tem de vir de um programador verificado.

## Decisões em aberto

| Decisão | Assumido até indicação em contrário |
|---|---|
| Os símbolos de instalação residencial ficam? | Sim, por enquanto |
| Exportar para FluidSIM (`.ct`) justifica a reparação? | Sim, mas só na Fase 6 |
| Que travamentos acontecem na prática? | Por identificar com o utilizador |
