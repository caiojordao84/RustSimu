# O que o importador traz dos exemplos .ct

[Voltar ao plano](README.md)

Uma classe recebida pelo importador descreve a compatibilidade com um arquivo. Só as entradas da [paleta própria](RustSimu.md) contam como peças do RustSimu. As classes históricas estão no [anexo de compatibilidade](Referencias.md#classes).

Medido em 27/12/2026. Em 275 arquivos, 2 trazem todos os objetos. Outros 74 perdem somente agrupamentos, que o relatório de importação já não lista. Em 199 apareceu outra omissão, que pode ser funcional, visual ou de documentação. Em 126 todas as peças do circuito chegam à folha e entram na simulação (eram 78): é o que conta o teste `quantos_exemplos_ficam_completos`. Em 30/12/2026 são 151; com o lote E ficam ao alcance 183, e os outros 92 precisam do digital ou do GRAFCET, que ficam para a 0.0.x. Todos devolveram uma folha em `schematic_from_ct_bytes`. Desde esse dia entram também os sensores analógicos (`PressSenseProp`, `ESenseProp` e `DispEncProp`): 25 nos exemplos, todos ligados à peça que mede. O comparador (`Comparator`) e os dois controladores (`LoopController` e `LoopControllerPID`) entram como as nossas peças FS495 a FS497, com os ajustes do ficheiro. As 16 válvulas proporcionais (`PropValve`) entram ligadas ao solenoide delas (`VSolProp`), e o carretel segue o pedido do circuito. Em 31/12/2026 são 180 completos. As 75 listas de peças (`PART_LIST`) entram como a nossa tabela, e as réguas (`R_SCHALT`) como a peça FS590, cada uma no cilindro dela.

O ensaio mediu importação. Uma folha vazia também pode abrir. A execução das sequências originais e a fidelidade dos ajustes exigem testes próprios. O relatório por arquivo está em [Exemplos-CT.csv](Exemplos-CT.csv).

## Tipos omitidos

A contagem é por objeto informado pelo importador e por arquivo distinto. As linhas podem compartilhar arquivos. O vínculo com FS identifica a função a investigar, sem supor que uma classe antiga seja a implementação da ficha atual.

| Classe .ct | Objetos | Arquivos | Função relacionada | Exemplo para reproduzir |
|---|---|---|---|---|
| `group` | 484 | 114 | Agrupamento de elementos | `A_6_11.CT` |
| `OutputQD1` | 365 | 65 | FS546 | `Grafcet/TP201_09l.ct` |
| `SwitchD` | 372 | 64 | FS545 | `Grafcet/TP201_09l.ct` |
| `DIAGRAM` | 51 | 51 | FS594 | `TP101/TP101_17.ct` |
| `AndD1` | 200 | 49 | FS553 | `Grafcet/TP201_09l.ct` |
| `NotD1` | 101 | 39 | FS560 | `Grafcet/TP201_09l.ct` |
| `OrD1` | 112 | 36 | FS557 | `TP201L/TP201_04l.ct` |
| `SelfMaintainingRelayD1` | 84 | 33 | FS566 | `Grafcet/TP201_09l.ct` |
| `GRAPHRECT` | 355 | 29 | FS575, FS576, FS577, FS578, FS579 | `Grafcet/Grafcet01.ct` |
| `LogoBox` | 28 | 28 | FS561 | `Grafcet/TP201_09l.ct` |
| `SwitchOnDelayD1` | 82 | 25 | FS562 | `d_23.ct` |
| `DXF` | 16 | 16 | Desenho vetorial livre | `TP102/TP102_02.ct` |
| `AccPneu2` | 21 | 15 | FS008, FS009 | `TP111/TP111_03.ct` |
| `SwitchOffDelayD1` | 30 | 15 | FS563 | `d_23.ct` |
| `TimeSwitchD` | 24 | 13 | FS570 | `digital/d_01.ct` |
| `ImpulseRelayD1` | 34 | 12 | FS567 | `d_23.ct` |
| `XorD1` | 51 | 11 | FS559 | `digital/d_05.ct` |
| `GRAPHIO` | 9 | 9 | FS583 | `Grafcet/Grafcet05.ct` |
| `ForAndBackCounterD1` | 25 | 8 | FS571 | `TP202L/TP202_08l.ct` |
| `ImpulseGeneratorD1` | 9 | 8 | FS572 | `digital/d_02.ct` |
| `SwitchSaveOnDelayD1` | 9 | 6 | FS565 | `TP202L/TP202_07l.ct` |
| `PressureSwitchE` | 5 | 5 | RS7577, desde 31/12/2026 | `TP201/TP201_10.ct` |
| `DV_P1` | 4 | 4 | FS058 | `Grafcet/Grafcet18.ct` |
| `SourceFalseD` | 4 | 4 | FS549 | `TP202L/TP202_08l.ct` |
| `DDEInput` | 3 | 3 | FS499 | `Grafcet/TP201_09gc_EP.ct` |
| `DDEOutput` | 3 | 3 | FS498 | `Grafcet/TP201_09gc_EP.ct` |
| `TimerClosedP` | 3 | 3 | FS064 | `TP101_17.ct` |
| `NorD1` | 8 | 3 | FS558 | `digital/d_12.ct` |
| `BufferD` | 12 | 3 | FS547 | `digital/d_27.ct` |
| `CheckValvePilotOperatedP` | 4 | 2 | FS053 | `TP102/TP102_09.ct` |
| `SourceTrueD` | 2 | 2 | FS548 | `TP202L/TP202_12l.ct` |
| `AndRampD1` | 14 | 2 | FS554 | `digital/easyport.ct` |
| `QuickStepper` | 1 | 1 | FS090 | `demo_02.ct` |
| `TERM_DIAG` | 1 | 1 | Tabela de bornes | `demo_09.ct` |
| `NandD1` | 1 | 1 | FS555 | `digital/d_03.ct` |
| `WipingRelayD1` | 1 | 1 | FS568 | `digital/d_20.ct` |
| `AsynchronousImpulseGeneratorD1` | 2 | 1 | FS573 | `digital/d_32.ct` |

## Objetos encontrados na folha que ainda merecem ensaio

A coluna de arquivos conta em quantas folhas o código permaneceu após importar. Uma classe convertida para outro tipo pode já aparecer pelo identificador do RustSimu. Cada nome abaixo é observado, inclusive quando a paleta não oferece atalho.

| Classe de destino | Arquivos | Função relacionada | Exemplo |
|---|---|---|---|
| `PPE2` | 44 | FS004 | `SHOWS/dida_002.ct` |
| `PVP1` | 9 | FS067, FS068, FS069, FS070, FS071 | `TP101/TP101_13.ct` |
| `PRV` | 5 | FS004, FS005 | `TP101_TB/A_1_06.CT` |
| `PVS4` | 133 | FS051, FS061, FS062 | `A_6_11.CT` |
| `PVG2` | 10 | FS064, FS086 | `SHOWS/dida_106.ct` |
| `PVG3` | 3 | FS065, FS087 | `TP101_TB/B_5_22.CT` |
| `PAZ1` | 3 | FS063 | `TP102/TP102_02.ct` |
| `PG1` | 8 | FS088 | `TP102/TP102_04.ct` |
| `PG2` | 8 | FS089 | `TP102/TP102_04.ct` |
| `PVG1` | 11 | FS085 | `SHOWS/dida_100.ct` |
| `Generator` | 21 | FS410, FS411 | `TP111/TP111_06.ct` |
| `VMeter` | 16 | FS421 | `TP111/TP111_01.ct` |
| `152841` | 38 | FS069, FS114, FS123, FS435 | `SHOWS/dida_100.ct` |

## Como reproduzir

1. Usar os arquivos de `$RUSTSIMU_CT` com extensão `.ct` ou `.CT`. O CSV contém caminhos relativos.
2. Aplicar `rustsimu_core::files::ct::schematic_from_ct_bytes` e `dropped_objects` aos mesmos bytes. Contar os objetos omitidos por tipo e os arquivos por conjunto de tipos.
3. Conferir os tipos dos itens da folha, incluindo `qet_type` no tipo 20000. As configurações iniciadas por `VALV:` entram juntas no relatório.
4. Para promover uma entrada, ligar o circuito, conferir bornes e TAGs, medir o estado sob estímulo, retirar o estímulo e reabrir após salvar em TOML. Comparar com o resultado esperado, inclusive tempo e posição de repouso.

Os exemplos permanecem no local de origem. Nenhum projeto de terceiros acompanha este levantamento.
