# TODO List Master de Paridade CADe_SIMU (Ghidra RE) vs. RustSimu

> Documento histórico. Lógica digital, Ladder, GRAFCET, CLP, Arduino e `PC_SIMU` saíram do programa em 17/12/2026; ver `Docs/Plano-Reconstrucao.md`.

Documento de engenharia reversa e plano de execução para levar o **RustSimu (`cade-simu-rs`)** à paridade funcional próxima a 100% com o **CADe_SIMU original** (v4.0 e V4.2).

Escopo estrito desta lista: **exclusivamente funções, símbolos, diálogos, protocolos, comportamento de simulação e formatos nativos do CADe_SIMU original**, **excluindo os desenhos pictóricos 2D e 3D** (Barras 17 e 18 e alternadores visuais 2D/3D), conforme decisão do projeto. Todos os componentes (incluindo CLPs, Arduino UNO, Módulo Relé, Detectores e Atuadores) utilizam representação simbólica esquemática padronizada no grid `6.0 u` / `3.0 u`, mantendo leitura/gravação lossless do campo `subvariant` em `.cad`. Extensões exclusivas do RustSimu (Festo FluidSIM `.ct`, QElectroTech `.qet`, extras JSON/TOML) permanecem isoladas e serão revisitadas apenas após o fechamento desta paridade.

---

## 1. Metadados dos Binários Analisados no Ghidra (v4.0 vs. v4.2)

| Artefato | Versão / Função | Tamanho (bytes) | SHA-256 | Projeto Ghidra 12.1.4 |
| :--- | :--- | :---: | :--- | :--- |
| `CADe_SIMU.exe` | CADe_SIMU 4.0 (VC++ 6.0 MFC Debug, `MFC42D.DLL`, `MSVCRTD.DLL`) | `46.837.813` | `7638945f4c21d24206d791f223233085e5c0508c591d3e6102e496b45769a527` | `7638945f4c21d242-f2dfab6faedc84f0` |
| `CADe_SIMU_V4.2.exe` | CADe_SIMU V4.2 (VC++ 6.0 MFC Debug) | `40.394.805` | `07df299e6892c2f1b6a66d19f96b1dce13523ced14d4f7807076f730680a4ffd` | `07df299e6892c2f1-f2dfab6faedc84f0` |
| `libnodave.dll` | Biblioteca nativa de comunicação Siemens S7 ISO-on-TCP (porta `102` / `0x66`) | — | — | Importada por `CADe_SIMU.exe` |

### 1.1 Comparação Binária Direta 4.0 vs. V4.2 no Ghidra
* Total de funções no banco de dados: **4.961** (**3.877 funções locais** com corpo compilado).
* **3.871 de 3.877 funções** têm tamanho exatamente idêntico entre 4.0 e V4.2.
* Diferem apenas **6 funções**:

| Índice | Endereço v4.0 | Tamanho v4.0 | Endereço v4.2 | Tamanho v4.2 | Papel / Módulo |
| :---: | :---: | :---: | :---: | :---: | :--- |
| `idx=340` | `0x0045fe10` | `194.592` | `0x0045fe10` | `194.549` | `CCADe_SIMUView::OnLButtonUp` (`CADe_SIMUView.cpp`) — inserção e defaults |
| `idx=685` | `0x004ac380` | `14.615` | `0x004ac380` | `15.114` | Rotina auxiliar de `CADe_SIMUView.cpp` |
| `idx=813` | `0x005e2d10` | `11.188` | `0x005e2f60` | `11.428` | Desenho / tratamento de bloco em `CADe_SIMUView.cpp` |
| `idx=814` | `0x005e64e0` | `10.990` | `0x005e6730` | `11.230` | Desenho / tratamento de bloco em `CADe_SIMUView.cpp` |
| `idx=1515` | `0x0087aca0` | `40.219` | `0x0087aef0` | `36.170` | `Editar.cpp` — inicialização do diálogo de edição e vistas 2D/3D |
| `idx=1528` | `0x00886680` | `5.635` | `0x008868f0` | `5.585` | `Editar.cpp::OnOK` — persistência de parâmetros e variantes visuais |

### 1.2 Os 42 Módulos C++ Originais (`E:\C++\CADe_SIMU\*.cpp`)
Mapeados via xrefs de asserções MFC Debug:
`ACCION_GRAFCET.cpp` (`0x00b80730`), `ARR_ELE.cpp` (`0x00b8075c`), `CADe_SIMU.cpp` (`0x00b80780`), `CADe_SIMUDoc.cpp` (`0x00b807ac`), `CADe_SIMUView.cpp` (`0x00b807d8`, 466 funções), `Cajetin.cpp` (`0x00b80d7c`), `Cdib.cpp` (`0x00b6eccc`), `ChildFrm.cpp` (`0x00b80de8`), `Clave.cpp` (`0x00b80e0c`), `Configuracion.cpp` (`0x00b80e2c`), `Dibujo.cpp` (`0x00b80e58`), `Editar.cpp` (`0x00b80e7c`), `Editar1.cpp` (`0x00b80ea0`), `EDITAR_ARDUINO.cpp` (`0x00b80ec4`), `Editar_Cable.cpp` (`0x00b80ef0`), `Editar_CNT_BIN.cpp` (`0x00b80f18`), `Editar_contador.cpp` (`0x00b80f44`), `Editar_DI_DO.cpp` (`0x00b80f70`), `Editar_IN.cpp` (`0x00b80f98`), `Editar_Logo.cpp` (`0x00b80fc0`), `Editar_MPP1.cpp` (`0x00b80fe8`), `Editar_NA_NC.cpp` (`0x00b81010`), `Editar_Neuma.cpp` (`0x00b81038`), `Editar_OUT.cpp` (`0x00b81060`), `EDITAR_PLC.cpp` (`0x00b81088`), `Editar_var1.cpp` (`0x00b810b0`), `Editar_var2.cpp` (`0x00b810d8`), `Interruptor_horario.cpp` (`0x00b81100`), `Librerias.cpp` (`0x00b81134`), `MainFrm.cpp` (`0x00b81164`), `Numerico.cpp` (`0x00b81188`), `Pilotos.cpp` (`0x00b811ac`), `Presenta.cpp` (`0x00b811d0`), `Sim_Texto.cpp` (`0x00b811f4`), `Simbolo.cpp` (`0x00b8121c`), `SIMBOLOS.CPP` (`0x00b81248`), `Temporiza.cpp` (`0x00b8126c`), `Temporiza1.cpp` (`0x00b81294`), `Texto.cpp` (`0x00b812bc`), `TRANSICION_GRAFCET.cpp` (`0x00b812dc`), `Var_con1.cpp` (`0x00b8130c`), `var_con2.cpp` (`0x00b81330`).

> **Nota sobre `Clave.cpp` (`DLG 205`, `0x00b80e0c`):** No original, restringe simulação e salvamento atrás de chave numérica. Propositalmente **não** é replicado no RustSimu (o editor e simulador operam sempre desbloqueados).

---

## 2. Mapa de Pontos de Memória do Ghidra (Referência Permanente)

Toda implementação nas Fases 0 a 6 deve consultar estes endereços para validar semântica, persistência e estados internos.

### 2.1 Variáveis Globais (`DAT_00...` — Endereços Base v4.0)

| Endereço | Tipo / Valores | Significado no Binário |
| :--- | :--- | :--- |
| `DAT_00bd9670` | `int` (`m_tipo`) | Ferramenta / símbolo ativo para inserção (ex.: `0`=Seleção, `1..9`=Gráficos/Imagem, `1000..10550`=Componentes) |
| `DAT_00bd9674` | `int` | Sub-tipo auxiliar de inserção (usado em GRAFCET `0x277d`/`0x277e` divergência/convergência `"O"`) |
| `DAT_00bd966c` | `int` (`0`/`1`) | Flag de seleção/edição em curso no canvas |
| `DAT_00bd95fc` | `int` (`0..20`) | Sub-variante visual do componente *(referência RE — fora de escopo: vistas 2D/3D removidas; preservar valor em `.cad`)* |
| `DAT_00b80800` | `int` (`0`/`1`/`2`) | Modo global de visualização no original: `0`=Símbolo (`0x8251`), `1`=2D (`0x824F`), `2`=3D (`0x8250`) *(referência RE — fora de escopo: 2D/3D removidos)* |
| `DAT_00b807fc` | `int` (`0`/`1`/`2`) | Tamanho global 2D/3D no original (`0x8253..0x8255`) *(referência RE — fora de escopo: 2D/3D removidos)* |
| `DAT_00b80804` | `int` | Velocidade de simulação (`sim_speed`): `period_ms = 1000 - DAT_00b80804 * 18` (`0x008691f0`, piso `1 ms`) |
| `DAT_00b816c8` | `int` (`0`/`1`) | Modo multi-documento: `0`=`Simular documento` (`0x8151`), `1`=`Simular todos los documentos` (`0x8152`) |
| `DAT_00b816c4` | `int` (`0`/`1`) | Flag global de simulação multi-documento em execução (`0x0043e920`, `0x008691f0`) |
| `DAT_00b816c0` | `int` (`0`/`1`) | Flag de aviso de limite (> `150` / `0x96` elementos em `0x008691f0`) |
| `DAT_00bd9588` | `int` (`0`/`1`) | Modo cabo de cor livre (`0`=cabo fase padrão `0x8074`, `1`=cabo cor `0x81CD`) |
| `DAT_00bd958c` | `int` (`0..3`) | Espessura ativa do traço (`0x81CF..0x81D2` e `0x8244..0x8247`) |
| `DAT_00bd9580` | `int` (`0..4`) | Idioma ativo: `0`=ES, `1`=EN, `2`=IT, `3`=FR, `4`=PT |
| `DAT_00bd9658` | `int` (`0`/`1`) | Flag de redesenho de grade (`Rejilla` `0x8009`) |
| `DAT_00bd9668` | `int` | Índice/contador de imagens BMP carregadas via `Cdib.cpp` (`0x004338f0`) |
| `DAT_00bd9420` | `char[]` | Buffer de caminho do arquivo de imagem importada em `0x004338f0` |
| `DAT_00bd9474` | `char[]` | Buffer auxiliar associado ao item de imagem BMP em `0x004338f0` |
| `DAT_00bd94a8` | `int` | Flag de abertura de diálogo de texto em `OnLButtonDblClk` (`0x00444030`) |
| `DAT_00bd94a4` | `void*` | Verificação de estado/chave antes de iniciar simulação (`0x0043d540`) |
| `DAT_00bd9510..00bd9544` | `int` | Buffers de transferência de `Configuracion.cpp` (`DLG 130` em `0x00434680`): dimensões, formato, grade, espessura, cor, `sim_speed`, `auto_number`, `displace_lines` |
| `DAT_00bd95ac..00bd95bc` | `int` | Buffers complementares de `Configuracion.cpp` (`+200..+0xd8` em `0x00434680`) |
| `DAT_00bd94b0..00bd950c` | `int/CString` | Buffers de transferência de `Cajetin.cpp` (`DLG 204` em `0x004389c0`): 10 campos de texto (`+0xdc..+0x100` <-> `DAT_00bd94e8..00bd950c`) e 14 flags (`+0x104..+0x138` <-> `DAT_00bd94b0..00bd94e4`) |
| `DAT_00bd95cc` | `int` | Código `tipo` sendo editado em `Editar.cpp` (`0x00886680`) |
| `DAT_00bd95d0..00bd9608` | `int/CString` | Buffers de transferência de propriedades em `Editar.cpp` (`0x00444030`, `0x00886680`) |
| `DAT_00bd9548..00bd9554` | `int` | Controle de fechamento de documentos MDI (`0x00409930`, `0x0086dd20`, `0x0086e020`) |
| `DAT_00bd9594`, `00bd9598` | `int` | Flag MRU (`Recent File List` `0xE110..0xE113`) e contador de documentos abertos |
| `DAT_00bd955c` | `int*` | Ponteiro para janela auxiliar/painel ativo encerrado em `Stop` (`0x0043e920`) |
| `DAT_00bd9560`, `00bd9564` | `int/HANDLE` | Socket TCP aberto em `openSocket(0x66, ip)` (`libnodave` porta `102`) em `0x0086e470` |
| `DAT_00bd956c` | `void*` | Ponteiro `daveInterface` (`daveNewInterface(..., 0, 0x7a, 2)`) |
| `DAT_00bd9568`, `00bd9578` | `void*` | Ponteiro `daveConnection` (`daveNewConnection(..., 0, 1, 0)`) |
| `DAT_00bd9660..00bd9664`, `00bd9680..00bd9694` | `int` | Estados e flags da conexão S7 ISO-on-TCP (resetados em `Simular` `0x0043d540` e `Stop` `0x0043e920`) |
| `DAT_00b8083c` | `int` (`1..4`) | Porta serial selecionada (`COM1..COM4`) para Arduino em `0x008706c0` |
| `DAT_00b8acfc` | `HANDLE` | Handle Win32 serial aberta (`CreateFileA`, `GENERIC_READ|WRITE`, overlapped `0x40000000`) |
| `DAT_00bd9698` | `int` (`0`/`1`) | Baud rate Arduino: `0`=`9600` (`0x2580`), `1`=`19200` (`0x4b00`), `Parity=2` (Even), `ByteSize=8`, `StopBits=0` (1 stop bit) |
| `DAT_00be9264` | `int` | Posição de scroll/controle manipulada em `0x00877ce0` |

