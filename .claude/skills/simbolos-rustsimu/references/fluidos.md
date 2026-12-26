# Fluidos: válvula configurável e tubos

Lê isto antes de mexer no desenho de uma válvula direcional, num acionamento, na
cor dos tubos ou no painel da válvula. As regras da grelha do `SKILL.md` valem
aqui também.

## Onde está cada coisa

| O quê | Onde |
|---|---|
| Configuração, código, bornes, tabela de vias, desenho | `crates/rustsimu-core/src/symbols/pneu/valvula.rs` |
| Painel de propriedades | `crates/rustsimu-app/src/sheet/properties/fluids.rs` (`valve_rows`, `side_rows`) |
| Simulação (quem empurra o carretel) | `step_fluids` e `mirror_configurable` em `crates/rustsimu-core/src/sim/fluids.rs` e `sim/fluids/` |
| Motor de ar, vácuo | `crates/fluidos/src/motor.rs` e `motor/` (`Dispositivo::Direcional`, `marca_vacuo`) |
| Cilindros de ar (estilo novo): desenho, bornes, ar nas câmaras | `crates/rustsimu-core/src/symbols/pneu/cilindro.rs`; peças por fazer em `Docs/normas/Pecas-Fluidos-Novo-Estilo.md` |
| Cor e leitura do tubo | `crates/rustsimu-core/src/symbols/pneu/pressao.rs` (`pintura`, `texto`) |
| Central hidráulica, válvulas de óleo, manómetros, pressostatos, conversor e vacuostatos (SVG editáveis) | `crates/rustsimu-core/src/symbols/pneu/svg_editaveis.rs`, ficheiros em `crates/rustsimu-core/desenhos/hidraulica` e `sensores-medicao`. Os bornes saem dos círculos `qet-terminal`; as vias têm o nome no grupo `Port_Names`; os bornes elétricos não têm texto (nome em `item.pins`, escrito pela folha com `rotulos_eletricos_da_peca`). |
| Testes | `crates/rustsimu-core/tests/fluidos/`, testes de `pneu::valvula` |

## A válvula é um código, não uma classe

Uma válvula configurável não tem conceito nem ficheiro. A configuração inteira fica
em `qet_type` e em `symbol_id` como texto:

```
VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;DOM=E;Q=360;T=descrição
```

| Campo | Significado |
|---|---|
| `M` | meio: `AR` ou `OL` (óleo) |
| `V` | número de vias: 2, 3, 4, 5, 6 ou 8 |
| `C` | casas da esquerda para a direita, separadas por `/`. Cada ligação é `a-b`, e as ligações juntam-se com `.`. `X` é uma casa toda fechada. |
| `I` | casa inicial (índice) |
| `R` | reversível (só a marca) |
| `E`, `D` | acionamento esquerdo e direito (ver abaixo); `-` é lado vazio |
| `DOM` | sinal dominante: `E`, `D` ou nenhum |
| `Q` | caudal nominal em l/min |
| `T` | descrição escrita à mão; vai sempre no fim, porque pode ter `;` |

Tokens de acionamento, combináveis com `+`:

| Token | Acionamento |
|---|---|
| `MOLA` | retorno por mola |
| `PIL`, `PILX` | servopilotada, e a versão com alimentação externa |
| `MPN`, `MPNX` | mola pneumática, e a versão com alimentação externa |
| `MAN:GER/BOT/COG/ALV/ALR/PED` | manual: geral, botão, cogumelo, alavanca, alavanca com retenção, pedal |
| `MEC:APA/ROL/ESC` | mecânico: apalpador, rolete, rolete escamoteável |
| `EL:SOL/PIL/SPI` | solenoide, piloto pneumático, solenoide com piloto |

Mudar a configuração muda o código; o cache de SVG gera o desenho na hora
(`svg_symbol::get_parsed_svg` reconhece o prefixo `VALV:`). Por isso não há nada a
registar na paleta: as predefinições vêm de `ConfigValvula::predefinicoes()`.

**Uma regra para não partir projetos.** `de_codigo(codigo())` tem de devolver a mesma
configuração. Um campo novo entra no código com um valor por omissão que o código
antigo já representa, e o teste `o_codigo_guarda_tudo` ganha esse campo.

## Outras válvulas de ar

`PVS1`, `PVS2`, `PVS3`, `PVS4`, `PVP1`, `PPE1`, `PRV` e `PAV1` desenham-se em `pneu/valvulas_ar.rs`, com as partes de `pecas_valvula.rs` (estrangulamento, retenção, seta de regulação, invólucro a traço-ponto, depósito de cantos redondos), nas medidas aprovadas em `crates/rustsimu-core/desenhos/outras-valvulas-ar`. O leitor de SVG só conhece um tracejado, por isso o traço-ponto sai em segmentos (`involucro`). As que têm esfera (`tem_esfera`) são animadas: a simulação põe `timer_elapsed_ms` a 1000 quando a via 2 tem mais pressão do que a 1. Os temporizadores `PVG2`/`PVG3` são direcionais de `valvulas_fixas.rs` com `Montagem::atraso`.

## Grelha da válvula

Medidas dos desenhos do utilizador em `crates/rustsimu-core/desenhos/` (versão 4 da grelha). Os bornes de antes estão em `pneu/bornes_v3.rs`, para religar os projetos antigos.