### 2.2 Offsets Conhecidos das Estruturas Internas (`CCADe_SIMUDoc` / `CCADe_SIMUView`)

Capacidade fixa no binário original: até `2000` (`0x7D0`) itens por documento, armazenados em arrays paralelos (stride `4` bytes para `int`, `2` bytes ou `0x0f` bytes para flags/potenciais):

| Estrutura + Offset | Tipo | Significado Verificado no Ghidra |
| :--- | :--- | :--- |
| `obj + 0x58..+0x64` | `double/int` | Parâmetros de zoom/viewport (`0x00439650..0x0043a9b0`) |
| `obj + 0x68`, `+0x6c` | `int` (`0..1000`) | Largura/altura personalizada da folha (`0x00434680`) |
| `obj + 0x80` | `int` | Flag de exibição de grade/cursor no view (`0x0043b400`, `0x00450fd0`, `0x0049b6d0`) |
| `obj + 0x88..+0xd8` | `int[]` | Parâmetros de configuração persistidos no documento (`0x00434680`) |
| `obj + 0xdc..+0x100` | `CString[10]` | Campos de texto do Cajetín (10 campos: data, desenhado, verificado, entidade, título, subtítulo, folha, arquivo, etc. — `0x004389c0`) |
| `obj + 0x104..+0x138` | `int[14]` | Os 14 flags booleanos do Cajetín/Visualização (`0x004389c0`) |
| `doc + 0x13c + idx*4` | `CDib*[]` | Ponteiros `CDib` das imagens BMP importadas (`0x004338f0`) |
| `view + 0xb0` | `int` | Modo/flag de colagem (`Paste` `0x00437100`) |
| `view + 0xb4` | `int` | Índice do item selecionado sob duplo-clique (`0x00444030`) |
| `view + 0xb8` | `int` | Flag documento pronto/editável (`0x00437f70`, `0x008706c0`) |
| `view + 0xbc` | `int` (`0..2000`) | Contador total de elementos no documento (`m_numObjetos`) |
| `view + 0xc0` | `int` | Iterador / índice corrente do loop de elementos (`0x0043d540`, `0x004a6860`) |
| `view + 0xe4 + i*4` | `int[]` | ID do item `i` (`0x004338f0`) |
| `view + 0x2024 + i*4` | `int[]` | Código `tipo` do item `i` (`1..9`, `1000..10550`) |
| `view + 0x5ea4 + i*4` | `int[]` | Coordenada / atributo `x1` / flag geométrica (`0x004338f0`) |
| `view + 0x7de4 + i*4` | `int[]` | Coordenada / atributo `y1` (`0x004338f0`) |
| `view + 0x9d24 + i*4` | `int[]` | Coordenada `x2` (largura/posição BMP em `0x004338f0`) |
| `view + 0xbc64 + i*4` | `int[]` | Coordenada `y2` (altura/posição BMP em `0x004338f0`) |
| `view + 0x158a4 + i*4` | `int[]` (`0`/`1`) | Flag de item deletado / marcado para Undo-Redo (`0x00437f70`, `0x00438030`) |
| `view + 0x177e4 + i*4` | `int[]` | Sub-variante visual 2D/3D do item `i`, ou índice do array de imagem `DAT_00bd9668`, ou tipo de contador 4 bits (`0x004a5cb0..0x004a7360`) |
| `view + 0x19724 + i*4` | `int[]` | Atributo textual/propriedade 1 lido em `0x00444030` |
| `view + 0x1b664 + i*4` | `int[]` | Atributo textual/propriedade 2 lido em `0x00444030` |
| `view + 0x1d5a4 + i*4` | `int[]` | Atributo de cor/parâmetro 1 lido em `0x00444030` |
| `view + 0x23364 + i*4` | `int[]` | Atributo estendido lido em `0x00444030` |
| `view + 0x2eee4..0x32d64 + i*4` | `int[]` | Três arrays de estado de runtime limpos em `Stop` (`0x0043e920`) |
| `view + 0x69864 + k*4` | `char*[]` | Strings de endereço IP dos CLPs S7 (`0x0086e470`) |
| `view + 0x6b7a4 + i*4` | `int[]` | Acumulador/estado de temporizador ou runtime do item `i` (`0x0043d540`) |
| `view + 0x7156c + i*0x0f` | `char[15]` | Estado/potencial de até 15 terminais do item `i` (inicializado em `'0'`/`0x30` em `0x0043d540`, `0x008691f0`) |
| `view + 0x78a9c..0x8a3dc + i*4` | `int[10][]` | 10 arrays de runtime por componente (contagens, ângulo, curso, etc., zerados em `0x0043d540` e `0x0043e920`) |
| `view + 0x8e25c..0x9bd1c + i*2` | `char[][2]` | 15+ arrays de flag por pino (`"0"` / `"*"` em `0x0043d540`, `0x0043e920`, `0x008691f0`) |
| `view + 0x9fb9c + i*4` | `int[]` | Estado ativo booleano/numérico do item `i` durante simulação (`0x0043d540`) |
| `view + 0xa1adc` | `COLORREF` | Cor ativa selecionada na barra de cores (`0x802B..0x8037`) |
| `view + 0xa1b14` | `int` (`0..7`) | Orientação/rotação/espelhamento do cursor de inserção (`0x8088..0x808C`) |
| `view + 0xa1b24` | `UINT` | Última tecla (`0x2e`=Delete, `0x1b`=Escape em `0x0049b410`) |
| `view + 0xa1b60` | `int` (`0`/`1`) | Flag de simulação rodando na view (`0x0043d540`, `0x0043e920`, `0x008691f0`) |
| `view + 0xa1b64` | `int` (`0`/`1`) | Flag de simulação pausada (`0x80CE` em `0x0043ec60`) |
| `view + 0xa1b68`, `+0xa1b6c` | `int` (`0`/`1`) | Flags de modo `Paso a Paso` (`0x80CF` em `0x0043ecf0`) |
| `view + 0xa1b70` | `int` (`0`/`1`) | Flag de conexão serial Arduino ativa (`0x008706c0`) |

### 2.3 Funções e Mega-Funções de Referência no Ghidra (v4.0)

| Endereço | Tamanho | Módulo / Papel Exato |
| :--- | :---: | :--- |
| `0x00408ef0` | `1.837` | `CADe_SIMUDoc.cpp` — serialização e gerenciamento de documento |
| `0x0040d2b0` | `95.763` | `CADe_SIMUView::OnDraw` / renderização principal e simulação integrada (339 callees) |
| `0x0042c290` | `16.894` | Abertura e parser completo do arquivo `.cad` + carregamento de `CDib` |
| `0x004315f0` | `3.412` | `Save` `.cad` — format strings exactas `*%d*%d#...`, settings `*%d*...&&&`, cajetín |
| `0x00432710` | `3.652` | `Save As` `.cad` |
| `0x004338f0` | `799` | `Importar imagen` (`0x8110`) — cria item gráfico `tipo = 9` via `Cdib.cpp` |
| `0x00433d70` | `1.848` | `Exportar imagen` (`0x8111`) — exporta região do canvas para `.bmp` |
| `0x00434680` | `1.703` | `Configuración` (`0x8010`, `DLG 130`) — lê/grava 17 parâmetros no documento |
| `0x00434fc0` / `0x004360e0` / `0x00437100` | `3.498 / 3.303 / 2.953` | `Cortar` (`0xE123`), `Copiar` (`0xE122`), `Pegar` (`0xE125`) |
| `0x00437f70` / `0x00438030` / `0x00438110` | `148 / 173 / 1.769` | `Deshacer` (`0xE12B`), `Rehacer` (`0xE12C`), `Seleccionar todo` (`0x80CD`) |
| `0x004389c0` | `990` | `Cajetín` (`0x80DD`, `DLG 204`) — 10 strings e 14 flags |
| `0x00439010..0x00439410` | `91..201` | Ferramentas gráficas: `0`=Redibujar, `1`=Linha, `2`=Retângulo, `3`=Elipse, `4`=Retângulo colorido, `5`=Elipse colorida, `6`=Balde relleno, `7`=Cor, Texto |
| `0x00439650..0x0043b400` | `152..1.925` | `Zoom anterior` (`0x8003`), `Zoom normal` (`0x8004`), `Zoom +` (`0x8005`), `Zoom -` (`0x800A`), `Zoom Ventana` (`0x8007`), `Zoom todo` (`0x8008`), `Rejilla` (`0x8009`) |
| `0x0043b4c0..0x0043cd20` | `1.661` cada | `Girar izquierda` (`0x8088`), `Girar derecha` (`0x8089`), `Espejo horizontal` (`0x808B`), `Espejo vertical` (`0x808C`) |
| `0x0043d540` | `4.069` | `Simulación` (`0x80CB`) — inicializa arrays runtime e dispara simulação |
| `0x0043e920` / `0x0043ec60` / `0x0043ecf0` / `0x0043ed70` / `0x0043edd0` | `58..665` | `Stop` (`0x80CC`), `Pausa` (`0x80CE`), `Paso a Paso` (`0x80CF`), `Simular documento` (`0x8151`), `Simular todos los documentos` (`0x8152`) |
| `0x0043ee20` / `0x00451460` / `0x0045fe10` | `16.804 / 47.668 / 194.592` | `OnLButtonDown`, `OnMouseMove`, `OnLButtonUp` (inserção, cabeamento 3F, defaults de pinos e rótulos) |
| `0x00444030` | `32.138` | `OnLButtonDblClk` — dispatcher para todos os diálogos `Editar*.cpp` |
| `0x0049c010..0x004a8c20` | `46..3.834` | Setters `DAT_00bd9670` de todas as 19 barras e alternadores `2D/3D/Símbolo` (`0x0049fe30`, `0x004a1080`, `0x004a2340`, `0x004a3570`) |
| `0x006f68c0` / `0x006fb390` | `15.319 / 15.981` | Tabelas de troca E/S `PC_SIMU` (`10200` Entradas / `10201` Saídas) + protocolo de Clipboard |
| `0x007001a0` | `35.859` | Cartões genéricos PLC (`10204..10208`) |
| `0x0070b0c0` / `0x007167b0` | `37.460 / 23.148` | `LOGO_8` (`10202`) e `LOGO_IO` (`10214`) — vistas `SIM/FOT/3D` |
| `0x0071d8c0` / `0x0072b920` | `45.948 / 35.043` | `S7_1200` (`10203`) e `S7_1200_IO` (`10215`) |
| `0x00738160` / `0x0074f5f0` / `0x00754fd0` | `70.637 / 18.396 / 24.128` | `S7_1500` (`10209`, `10210`) e `ET_200` (`10211..10213`) |
| `0x0075c5a0` | `42.180` | `ARDUINO_UNO` (`10220`) — vistas `2D/SIM/3D` e mapeamento de pinos |
| `0x00770020..0x0082d570` | `29.224..88.214` | Motor gráfico e cinemático dos atuadores pneumáticos (`10500..10509`) e atuador linear (`10550`) |
| `0x00840f40` / `0x008462f0` | `— / 45.156` | Despachante de primitivas e parser vetorial (`LINE`, `POLI`, `ELIP`, `ARCO`, `TEXT`) — 284 callers |
| `0x008691f0` | `2.154` | `WM_TIMER` — loop de simulação controlado por `DAT_00b80804` (`1000 - speed * 18` ms) |
| `0x0086e470` / `0x0086f450` | `487 / 3.769` | Conexão TCP S7 porta `102` e ciclo de leitura/escrita `libnodave.dll` |
| `0x008706c0` / `0x00871660` | `1.617 / —` | Abertura `COM1..COM4` (`9600`/`19200` baud `8E1`) e protocolo serial Arduino UNO |
| `0x00874ca0` / `0x00875530` | `429 / 341` | `Cdib.cpp` — carga, leitura e desenho de DIB/BMP (`tipo = 9`) |
| `0x0087aca0` / `0x00886680` | `40.219 / 5.635` | `Editar.cpp` — diálogo principal de propriedades e `OnOK` |
| `0x008aa1b0` / `0x008ab4a0` | `1.561 / 1.041` | `Librerias.cpp` — leitura de `LIBRERIAS.CFG` e validação `"No es una librerias CADe_SIMU"` (`%s.lib`). `LIBRERIAS.CFG` é `CADe_SIMU*<lib1>*<lib2>*#` em CP-1252, com 20 bibliotecas no máximo e 20 símbolos em cada uma (`0x008aa3b8`, `cmp $0x14, 0xbe93a0`); o cabeçalho confere-se em `0x008aa4d2..0x008ab649`. O leitor que o RustSimu teve (`lib_format.rs`) está no histórico do git até `f282d3bf` |
| `0x008b50c0` / `0x008b6350` | `3.136 / 2.243` | `Simbolo.cpp` — editor visual de símbolos customizados (grade e primitivas) |
| `0x008b8a20` | `25.138` | Biblioteca vetorial 2D/3D de detectores (`DET_*`, `FINAL_CARRERA_*`, `FOTO_*`) e `HUSILLO_2/3` |
| `0x008ccec0` / `0x008cd5b0` | `183 / 183` | Popups de controle deslizante em tempo real para Variador CA (`DLG 220`) e Variador CC (`DLG 222`) |

### 2.4 Catálogo Completo de Diálogos `RT_DIALOG` (`DLG 100..282`)

| ID | Título Original | Controles Principais | Equivalente Alvo RustSimu |
| :---: | :--- | :--- | :--- |
| `DLG 100` | Sobre CADe_SIMU | Versão, links WEB/Ajuda (`1126`, `1127`) | Modal Sobre / Ajuda |
| `DLG 130` | Configuração (`0x00434680`) | Formatos (`A4 V/H`, `A3 F1/F2`, `Personalizado`), Cajetín (`Nenhum`, `Caixa 1/2`), `Esboço`, `Referências`, `Cor`, `SimSpeed`, `AutoNumber`, `DisplaceLines` | Modal Configurações da Folha |
| `DLG 132` | Librerías (`Librerias.cpp`) | Listas Librería/Símbolo (`1006`, `1007`), Nova/Excluir Librería, Novo/Editar/Borrar Símbolo (`1008..1012`) | Gerenciador de Bibliotecas `.lib` |
| `DLG 133` | Editar símbolo (`Simbolo.cpp`) | Dimensões (`1009..1012`), Zoom (`1020`), ferramentas `LINEA`, `ELIPSE`, `ARCO`, `RELLENO`, `NUMERO`, `TEXTO` (`1013..1019`), `Forzado de coordenadas` (`1023`) | Modal Editor de Símbolo `.lib` |
| `DLG 155` | Numérico (`Numerico.cpp`) | Orientação Horizontal/Vertical (`1037`, `1036`), texto/valor (`1038`) | Editor de Numérico/Display |
| `DLG 157` / `158` | Texto (`Texto.cpp`) | Orientação, conteúdo (`1040`), botão Fonte (`1042`) | Modal Editor de Texto (`tipo = 8`) |
| `DLG 195` | Editar (`Editar.cpp`) | Tag, função, até 9 conexões com checkboxes de visibilidade (`1043..1052`, `1006..1012`) | Painel/Modal Propriedades padrão |
| `DLG 204` | Cajetín (`Cajetin.cpp`) | 10 campos texto (`1056..1068`), 14 checkboxes visualização (`view_flags`), alinhamento | Modal Legenda / Cajetín |
| `DLG 205` | Chave de Acesso (`Clave.cpp`) | Teclado numérico PIN (`1071`, `1117..1126`) | Não replicar (trava legada omitida) |
| `DLG 206` | Diálogo auxiliar | Confirmação simples | — |
| `DLG 208` | Indicador color (`Pilotos.cpp`) | Cor (`1072..1075`: Verde/Vermelho/Amarelo/Azul), tag, conexões `1..2`, visualizar | Propriedades Piloto / LED |
| `DLG 209` | Temporizadores (`Temporiza.cpp`) | Valor numérico + escala `x 1 Seg` (`1077`), `x 10 Seg` (`1078`), `x 60 Seg` (`1079`) | Propriedades Temporizador |
| `DLG 210` | Editar Detectores | Modo PNP/NPN/2 fios, lógica NA/NC, conexões | Propriedades Barra 9 Detectores |
| `DLG 211` | Editar Variador velocidad (`Editar_var1.cpp`) | Parâmetros VFD CA/CC, velocidade 1..4, rampas, pinos | Propriedades Variador CA/CC |
| `DLG 220` | Variador de velocidade AC (`Var_con1.cpp`) | `Slider1` (`1081`) + visor `Hz` (`1091`) | Popup flutuante ao vivo na simulação |
| `DLG 221` | Editar (`Pilotos.cpp` botão) | Cor e ação de botão de painel (`8023`) + até 3 conexões | Propriedades Botão Simulável |
| `DLG 222` | Variador de velocidade DC (`var_con2.cpp`) | `Slider1` (`1081`) + visor `V` (`1091`) | Popup flutuante ao vivo na simulação |
| `DLG 223` / `280` | Gráfico | Campo e botão `Cargar imagen` / `Enviar Imagem` (`1099`, `1100`) | Inserção de Imagem / BMP |
| `DLG 224` | Editar | Campos de edição multi-conexão para elementos de potência/motores | Propriedades Motor/Contator |
| `DLG 234` | EDITAR Ação GRAFCET (`ACCION_GRAFCET.cpp`) | Qualificadores `C/S/R/D/L`, tempos `Retardo (D)` (`1104..1106`) e `Tiempo limitado (L)` (`1077..1079`) | Propriedades Ação GRAFCET (`10103`) |
| `DLG 236` | Editar | Variante 8 conexões para contatores/chaves auxiliares | Propriedades auxiliares |
| `DLG 237` | Editar Interruptor Horário (`Interruptor_horario.cpp`) | Dias Seg–Dom (`1056..1062`), horários ON/OFF | Propriedades Interruptor Horário (`9014`) |
| `DLG 240` | Editar Transição GRAFCET (`TRANSICION_GRAFCET.cpp`) | Expressão (`1115`) + botões operadores `*`, `+`, `_`, `(`, `)`, `FP`, `FN` (`1116..1122`) | Propriedades Transição GRAFCET (`10102`) |
| `DLG 241` / `242` | Editar Entrada/Saída `PC_SIMU` (`Editar_IN/OUT.cpp`) | Tag + variáveis `Variável 1..8` (`1118..1125`) mapeadas em bytes E/S | Propriedades Blocos `10200` / `10201` |
| `DLG 243` | Contador / Temporizador (`Editar_contador.cpp` / `Temporiza1.cpp`) | Valor de preset / temporização ON e escalas `x1/x10/x60` (`1077..1079`) | Propriedades Contador `9016` / `TON+TOF` `9006` |
| `DLG 244` | Editar gráfica/cabo | Cor (`1133`) e espessuras `Tamanho 1..4` (`1135..1138`) | Propriedades Cabo/Gráfico |
| `DLG 264` | Editar PLC / LOGO (`EDITAR_PLC.cpp`, `Editar_Logo.cpp`) | Tipo de imagem (`CADe_SIMU 2.0`, `2D`, `2D B/N`, `3D` `1139..1142`), `IP`, checkbox `Leia entradas` (`1143`) | Propriedades CLPs LOGO!/S7-1200 |
| `DLG 271` | Editar Motor de Passo / 2D-3D (`Editar_MPP1.cpp`) | Seleção de conexões e modo 2D/3D | Propriedades Motor de Passo / Atuador |
| `DLG 272` | Editar texto/relé (`1074..1076`) | `Texto_1..3` (`1162..1164`), seleção `AC`/`DC` (`1165`, `1166`) | Propriedades Relé Eletrônico / SSR |
| `DLG 273` | Editar 4 conexões | Tag, função e conexões `1..4` | Propriedades 4 pinos |
| `DLG 276` | Editar Pneumático (`Editar_Neuma.cpp`) | Tipo válvula (3/2, 4/2, 5/2, 5/3), velocidades avanço/recuo, sensores `-A0/-A1/-A2` | Propriedades Atuadores `10500..10509` e `10550` |
| `DLG 277` | Editar binário (`Editar_CNT_BIN.cpp`) | Entradas/preset contadores binários/décadas e cor 7 segmentos | Propriedades Contadores 4 bits / Display 7-Seg |
| `DLG 278` | Editar ARDUINO (`EDITAR_ARDUINO.cpp`) | Imagem `2D / 2D B/N / 3D`, `Comunicação` (`1202`), `Conecte ao simular` (`1170`), direção Entrada/Saída por pino `PIN0..PIN13` (`1171..1184`) | Propriedades Arduino UNO (`10220`) |
| `DLG 279` | Editar S7-1500 / ET-200 (`Editar_DI_DO.cpp`) | `CPU` (`1207`), bytes `DI`/`DO` (`1203..1206`), `Imagem 2D` (`1140`) | Propriedades S7-1500 / ET-200 |
| `DLG 281` | Editar multi-conexão 2 | Variantes detectores/relés | Propriedades |
| `DLG 282` | Editar cor estendido | `Verde`, `Vermelho`, `Azul`, `Amarelo` (`1072..1075`) | Propriedades Piloto/LED 3D |