- O corpo vai de y = 12 a y = 60 px. Os bornes de cima ficam em y = 0, os de baixo em y = 72 (9 u), e as vias descem 12 px até ao borne. O triângulo de escape tem 8 px de altura e a ponta no centro do borne (y = 72), com um traço de 4 px entre a base da casa e ele.
- As vias ficam a 24 px (3 u) umas das outras, na coluna `24 × col`. As casas têm 48 px de largura (2, 3 ou 4 vias), 72 px (5 ou 6) ou 96 px (8).
- A casa inicial fica por baixo dos bornes. A casa `i` desenha-se em `x = −12 + W·(i − inicial)`.
- Comandos com eixo a y = 24 e molas a y = 48; um lado só com um deles fica a meia altura (36), salvo se tiver borne, que fica sempre em y = 24.
- Traço de 1 px. Números das vias com 6,5 px e `data-texto="exato"`, 8 px à esquerda da via (9 no óleo).
- O carretel desloca-se `pos × W`. Os bornes não se mexem com o carretel.

| Vias | Em cima | Em baixo |
|---|---|---|
| 2 | 2 | 1 |
| 3 | 2 | 1, 3 |
| 4 | 4, 2 | 1, 3 |
| 5 | 4, 2 (colunas 0 e 2) | 5, 1, 3 |
| 6, 8 | pares | ímpares |

- **Nomes das vias.** Óleo com 4 vias: 1 = P, 2 = B, 3 = T, 4 = A. No ar, as vias 3, 5 e 7 são escapes e levam o triângulo.
- **Pilotos.** Seguem a ISO 5599: 14 liga 1 a 4, 12 liga 1 a 2, 10 é o piloto de repouso. Se os dois lados derem o mesmo número, o direito ganha o sufixo `b`. A alimentação externa é 84 à esquerda e 82 à direita; a mola pneumática externa é 81 e 83.
- **Bornes de piloto.** Ficam além do curso extremo do acionamento, numa coluna fixa da grelha (`grelha_fora`). Assim não se sobrepõem à caixa em nenhuma posição. O piloto elétrico desenha-se por fora de tudo.
- **Mudar a forma.** Cada parte é uma função de `pecas_valvula.rs`; `desenha` e `desenha_lado` juntam-nas. O espaço reservado antes dos bornes de piloto (`ELEMENTO`) não acompanha o desenho, para não mover bornes. Depois de mudar, gera um PNG de várias configurações em várias posições e olha para ele. O teste `bornes_na_grelha_e_iguais_em_todas_as_posicoes` só apanha bornes fora do sítio.

## Posições e estados do motor

O motor conhece `Acionado`, `Repouso`, `Centro` e `Quarta`. A correspondência é:

| Casa | Estado |
|---|---|
| 0 (esquerda) | `Acionado` |
| última | `Repouso` |
| 1, numa válvula de 3 casas | `Centro` |
| a restante, numa de 4 | `Quarta` |

É a mesma tabela das 5/2, 3/2, 5/3, 4/2 e 4/3 antigas. O teste
`predefinicoes_tem_as_tabelas_das_valvulas_antigas` garante que cada predefinição liga as
mesmas vias que a válvula antiga em cada estado.

`alvo(atual, esq, dir)` decide a casa seguinte:
- um comando à esquerda leva à casa 0, um à direita leva à última;
- cada mola devolve ao seu lado; com duas molas vai para o centro (3 casas) ou para a inicial;
- com os dois lados ativos manda o dominante; sem dominante, a válvula fica onde está.

## Tubos

- O tubo é o tipo 4005 (`model::TUBO`); `subvariant = 1` é óleo. A ferramenta do óleo é o código 4025, convertido em 4005 + 1 ao gravar o segmento.
- O tubo segue as regras de 90° do fio, mas não recebe numeração automática.
- **Cor em simulação** (`pressao::pintura`): uma escala contínua até 10 bar no ar e 250 bar no óleo. O vácuo tem cor própria. Um tubo de óleo em peças de ar, ou o contrário, pinta-se com a cor de erro e entra em `mixed_fluid_wires`.
- **Leitura ao passar o rato:** `SimState::tube_reading` e `sheet::sheet_view::tube_reading_at`.

## Atuadores com eletroválvula embutida (10500–10509)

São `SymbolDef` elétricos, mas o desenho sai de `pneu/atuadores.rs` (a ventosa 10507 e o motor 10509 são SVG em `crates/rustsimu-core/desenhos`): `svg_paths()` devolve chaves `ATUADOR:<tipo>:<posição>:<sentido>`, que `svg_symbol::get_parsed_svg` gera a pedido. Na folha e na exportação, `atuadores::chave` escolhe a chave pela `actuator_pos_permille` (passos de 20 ‰) e, no motor 10509, pelo `motor_dir`. Corpo, êmbolo, haste e mola são os de `cilindro.rs` (canto (−4,−16), êmbolo de 28 a 108 px).

- Bornes (`atuadores::pinos`, a única fonte): os elétricos primeiro (`Y1±`, `Y2±`, a −6 u; −9 u no sem haste 10503), com os solenoides por baixo deles e o tracejado até ao corpo; depois as vias de ar (`atuadores::vias`) a 9 u: a alimentação `1` sempre primeiro e os escapes `3`/`5` com o triângulo, como nas válvulas (5, 1, 3 da esquerda para a direita).
- Os nomes das vias não se editam (`atuadores::e_via`, `SymbolDef::named_pins`): os campos `item.pins[4..9]` guardam a configuração do atuador (TAG das bobinas, fins de curso, válvula).
- Simulação: só se move com ar na via 1 (`air_on_port_1`, pressão do passo anterior dos fluidos; óleo não conta); a mola de 10500/10501 trabalha sem ar. A ventosa 10507 só faz vácuo com Y1 ligado e ar na via 1.
- Projetos até à versão 4 da grelha e `.cad` do CADe_SIMU: `grid_migration` religa os cabos dos solenoides (eram a 12 u, por baixo).
- O valor (`5/2B`) e o curso na simulação ficam debaixo da etiqueta (`sheet::tag::actuator_text_pos`).