---

## 3. Regra Transversal Obrigatória: Grid Padronizado e Redimensionamento de Objetos Importados

Conforme especificado em `Docs/Padronizacao-Grid-Bornes-SVG.md` e `src/model.rs` (linhas 5–23), **todo e qualquer componente, símbolo, módulo CLP/Arduino, imagem ou biblioteca importada do CADe_SIMU deve operar estritamente sobre o grid padronizado do RustSimu**.

### 3.1 Parâmetros Normativos do Grid

| Parâmetro | Milímetros (mm) | Pixels a 300 DPI (px) | Unidades CADe Internas (`model.rs`) | Coordenadas Brutas `CADe_SIMU.exe` (`0x008462f0`) |
| :--- | :---: | :---: | :---: | :---: |
| **Módulo Principal do Grid** | `4.0 mm` | `48.0 px` | `6.0 u` (`GRID_MODULE_UNITS`) | `30` unidades brutas |
| **Meio Módulo (Sub-grid)** | `2.0 mm` | `24.0 px` | `3.0 u` (`SUB_GRID_UNITS`) | `15` unidades brutas |
| **Passo Grosso (Coarse)** | `8.0 mm` | `96.0 px` | `12.0 u` | `60` unidades brutas |
| **Diâmetro do Borne** | `0.67 mm` | `8.0 px` | `1.0 u` (`TERMINAL_DIAMETER_UNITS`) | `5` unidades brutas |
| **Raio do Borne (`r`)** | `0.333 mm` | `4.0 px` | `0.5 u` (`TERMINAL_RADIUS_UNITS`) | `2.5` unidades brutas |

Fatores matemáticos de conversão obrigatórios:
* Vetor bruto `CADe_SIMU.exe` (`0x008462f0`) para Unidades CADe no RustSimu: `u = raw / 5.0` (logo `30 / 5 = 6.0 u` e `15 / 5 = 3.0 u`).
* Vetor bruto `CADe_SIMU.exe` para SVG 300 DPI: `px = raw * 1.6` (logo `30 * 1.6 = 48.0 px`).
* Unidades CADe para SVG (`src/export.rs`): `px = u * 8.0` (logo `6.0 * 8.0 = 48.0 px`).
* Passo arbitrário externo (`.lib`, blocos não múltiplos, imagens): $\beta_{\text{u}} = 6.0 / \Delta_{\text{u}}$ e $\beta_{\text{px}} = 48.0 / \Delta_{\text{px}}$.

### 3.2 Os 5 Requisitos Obrigatórios de Redimensionamento de Objetos Importados

- [x] **[G-01] Motor de Redimensionamento / Normalização na Importação `.cad` (`src/io.rs`):**
  * Ao carregar qualquer arquivo `.cad` original, normalizar objetos importados cujas dimensões, posições ou passo entre bornes estejam desalinhados em relação ao módulo `6.0 u` (ou sub-grid `3.0 u`).
  * Aplicar fator de escala uniforme por bloco ou alinhamento por eixo preservando o centro lógico do símbolo, recalculando vértices de fios conectados para que nenhuma conexão pino-fio se perca após o redimensionamento ao grid.
- [x] **[G-02] Padronização Estrita de Todos os Novos `SymbolDef`s (`src/symbols.rs` + `src/bin/cade2svg.rs`):**
  * Todo novo `tipo` adicionado nas Fases 1 a 6 deve definir `pins` com coordenadas múltiplas exatas de `GRID_MODULE_UNITS (6.0)` ou `SUB_GRID_UNITS (3.0)` (apenas alta densidade como pinos adjacentes do Arduino UNO / S7-1500 / ET-200 de passo bruto `15` usam `3.0 u`).
  * Todo SVG gerado em `cade2svg` deve conter `data-standard="48px"`, `r="4.0"` nos `<circle class="qet-terminal">` e coordenadas coerentes com `u * 8.0`.
- [x] **[G-03] Redimensionamento de Blocos Complexos e Bitmaps Importados (`tipo == 9`, `0x0070b0c0..0x0075c5a0`, `0x00770020..0x0082d570`):**
  * Objetos gráficos/imagens importadas (`tipo == 9` em `0x004338f0` / `Cdib.cpp`), símbolos esquemáticos dos módulos CLP/Arduino (`LOGO_8`, `S7_1200`, `S7_1500`, `ET_200`, `ARDUINO_UNO`) e atuadores (`10500..10509` e `10550`) devem ter seus bounding boxes reescalados na importação/renderização para múltiplos do grid padronizado (`6.0 u` / `3.0 u`), garantindo encaixe exato dos bornes na grade sem distorcer a proporção visual.
- [x] **[G-04] Redimensionamento Automático de Símbolos Customizados `.lib` (`lib_format.rs`, retirado na 0.0.3; as bibliotecas são agora em `.toml`):**
  * Ao importar bibliotecas `.lib` do usuário (`Librerias.cpp`), detectar o menor passo diferente de zero entre pinos `NUMERO` (`dx`/`dy`) e aplicar escala $\beta = 6.0 / \Delta_{\text{pinos}}$ sobre todas as primitivas (`LINEA`, `ELIPSE`, `ARCO`, `RELLENO`, `NUMERO`, `TEXTO`), alinhando a origem do símbolo no sub-grid `3.0 u` / módulo `6.0 u`.
- [x] **[G-05] Suíte Automática de Auditoria de Grid (`tests/` + `cargo test`):**
  * Criar e manter teste automatizado que percorre **100%** dos `SymbolDef` registrados e fixtures `.cad` importadas de v4.0/V4.2, falhando caso exista pino fora do sub-grid `3.0 u` (e exigindo `6.0 u` para eletrotécnica padrão) ou item importado que perca conectividade elétrica após o redimensionamento ao grid.

---

## 4. TODO List Completa de Execução por Fases

---

### FASE 0 — Saneamento de Compatibilidade `.cad`, Redimensionamento ao Grid e Núcleo Multipágina
*Fundação obrigatória antes de expandir o catálogo; elimina colisões descobertas no Ghidra.*

- [x] **[F0-01]** Corrigir colisão crítica `tipo = 9003` vs `9014`: mover Bobina Eletroválvula de `9014` para `9003` (`0x232B`, handler `0x004a4be0`) e reservar `9014` (`0x2336`, `0x004a5210`) exclusivamente para Interruptor Horário Semanal; incluir regra de leitura/migração segura caso arquivos legados internos tenham gravado solenoide em `9014`. (`symbols.rs`, `dictionary.rs`, `solver.rs`, `properties.rs`)
- [x] **[F0-02]** Corrigir colisão das primitivas gráficas `tipo = 4`, `5`, `6` e Imagem BMP `9` (`0x00439090..0x00439310` e `0x004338f0`):
  * Mapear `tipo = 4` -> Retângulo colorido/preenchido (`0x8015`, `0x00439210`), `tipo = 5` -> Elipse colorida/preenchida (`0x8016`, `0x00439290`), `tipo = 9` -> Imagem BMP importada (`0x8110`, `0x004338f0` + `Cdib.cpp`).
  * Corrigir `InsertImageDialog` em `src/app.rs` (que atualmente grava `tipo = 5`) para gravar `tipo = 9`, e mover o arco gráfico extra do RustSimu para um identificador não colidente na persistência. (`model.rs`, `io.rs`, `app.rs`, `canvas_view.rs`, `properties.rs`)
- [x] **[F0-03]** Corrigir troca `tipo = 6002` vs `6008`: atribuir `6002` (`0x1772`, `0x0049eb20`) a Interruptor Automático `II` (MCB 2P) e `6008` (`0x1778`, `0x0049ed50`) a Disjuntor/Guardamotor `II` (termomagnético 2P). (`symbols.rs`, `dictionary.rs`, `solver.rs`)
- [x] **[F0-04]** Restaurar contatos comutadores `CON` removidos por engano no histórico (`P1-#12`): `7003` (`0x1B5B`, handler `0x004a3e20` — Contato Auxiliar `CON` 3 pinos `11-12-14`) e `7007` (`0x1B5F`, handler `0x004a3f60` — Contato Temporizado `TON CON` 3 pinos), diferenciando claramente dos de 4 pinos `NA+NC` (`7002` e `7006`). (`symbols.rs`, `solver.rs`, `rules.rs`)
- [x] **[F0-05]** Remover bloqueio artificial (antiga Decisão D3) que marcou os CLPs e módulos `10200..10220` como `CanonicalKind::Block` não cabáveis em `canonical.rs`, preparando-os para conectividade elétrica real conforme `EDITAR_PLC.cpp`, `Editar_Logo.cpp`, `Editar_DI_DO.cpp` e `EDITAR_ARDUINO.cpp`. (`canonical.rs`, `dictionary.rs`)
- [x] **[F0-06]** Implementar o **Motor de Redimensionamento de Objetos Importados para o Grid Padronizado** conforme Requisitos `[G-01]` e `[G-03]`, cobrindo símbolos, retângulos/elipses, imagens `tipo == 9` (`DAT_00bd9668`) e recomputação automática de extremidades de fios conectados. (`io.rs`, `model.rs`)
- [x] **[F0-07]** Implementar controle real de velocidade da simulação via `DocumentSettings.sim_speed` conforme `0x008691f0` (`WM_TIMER`: `period_ms = (1000 - sim_speed * 18).max(1)`), removendo o `40 ms` fixo de `Message::SimTick` em `src/app.rs` e garantindo avanço determinístico dos temporizadores em qualquer velocidade. (`app.rs`, `sim/timers.rs`)
- [x] **[F0-08]** Implementar **Simulação Multipágina / Multi-documento Acoplada** (`Simular documento` `0x8151` em `0x0043ed70` vs `Simular todos los documentos` `0x8152` em `0x0043edd0`, flag `DAT_00b816c8`): propagar estado de bobinas, contatos auxiliares, flags de falha térmica, variáveis lógicas/PLC e potenciais de `Conexión de salida/entrada` (`4013`/`4014`) entre todas as páginas do projeto ou entre documentos abertos. (`app.rs`, `sim/solver.rs`, `model.rs`)
- [x] **[F0-09]** Ativar comportamento real de `DocumentSettings.auto_number` (`0x00434680`): ao inserir componentes ou cabos com `auto_number` habilitado, incrementar sufixos numéricos automaticamente (`-KM1` -> `-KM2`, `-S1` -> `-S2`, fios `1`, `2`, `3`...). (`app.rs`, `model.rs`)
- [x] **[F0-10]** Ativar `DocumentSettings.displace_lines` e os 14 flags de visualização `view_flags[14]` (`DAT_00bd94b0..00bd94e4` em `0x004389c0`) na renderização do canvas e na exportação SVG/PDF/PNG. (`canvas_view.rs`, `export.rs`, `ui/properties.rs`)
- [x] **[F0-11]** Implementar modo `Paso a Paso` (`0x80CF`, `0x0043ecf0`, `+0xa1b68/+0xa1b6c`) além de Pausa (`0x80CE`, `0x0043ec60`), permitindo avançar exatamente um passo/ciclo de simulação quando pausado. (`app.rs`, `ui/toolbar.rs`, `ui/menu.rs`)
- [x] **[F0-12]** Implementar suíte `[G-05]` e testes de regressão da Fase 0 (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`).

---

### FASE 1 — Fechamento 100% da Eletrotécnica Clássica (Barras 1, 2, 3, 4, 7, 8, 10 e 19)
*Completar 100% dos componentes eletromecânicos e cabeamento clássico do CADe_SIMU no grid `6.0 u` / `48 px`.*

#### Barra 1 — Alimentações e Fontes (`3000..3020` / `TOOLBAR 183`)
- [x] **[F1-01]** Adicionar geometria vetorial padronizada (`6.0 u`) + SVG + pinagem dos **13 tipos faltantes da Barra 1**:
  * `3006` (`0x0BBE` / `0x8065` -> `0x0049dab0`): Alimentação `L1 + L2 + L3 + N`
  * `3007` (`0x0BBF` / `0x8072` -> `0x0049db00`): Alimentação `L1 + L2 + L3 + N + PE`
  * `3010` (`0x0BC2` / `0x806B` -> `0x0049dbf0`): Alimentação `+-` (CC bipolar)
  * `3011` (`0x0BC3` / `0x808A` -> `0x0049d9c0`): Alimentação `Fase + Neutro + PE` (variante 2)
  * `3012` (`0x0BC4` / `0x80E3` -> `0x0049dc40`): **Transformador monofásico**
  * `3013` (`0x0BC5` / `0x80E5` -> `0x0049dc90`): **Ponte Retificadora** (entrada CA `~ ~` -> saída CC `+ -`)
  * `3014` (`0x0BC6` / `0x80E6` -> `0x0049dce0`): **Fonte de Alimentação CA/CC monofásica**
  * `3015` (`0x0BC7` / `0x8112` -> `0x0049dd30`): Alimentação Proteção (`PE` variante 2)
  * `3016` (`0x0BC8` / `0x8113` -> `0x0049dd80`): **Diodo semicondutor**
  * `3017` (`0x0BC9` / `0x8115` -> `0x0049ddd0`): **Transformador Trifásico `III`**
  * `3018` (`0x0BCA` / `0x8114` -> `0x0049de20`): **Fonte de Alimentação Trifásica CA/CC `III`**
  * `3019` (`0x0BCB` / `0x8116` -> `0x0049de70`): **Bateria CC**
  * `3020` (`0x0BCC` / `0x81EF` -> `0x0049dec0`): **Tomada de corrente (Schuko 2P+T)**
- [x] **[F1-02]** Evoluir o solver elétrico ([solver.rs](file:///home/caiojordao84/Downloads/CADE%20SIMU%204.0,%20PC%20SIMU%203.0/CADe_SIMU/CADe_SIMU/cade-simu-rs/src/sim/solver.rs)) para **grafo dirigido** onde necessário:
  * Diodo (`3016`): conduz apenas de Ânodo -> Cátodo (CC `+` ou semiciclo direto; bloqueia polarização reversa).
  * Ponte Retificadora (`3013`) e Fontes (`3014`, `3018`): geram potenciais `DcPos` (`+`) e `DcNeg` (`-`) somente quando o lado CA estiver corretamente alimentado com diferença de potencial válida (`L-N` ou `L1-L2-L3`) sem curto.
  * Transformadores (`3012`, `3017`): criam domínio secundário isolado energizado somente com primário excitado por tensão CA alternada válida.

#### Barra 2 — Fusíveis e Seccionadores (`5000..5009` / `TOOLBAR 177`)
- [x] **[F1-03]** Implementar os **7 tipos faltantes da Barra 2** + corrigir comportamento do `5008`:
  * Fusíveis simples: `5001` (`0x1389` `IN` / `0x804A`), `5002` (`0x138A` `II` / `0x8047`), `5004` (`0x138C` `IIIN` / `0x8049`).
  * Fusíveis seccionáveis (abertura/fechamento ao clique na simulação **e** abertura/queima individual por polo em caso de curto-circuito): `5005` (`0x138D` `I` / `0x8056`), `5006` (`0x138E` `IN` / `0x804B`), `5007` (`0x138F` `II` / `0x804C`), `5008` (`0x1390` `III` / `0x804D`), `5009` (`0x1391` `IIIN` / `0x8050`).

#### Barra 3 — Automáticos, Diferenciais (DR), Térmicos, Disjuntores e DPS (`6000..6014` / `TOOLBAR 179`)
- [x] **[F1-04]** Adicionar os **10 tipos faltantes da Barra 3** + lógica diferencial e DPS:
  * Automáticos MCB: `6001` (`0x1771` `IN` / `0x805B`), `6002` (`0x1772` `II` / `0x805C`), `6004` (`0x1774` `IIIN` / `0x805E`).
  * **Diferenciais Residual (DR / RCD):** `6005` (`0x1775` `IN` / `0x805F`) e `6006` (`0x1776` `IIIN` / `0x8060`) — implementar alavanca principal + botão físico de teste `T` clicável na simulação e disparo automático ao detectar fuga à terra (`PE`).
  * Disjuntores Guardamotor: `6010` (`0x177A` `I` / `0x8082`), `6011` (`0x177B` `IN` / `0x811A`), `6012` (`0x177C` `IIIN` / `0x811C`) e corrigir `6008` (`II`).
  * **Limitadores de Sobretensão (DPS):** `6013` (`0x177D` `IN` / `0x811E`) e `6014` (`0x177E` `IIIN` / `0x811F`).

#### Barra 4 — Contatores, Interruptores de Potência e Intertravamento Mecânico (`2000..2009` / `TOOLBAR 175`)
- [x] **[F1-05]** Implementar os **5 tipos faltantes da Barra 4**:
  * Contatores / Interruptores: `2002` (`0x07D2` Contactor `IIII` / `0x8043`), `2003` (`0x07D3` Interruptor `II` / `0x8044`), `2005` (`0x07D5` Interruptor `IIII` / `0x8046`), `2007` (`0x07D7` Interruptor `I` / `0x8084`), mais revisão semântica de `2008` (`0x07D8` / `0x81C3`).
  * **Enclavamiento Mecánico (`2009` / `0x07D9` / `0x8270` -> `0x0049d830`):** implementar detecção geométrica/por tag dos dois contatores adjacentes vinculados ao símbolo `▽`; quando um dos contatores fechar na simulação, impedir eletricamente/mecanicamente que o outro feche ao mesmo tempo (mesmo com bobina energizada).

#### Barra 7 — Contatos Auxiliares e Temporizados (`7000..7015` / `TOOLBAR 191`)
- [x] **[F1-06]** Implementar os **8 contatos faltantes da Barra 7** no grid `6.0 u` / `3.0 u`:
  * `7003` (`0x1B5B` `CON` / `0x80AC`)
  * `7007` (`0x1B5F` `TON CON` / `0x80A8`)
  * `7010` (`0x1B62` `TOF NA+NC` / `0x80AF`), `7011` (`0x1B63` `TOF CON` / `0x80B0`)
  * **`TON + TOF` (conexão + desconexão):** `7012` (`0x1B64` `NA` / `0x80B1`), `7013` (`0x1B65` `NC` / `0x80B2`), `7014` (`0x1B66` `NA+NC` / `0x80B3`), `7015` (`0x1B67` `CON` / `0x80B4`).

#### Barra 8 — Acionamentos, Chaves Multi-Posição e Botões (`8000..8034` / `TOOLBAR 189`)
- [x] **[F1-07]** Corrigir pinagem de `8003`, `8007`, `8011`, `8015`, `8019` (`CON` 3 pinos vs `NA+NC` 4 pinos) e variantes `8030..8034`.
- [x] **[F1-08]** Implementar **3 estados reais** em `8020` (`Conmutador I-0-II`, `0x1F54`, `0x8117`) e `8021` (`Conmutador I-II-III`, `0x1F55`, `0x8118`) + comutador de cruzamento `8022` (`0x1F56`, `0x8119`).
- [x] **[F1-09]** Tornar `8023` (`Botón pulsador` de painel, `0x1F57`, `0x81FE`, `DLG 221`) interativo na simulação: clique aciona/retém todas as botoeiras com a mesma `tag` (e suporta cor customizada + estado momentâneo ou retentivo).

#### Barra 10 — Bobinas, Temporizadores, Relés Especiais, Horário, Contador e Sinalizações (`9000..9016` / `TOOLBAR 193`)
- [x] **[F1-10]** Implementar as **bobinas e sinalizações faltantes**:
  * `9001` (`0x2329` / `0x80BC`): **Bobina Biestável** (Set `A1-A2` / Reset `A3-A4` com memória retentiva enquanto simulação estiver rodando).
  * `9002` (`0x232A` / `0x80C4`): **Telerruptor** (alterna estado apenas na borda de subida da alimentação).
  * `9003` (`0x232B` / `0x80B7`): **Bobina Eletroválvula** (acopla por tag às válvulas pneumáticas `10500..10509` e solenoides).
  * `9006` (`0x232E` / `0x80BA`, `Temporiza1.cpp`, `DLG 209`): **Temporizador Conexão-Desconexão (`TON + TOF`)** com dois valores/escalas independentes (`T_on` e `T_off`) alimentando contatos `7012..7015`.
  * `9007` (`0x232F` / `0x80BB`): **Relé Intermitente (Pisca-pisca)** com período ON/OFF configurável.
  * `9009` (`0x2331` / `0x80BE`, `DLG 208`): **Piloto de Sinalização Intermitente** (pisca na cor configurada quando energizado).
  * `9010` (`0x2332` / `0x80C1`): **Timbre**, `9011` (`0x2333` / `0x80C2`): **Zumbador**, `9012` (`0x2334` / `0x80C0`): **Sirena** (animação visual clara + alerta sonoro opcional não bloqueante).
- [x] **[F1-11]** Implementar **`9014` Interruptor Horário Semanal** (`0x2336` / `0x814A` -> `0x004a5210`, `Interruptor_horario.cpp`, `DLG 237`): programação de dias da semana (`Segunda..Domingo`) e faixas horárias ON/OFF + relógio de simulação (tempo real ou acelerado) comutando contatos `7000..7003` da mesma tag.
- [x] **[F1-12]** Implementar **`9015` Gerador de Pulsos** (`0x2337` / `0x81C7` -> `0x004a4d70`) com período/largura de pulso configurável.
- [x] **[F1-13]** Implementar **`9016` Contador de Pulsos Eletromecânico** (`0x2338` / `0x81D4` -> `0x004a5260`, `Editar_contador.cpp`, `DLG 243`): entradas de Pulso (`A1-A2`) e Reset (`R1-R2`), exibição numérica da contagem atual no canvas e atuação dos contatos de mesma tag ao atingir `Preset`.

#### Barra 19 — Cabos, Mangueiras, Bornes e Conexões Inter-Folhas (`4000..4019` / `TOOLBAR 187` & `TOOLBAR 171`)
- [x] **[F1-14]** Completar **100% da Barra 19 (`Editar_Cable.cpp`)**:
  * **Cabos trifásicos multi-condutor em 1 clique/arrasto:** `4005`/`4006` (`Cable III vertical`, `0x807D`/`0x807B`) e `4007`/`4008` (`Cable III horizontal`, `0x807E`/`0x807C`), gerando 3 condutores paralelos espaçados exatamente em `6.0 u` (`48 px`) inclusive com cantos a 45°.
  * **Mangueira multipolar (`4002` / `0x0FA2` / `0x8075`) + Entradas/Saídas de Mangueira (`4003`, `4004` / `0x8078`, `0x807A`):** agrupar múltiplos condutores numerados dentro de uma única linha tronco `4002` conectando `4003` a `4004` sem misturar os potenciais internos!
  * **Bornes (`4011`, `4012`, `4015`, `4016`, `4017`):** bornes quadrado/redondo simples, duplos (`0x80DF`) e triplos (`0x80E0`, `0x80E1`) cravados no grid `6.0 u`.
  * **Conexão de Saída (`4013` / `0x0FAD` / `0x8081`) e Conexão de Entrada (`4014` / `0x0FAE` / `0x80CA`):** propagação de potencial por `tag` dentro da mesma folha e entre todas as folhas abertas na simulação.
  * **Cabo cor livre (`0x81CD` / `DAT_00bd9588`) e Seletor rápido Espessura `1..4` (`0x81CF..0x81D2` / `0x8244..0x8247` / `DAT_00bd958c`).**

---

### FASE 2 — Máquinas Elétricas Especiais, Eletrônica de Potência e Relés Eletrônicos (Barras 5, 6 e 11)
*Adiciona 41 novos componentes de acionamento, conversão de energia e proteção eletrônica.*

#### Barra 5 — Motores Especiais, Freio e Passo (`1003..1012` / `TOOLBAR 173`)
- [x] **[F2-01]** Implementar **Motores Trifásicos Especiais**:
  * `1003` (`0x03EB` / `0x803F`): **Motor Dahlander** (detecção de baixa velocidade em triângulo pelos bornes `1U-1V-1W` vs alta velocidade em duplo estrela nos bornes `2U-2V-2W` com `1U-1V-1W` em curto + indicação `BAIXA/ALTA` e `CW/CCW`).
  * `1004` (`0x03EC` / `0x8040`): **Motor Trifásico de Rotor Bobinado** (estator `U-V-W` + rotor `K-L-M` ligado a bancos de resistências `1051`, exibindo estágio de partida/torque).
  * `1005` (`0x03ED` / `0x80E2`): **Motor de 2 Velocidades (enrolamentos separados)** + alarme de curto se ambos enrolamentos forem ligados simultaneamente.
- [x] **[F2-02]** Implementar **Motores Monofásicos 4 fios e CC**:
  * `1008` (`0x03F0` / `0x814F`): **Motor Monofásico `U1-U2` + `Z1-Z2`** (reversão real de rotação conforme inversão de polaridade do enrolamento auxiliar).
  * `1010` (`0x03F2` / `0x81D5`): **Motor Trifásico ligado como Monofásico (Steinmetz)**.
  * `1006` (`0x03EE` / `0x80E7`): **Motor CC de Ímã Permanente** (rotação CW/CCW pela polaridade `+`/`-` e RPM proporcional à tensão do Variador CC).
  * `1007` (`0x03EF` / `0x80E8`): **Motor CC de Excitação Independente** (`A1-A2` armadura + `F1-F2` campo; gira apenas com ambos excitados e inverte o giro ao inverter um dos dois).
- [x] **[F2-03]** Implementar **`1009` Freio Eletromagnético** (`0x03F1` / `0x8150`, acoplado ao eixo do motor por tag — sinaliza `FREADO/LIBERADO` no motor).
- [x] **[F2-04]** Implementar **Motores de Passo (`Editar_MPP1.cpp`, `DLG 271`, `0x008b8010`)**:
  * `1011` (`0x03F3` / `0x820F`): **Motor de Passo Unipolar** (5/6 fios, animação passo a passo do rotor conforme sequência de fases ou pulsos dos drivers `1065..1067`, exibindo ângulo em graus `0..360`).
  * `1012` (`0x03F4` / `0x8210`): **Motor de Passo Bipolar** (4 fios `A+/A-/B+/B-`).

#### Barra 6 — Potência e Eletrônica de Potência (`1050..1067` / `TOOLBAR 213`)
- [x] **[F2-05]** Implementar **Resistências e Autotransformador**:
  * `1050` (`0x041A` / `0x80EA`): Resistência monofásica `I`.
  * `1051` (`0x041B` / `0x80EB`): Banco de resistências trifásico `III` (para estator ou rotor bobinado `1004`).
  * `1052` (`0x041C` / `0x80EC`): **Autotransformador Trifásico `III`** (partida compensadora com derivação intermediária).
- [x] **[F2-06]** Implementar **Arrancador Eletrônico CA (Soft-Starter) (`ARR_ELE.cpp`, `DLG 214`)**:
  * `1053` (`0x041D` / `0x80ED`) estágio de potência + `1062` (`0x0426` / `0x8141`) bloco de controle acoplado por tag: rampa de tensão inicial (%), tempo de aceleração e desaceleração (`T_start`, `T_stop`), exibição de porcentagem de tensão aplicada no canvas e acionamento gradual do motor conectado.
- [x] **[F2-07]** Implementar **Variador de Velocidade CA / Inversor de Frequência VFD (`Editar_var1.cpp`, `Var_con1.cpp`, `DLG 211`, `DLG 220`, `0x008ccec0`)**:
  * `1054` (`0x041E` / `0x80EE` VFD monofásico `L+N -> U-V-W`), `1055` (`0x041F` / `0x80EF` VFD trifásico `L1-L2-L3 -> U-V-W`), `1056` (`0x0420` / `0x80F3`) e `1063` (`0x0427` / `0x81EE` Unidades de Controle VFD).
  * Suportar parâmetros (`f_min`, `f_max`, rampa aceleração/desaceleração, 4 frequências pré-programadas, entradas digitais `avanco/reverso/preset`, saída relé falha/pronto), exibição de frequência `Hz` no display do VFD e **popup interativo com slider em tempo real (`DLG 220`, `0x008ccec0`)** ao clicar durante a simulação!
- [x] **[F2-08]** Implementar **Variadores de Velocidade CC (`Editar_var2.cpp`, `var_con2.cpp`, `DLG 212`, `DLG 222`, `0x008cd5b0`)**:
  * `1057` (`0x0421` / `0x80F7`), `1058` (`0x0422` / `0x80F8`), `1059` (`0x0423` / `0x80FA`), `1060` (`0x0424` / `0x80F9`) (conversores 1~/3~ 2Q e reversíveis 4Q) + `1061` (`0x0425` / `0x80F4` Controle CC) com **slider de tensão `V` ao vivo (`DLG 222`)** modulando motores `1006`/`1007`.
- [x] **[F2-09]** Implementar **Drivers / Controladores de Motor de Passo**:
  * `1065` (`0x0429` / `0x8211`), `1066` (`0x042A` / `0x8212` `2 CLK`), `1067` (`0x042B` / `0x8213` `CLK/DIR`) gerando sequenciamento de fases para `1011`/`1012` a partir de entradas de clock/direção.

#### Barra 11 — Relés Eletrônicos, SSR e Monitoramento de Fases (`1070..1076`, `9040..9045` / `TOOLBAR 291`)
- [x] **[F2-10]** Implementar **Relés de Estado Sólido e Relés Eletrônicos**:
  * `1070` (`0x042E` / `0x81EA` SSR controle DC), `1071` (`0x042F` / `0x81EB` SSR controle AC), `1072` (`0x0430` / `0x81EC` Contator SSR 3~), `1073` (`0x0431` / `0x81ED` Contator Inversor SSR 3~ — comuta rotação sem curto entre linhas).
  * `1074` (`0x0432` / `0x825C` Relé SPST), `1075` (`0x0433` / `0x825D` Relé SPDT), `1076` (`0x0434` / `0x825E` **Módulo Relé 1 Canal** `VCC/GND/IN -> COM/NO/NC` para Arduino/CLPs, `DLG 272`, representação simbólica esquemática no grid `6.0 u`).
- [x] **[F2-11]** Implementar **Relés de Proteção e Supervisão de Rede**:
  * `9040` (`0x2350` / `0x81F2`): **Relé de Falta de Fase + N** (comuta contato `11-12-14` apenas se `L1`, `L2`, `L3` e `N` estiverem presentes).
  * `9041` (`0x2351` / `0x81F3`): **Relé de Falta de Fase** (sem Neutro).
  * `9042` (`0x2352` / `0x81F7`): **Relé de Sequência de Fase + N** e `9043` (`0x2353` / `0x81F5`): **Relé de Sequência de Fase** (verifica ordem `L1 -> L2 -> L3`, desarma em inversão de fases).
  * `9044` (`0x2354` / `0x8240`) e `9045` (`0x2355` / `0x8241`): **Proteção contra Sobretensões Permanentes e Transitórias (`IGA + POP`)** 2P e 4P com atuação térmica/sobretensão testável.

---

### FASE 3 — Detectores Industriais e Atuadores Eletropneumáticos/Lineares Nativos (Barras 9 e 16 + `10550`)
*Cobertura completa da sensórica industrial e dos atuadores nativos `.cad` (independente da extensão FluidSIM `.ct`).*

#### Barra 9 — Detectores / Sensores (`7500..7600` / `TOOLBAR 215`, `DLG 210`, `0x008b8a20`)
- [x] **[F3-01]** Implementar o subsistema elétrico de detectores 2 fios e 3 fios (`PNP` / `NPN`) configurado via propriedades (`DLG 210`) e redimensionado para `6.0 u` (`0x008b8a20` `DET_*`, `FOTO_*`).
- [x] **[F3-02]** Adicionar os **16 detectores da Barra 9**:
  * Indutivos: `7500` (`0x1D4C` `NA` / `0x8108`), `7520` (`0x1D60` `NC` / `0x80FC`).
  * Capacitivos: `7506` (`0x1D52` `NA` / `0x80FD`), `7526` (`0x1D66` `NC` / `0x80FE`).
  * Magnéticos (Reed Switch): `7512` (`0x1D58` `NA` / `0x80FF`), `7532` (`0x1D6C` `NC` / `0x8100`) — acionáveis por clique manual **ou automaticamente pela posição do êmbolo dos atuadores `10500..10509`**.
  * Barreiras Fotoelétricas acopladas por tag: `7550` (`0x1D7E` Reflex / `0x8101`), `7551` (`0x1D7F` Emissor / `0x8103`), `7553` (`0x1D81` Receptor `NA` / `0x810A`), `7559` (`0x1D87` Receptor `NC` / `0x8109`).
  * Pressostatos: `7570` (`0x1D92` `NA` / `0x81E5`), `7582` (`0x1D9E` `NC` / `0x81E6`).
  * Vacuostatos: `7576` (`0x1D98` `NA` / `0x81E7`), `7588` (`0x1DA4` `NC` / `0x81E8`) — acoplados automaticamente à Ventosa (`10507`).
  * Termostatos: `7594` (`0x1DAA` `NA` / `0x8242`), `7600` (`0x1DB0` `NC` / `0x8243`).

#### Barra 16 — Atuadores Pneumáticos Nativos `.cad` (`10500..10509` / `TOOLBAR 269`) + Atuador Linear (`10550`)
- [x] **[F3-03]** Implementar parser estendido em `io.rs` para todos os parâmetros nativos gravados por `Editar_Neuma.cpp` (`DLG 276`) em arquivos `.cad` para os `tipo` `10500..10509` e `10550`, além de seu redimensionamento estrito ao grid padronizado (`G-01`/`G-03`, referenciando `0x00770020..0x0082d570`).
- [x] **[F3-04]** Implementar cinemática, válvulas integradas (3/2, 4/2, 5/2 mono/biestável, 5/3 centro fechado/exaustão, reguladores de velocidade avanço/recuo `%`) e animação em tempo real de curso `0.0..1.0` para os **10 atuadores pneumáticos nativos**:
  * `10500` (`0x2904` / `0x81DA`): Atuador simples efeito (retorno por mola)
  * `10501` (`0x2905` / `0x81DB`): Atuador dupla ação (`0x00770020` / `0x00786dd0`)
  * `10502` (`0x2906` / `0x81DD`): Atuador sem haste
  * `10503` (`0x2907` / `0x81DE`): Atuador sem haste magnético (`0x007a0a60`)
  * `10504` (`0x2908` / `0x81DF`): Atuador de giro / rotativo (`0x007d3510`)
  * `10505` (`0x2909` / `0x81E4`): Pinça simples efeito (`0x007ee3d0`)
  * `10506` (`0x290A` / `0x81E0`): Pinça dupla ação (`0x00804860`)
  * `10507` (`0x290B` / `0x81E1`): **Ventosa** (gera estado de vácuo quando sopro/vácuo acionado, excitando `7576`/`7588`)
  * `10508` (`0x290C` / `0x81E2`): Motor pneumático unidirecional (`0x008246b0`)
  * `10509` (`0x290D` / `0x81E3`): Motor pneumático reversível (`0x0082d570`)
- [x] **[F3-05]** Implementar **`10550` Atuador Linear Elétrico (`Husillo`, `0x2936`, `0x81E9` -> `0x004a7300`, `0x008b8a20`)**: acionado por entrada elétrica/motor avanço/recuo, com animação de carro móvel e atuação de sensores de curso configurados.
- [x] **[F3-06]** Implementar **acoplamento mecânico-elétrico em malha fechada** entre atuadores (`10500..10509`, `10550`), válvulas solenoide (`9003`), fins de curso (`8008..8011`) e detectores (`7500..7532`, `7576..7588`): cada atuador define até 3 tags de sensor de posição (Início `0%`, Intermediário configurável, Fim `100%`) disparando contatos sem precisar clicar manualmente.
- [x] **[F3-07]** Testes integrados eletropneumáticos (ciclo `A+ B+ A- B-` contínuo e passo a passo).

---

### FASE 4 — Automação: Lógica Digital/FBD, Programação Ladder e GRAFCET (Barras 12, 13 e 14)
*Adiciona os 51 elementos lógicos, Ladder e GRAFCET e seus 3 avaliadores integrados ao ciclo de simulação.*

#### Barra 12 — Lógica Digital, Contadores 4 bits e Displays (`10000..10099` / `TOOLBAR 226`, `Numerico.cpp`, `Editar_CNT_BIN.cpp`)
- [x] **[F4-01]** Implementar **Portas Lógicas** configuráveis no grid (`3.0 u` / `6.0 u`):
  * `10000` (`0x2710` `AND` / `0x8120`), `10010` (`0x271A` `OR` / `0x8121`), `10020` (`0x2724` `NAND` / `0x8124`), `10030` (`0x272E` `NOR` / `0x8125`), `10056` (`0x2738` `INV/NOT` / `0x8122`), `10057` (`0x2739` `XOR` / `0x8123`), com suporte a entradas negadas / múltiplos pinos de entrada conforme `.cad`.
- [x] **[F4-02]** Implementar **Biestáveis e Temporizadores Lógicos**:
  * `10080` (`0x2750` `Biestable RS` / `0x814C`), `10081` (`0x2751` `Divisor Binario` / `0x8157`), `10082` (`0x2752` `TON lógico` / `0x814B`), `10097` (`0x2761` `Temporizador pulso conexão` / `0x8214`), `10083` (`0x2753` `TOF lógico` / `0x8158`), `10084` (`0x2754` `Intermitente` / `0x815A`), `10085` (`0x2755` `Pulse Generator` / `0x81CA`).
- [x] **[F4-03]** Implementar **Contadores Binários, Decodificadores e Displays Numéricos (`DLG 155`, `DLG 277`)**:
  * `10079` (`0x274F` `Contador` / `0x8149`), `10091` (`0x275B` `Contador ascendente-descendente` / `0x81FD`).
  * Contadores 4 bits (`0x004a5cb0..0x004a5e00`): `10093` (`0x275D` / `0x820C`), `10094` (`0x275E` / `0x820D`), `10098` (`0x2762` `4 bits ASC/DES` / `0x8215`), `10099` (`0x2763` `4 bits Décadas` / `0x8216`).
  * `10096` (`0x2760` / `0x820E`): **Decodificador BCD -> 7 Segmentos** (saídas `a..g`).
  * `10088` (`0x2758` / `0x815B`): **Display BCD** (4 bits -> dígito `0..F` renderizado ao vivo).
  * `10089` (`0x2759` / `0x815C`): **Display 7 Segmentos** (entradas individuais `a..g` + `dp`, acendendo cada segmento na cor configurada!).
  * `10090` (`0x275A` / `0x815D`): **Preselector BCD** (botões `+`/`-` clicáveis no canvas na simulação emitindo código BCD 4 bits).
  * `10086` (`0x2756` `Prueba` clicável `0/1` / `0x8137`) e `10087` (`0x2757` `Visualiza` indicador `0/1` / `0x8138`).
- [x] **[F4-04]** Definir modelo unificado de níveis lógicos (`HIGH = 1` para `+`/`Vcc`/`L` conectado e `LOW = 0`) permitindo interconexão limpa entre portas lógicas, Arduino, CLPs e circuitos de comando.

#### Barra 13 — Programação Ladder PLC (`10050..10092` / `TOOLBAR 292`)
- [x] **[F4-05]** Implementar geometria padronizada + cabeamento por barramento `+` / `-` dos elementos Ladder exclusivos:
  * Contatos: `10050` (`0x2742` `NA -[ ]-` / `0x8126`), `10051` (`0x2743` `NC -[/]-` / `0x8127`), `10052` (`0x2744` `Flanco ascendente -[P]-` / `0x8129`), `10053` (`0x2745` `Flanco descendente -[N]-` / `0x812A`), `10092` (`0x275C` `First Scan` / `0x820B` -> `0x004a5ad0`).
  * Bobinas: `10060` (`0x274C` `Asignar -( )-` / `0x812B`), `10061` (`0x274D` `Set -(S)-` / `0x812D`), `10062` (`0x274E` `Reset -(R)-` / `0x812E`).
  * Blocos Ladder compartilhados (`Biestable`, `Divisor`, `TON`, `TOF`, `Intermitente`, `Pulse Gen`, `Contador`, `Contador U/D`).
- [x] **[F4-06]** Implementar **Engine de Scan Ladder** acoplado ao `SimState` global: avaliação determinística de rungs com memória de borda anterior (`prev_bit` para `|P|` / `|N|`), pulso `First Scan` no 1º tick de `Simular` (`0x0043d540`) e tabela de variáveis globais (`I0.0..`, `Q0.0..`, `M0.0..`, `T..`, `C..` + tags do esquema).

#### Barra 14 — GRAFCET / SFC IEC 60848 (`10100..10112` / `TOOLBAR 228`, `ACCION_GRAFCET.cpp`, `TRANSICION_GRAFCET.cpp`)
- [x] **[F4-07]** Adicionar todos os **13 elementos GRAFCET** no grid padronizado (`0x004a6260..0x004a6740`):
  * `10100` (`0x2774` `Etapa inicial` / `0x8140`), `10101` (`0x2775` `Etapa` / `0x813B`), `10102` (`0x2776` `Transición` / `0x813C`), `10103` (`0x2777` `Acción` / `0x813D`).
  * `10104` (`0x2778` `Divergencia en "Y"` / `0x813E`), `10105` (`0x2779` `Convergencia en "Y"` / `0x8145`).
  * `10106` (`0x277A` `Línea enlace` / `0x8144` e variante `"0"` `0x814D`), `10109` (`0x277D` `Divergencia en "O"` via `DAT_00bd9674` / `0x8146`), `10110` (`0x277E` `Convergencia en "O"` via `DAT_00bd9674` / `0x8147`).
  * `10107` (`0x277B` `Enlace de entrada` / `0x8142`), `10108` (`0x277C` `Enlace de salida` / `0x8143`), `10111` (`0x277F` `Macro etapa` / `0x8148`), `10112` (`0x2780` `"Y"` / `0x814E`).
- [x] **[F4-08]** Implementar **Parser e Avaliador de Transições GRAFCET (`TRANSICION_GRAFCET.cpp`, `DLG 240`)**: expressões com `*` (AND), `+` (OR), `_` (NOT prefixo), `(`, `)`, borda ascendente `FP`, borda descendente `FN`, estados de etapa (`X1`, `X2`), temporizações de etapa (`5s/X2`) e todas as variáveis `I/Q/M` e tags do diagrama.
- [x] **[F4-09]** Implementar **Qualificadores de Ação GRAFCET (`ACCION_GRAFCET.cpp`, `DLG 234`)**: Condicional (`C` + expressão), Normal (`N`), Memorizada (`S` / `R`), Retardada (`D` + `x1/x10/x60s`), Limitada no tempo (`L` + `x1/x10/x60s`) e Pulso (`P`), suportando múltiplas ações encadeadas horizontalmente a uma mesma etapa e marcadores visuais de etapa ativa durante simulação.
- [x] **[F4-10]** Suíte de validação da Fase 4 (circuitos combinacionais, contador 4 bits + decodificador 7 segmentos, partida em Ladder com borda `|P|` e ciclo GRAFCET com divergência em E e OU).

---

### FASE 5 — CLPs Cabáveis, Arduino UNO e I/O Externo (Barra 15)
*Hardware virtual cabável + interoperabilidade com PC_SIMU, NetToPLCsim / S7 real e Arduino Serial.*

- [x] **[F5-01]** Implementar **Tabelas de Troca E/S `10200` (Entradas `PC_SIMU`, `0x27D8` / `0x8154`, `0x006f68c0`, `DLG 241`) e `10201` (Saídas `PC_SIMU`, `0x27D9` / `0x8155`, `0x006fb390`, `DLG 242`)**: mapeamento de até 8 variáveis por bloco sincronizadas ao vivo com Ladder/GRAFCET/lógica e protocolo externo.
- [x] **[F5-02]** Implementar comando de menu/modo **`Intercambio E/S (PLC)` (`0x801F`)**: ponte bidirecional entre `CADe_SIMU` e `PC_SIMU` (formato de dados compartilhados via clipboard/IPC compatível com `PC_SIMU 3.0`).
- [x] **[F5-03]** Implementar **Siemens LOGO! cabável**:
  * `10202` (`0x27DA` / `0x81D6` -> `0x0070b0c0`, `Editar_Logo.cpp`, `DLG 264`): bornes de alimentação, `I1..I8` (`Q1..Q4` a relé fechando circuitos elétricos externos!), display LCD exibindo mensagens/estados ao vivo, 4 teclas cursoras clicáveis na simulação e enquadramento simbólico no grid padronizado (`G-03`).
  * `10214` (`0x27E6` / `0x8238` -> `0x007167b0`): Módulo de expansão `LOGO! 4DI/4DO`.
- [x] **[F5-04]** Implementar **Siemens S7-1200 cabável**:
  * `10203` (`0x27DB` / `0x81D8` -> `0x0071d8c0`, `EDITAR_PLC.cpp`, `DLG 264`): CPU 1214C com bornes `I0.0..I1.5` (`14 DI`), `Q0.0..Q1.1` (`10 DO` com LEDs acesos na simulação e comutação real dos terminais de saída!), alimentação e opção de link IP para S7 TCP.
  * `10215` (`0x27E7` / `0x8239` -> `0x0072b920`): Módulo `S7-1200 8DI/8DO`.
- [x] **[F5-05]** Implementar **Siemens S7-1500 e ET-200 cabáveis (`Editar_DI_DO.cpp`, `DLG 279`)**:
  * `10209` (`0x27E1` / `0x822E`) PLC CPU S7-1500, `10210` (`0x27E2` / `0x8230` -> `0x00738160`) `S7-1500 DI/DO`.
  * `10211` (`0x27E3` / `0x8233`) `ET-200`, `10212` (`0x27E4` / `0x8236`) `ET-200 8DI`, `10213` (`0x27E5` / `0x8237` -> `0x00754fd0`) `ET-200 8DO`.
  * `10204`..`10208` (`0x27DC..0x27E0` -> `0x007001a0`): Entrada digital PLC, Saída digital PLC, CPU PLC, Alimentação I/O digital PLC.
- [x] **[F5-06]** Implementar **Cliente S7 ISO-on-TCP Nativo em Rust (porta `102` / `0x66`, `0x0086e470` + `0x0086f450`)**:
  * Reproduzir o handshake `ISO-TCP / COTP CR-CC` + `S7Comm Setup Communication` + leitura/escrita cíclica de áreas `PE (I)` e `PA (Q)` equivalente ao `libnodave.dll` usado pelo `CADe_SIMU.exe` (compatível com **NetToPLCsim**, PLCSIM e CLPs S7 físicos, multiplataforma em Linux e Windows sem DLL externa).
  * Respeitar checkbox `Leia entradas` (`1143` em `DLG 264`) e IP configurado no componente (`+0x69864`).
- [x] **[F5-07]** Implementar **Arduino UNO cabável (`10220` / `0x27EC` / `0x822C` -> `0x0075c5a0`, `EDITAR_ARDUINO.cpp`, `DLG 278`)**:
  * Bornes padronizados no grid `3.0 u`: `PIN0..PIN13`, `A0..A5`, `5V`, `3.3V`, `VIN`, `GND`, `RESET`, botão de reset e LEDs TX/RX/L/ON.
  * Configuração individual Entrada/Saída por pino (`PIN0..PIN13`), representação simbólica esquemática padronizada no grid `3.0 u`, botão `Comunicação` e flag `Conecte ao simular`.
- [x] **[F5-08]** Implementar **Comunicação Serial Arduino (`0x008706c0` + `0x00871660`)** em thread assíncrona não-bloqueante (`9600` e `19200` baud, `8E1`), sincronizando estados dos pinos com firmware compatível.
- [x] **[F5-09]** Testes automatizados da Fase 5 (teste loop fechado Ladder -> S7-1200 -> Motor 3~; teste de protocolo S7 ISO-on-TCP contra mock TCP na porta local).

---

### FASE 6 — Editor de Símbolos `.lib`, Ferramentas de Vista/Impressão e Acabamento Final
*Fecha 100% das ferramentas de personalização, visualização e impressão do CADe_SIMU original (desenhos 2D e 3D das Barras 17 e 18 excluídos do escopo).*

- [x] **[F6-01]** Implementar **Leitor, Escritor e Gerenciador de Bibliotecas `.lib` (`Librerias.cpp` `0x008aa1b0` + `0x008ab4a0`, `LIBRERIAS.CFG`, `DLG 132`)** com redimensionamento automático de entrada conforme `[G-04]`.
- [x] **[F6-02]** Implementar **Editor Visual de Símbolos Customizados (`Simbolo.cpp` `0x008b50c0`, `0x008b6350`, `DLG 133`)**: canvas com zoom ajustável, snap (`Forzado de coordenadas` `1023`) no grid padronizado e ferramentas `LINEA`, `ELIPSE`, `ARCO`, `RELLENO`, `NUMERO` (pinos), `TEXTO`.
- [x] **[F6-03]** Implementar **Zoom Janela (`0x8007` `0x0043a9b0`)** (arrasto de retângulo de zoom no canvas) e **Zoom Anterior (`0x8003` `0x00439650`)** (pilha de histórico de viewport com atalho/botão na barra).
- [x] **[F6-04]** Implementar **Balde de Preenchimento de Cor (`Rellenar color`, ferramenta `6`, `0x8017` `0x00439310`)** aplicável a figuras fechadas (`tipo = 2, 3, 4, 5`).
- [x] **[F6-05]** Implementar **Apresentação Preliminar de Impressão (`Print Preview` `0xE109`)** e paridade exata dos formatos/legendas do **Cajetín (`DLG 130` & `DLG 204`)**: `A4 Vertical/Horizontal`, `A3 Formato 1/2`, `Personalizado` e caixas `Nenhum`, `Cajetín 1` e `Cajetín 2` com saída vetorial PDF fiel a 300 DPI.
- [x] **[F6-06]** Implementar **Exportar Imagem BMP/PNG direto da região desenhada (`0x8111` `0x00433d70`)** fiel ao recorte automático do original.
- [x] **[F6-07]** Alinhar **Localização nos 5 idiomas nativos (`DAT_00bd9580`: PT, ES, EN, FR, IT)** para menus, mensagens e propriedades nativas, preservando a regra do projeto de zero emojis.
- [x] **[F6-08]** Executar **Bateria Final E2E de Paridade 100%**: abrir, redimensionar ao grid (`[G-05]`), simular e salvar em round-trip `.cad` um conjunto completo de esquemas reais de v4.0 e V4.2 cobrindo todas as 17 barras esquemáticas + `cargo test` + `cargo clippy --all-targets -- -D warnings` + `cargo fmt --check`.

---

## 5. Resumo Quantitativo de Controle

| Fase | Escopo Principal | Itens TODO | Barras / Subsistemas Cobertos |
| :--- | :--- | :---: | :--- |
| **Transversal** | Padronização Grid & Redimensionamento | `5` (`G-01..G-05`) | Todo `.cad`, SVG e `.lib` em `6.0 u` / `48 px` |
| **Fase 0** | Saneamento `.cad`, Grid, Multipágina, `sim_speed` | `12` (`F0-01..F0-12`) | Correção de colisões Ghidra + motor multi-folha |
| **Fase 1** | Eletrotécnica Clássica Completa | `14` (`F1-01..F1-14`) | Barras 1, 2, 3, 4, 7, 8, 10 e 19 |
| **Fase 2** | Máquinas, Eletrônica de Potência, Relés Eletrônicos | `11` (`F2-01..F2-11`) | Barras 5, 6 e 11 |
| **Fase 3** | Detectores e Eletropneumática/Atuadores Nativos | `7` (`F3-01..F3-07`) | Barras 9 e 16 + `10550` |
| **Fase 4** | Lógica Digital/7-Seg, Ladder e GRAFCET | `10` (`F4-01..F4-10`) | Barras 12, 13 e 14 |
| **Fase 5** | CLPs Cabáveis, Arduino UNO, `PC_SIMU`, S7 TCP | `9` (`F5-01..F5-09`) | Barra 15 + ISO-on-TCP (`102`) + Serial (`COM`) |
| **Fase 6** | Editor `.lib`, Ferramentas de Vista/Impressão, E2E | `8` (`F6-01..F6-08`) | Ferramentas + Impressão + Validação Final *(Barras 17 e 18 2D/3D excluídas)* |
| **Total** | — | **`76` itens rastreáveis** | **17/17 Barras esquemáticas + 100% subsistemas CADe_SIMU** |
