# Fluidos: válvula configurável e tubos

Lê isto antes de mexer no desenho de uma válvula direcional, num acionamento, na
cor dos tubos ou no painel da válvula. As regras da grelha do `SKILL.md` valem
aqui também.

## Onde está cada coisa

| O quê | Onde |
|---|---|
| Configuração, código, bornes, tabela de vias, desenho | `src/pneu/valvula.rs` |
| Painel de propriedades | `src/ui/valve_panel.rs` (mensagem `Message::SetValveConfig`) |
| Simulação (quem empurra o carretel) | `step_fluids` e `mirror_configurable` em `src/sim/fluids.rs` |
| Motor de ar, vácuo | `crates/ct-parser/src/motor.rs` (`Dispositivo::Direcional`, `marca_vacuo`) |
| Cor e leitura do tubo | `src/pneu/pressao.rs` (`pintura`, `texto`) |
| Testes | `tests/fase10_tests.rs`, testes de `pneu::valvula` |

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

## Grelha da válvula

- O corpo vai de y = 48 a y = 144 px. Os bornes de cima ficam em y = 0, os de baixo em y = 192, e as vias descem 48 px até ao borne.
- As vias ficam a 48 px umas das outras, na coluna `48 × col`. As casas têm 96 px de largura (2, 3 ou 4 vias) ou 144 px (5 vias ou mais).
- A casa inicial fica por baixo dos bornes. A casa `i` desenha-se em `x = −24 + W·(i − inicial)`.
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
- **Mudar a forma.** Tudo vem de `svg_na_posicao` e `desenha_lado`. Depois de mudar, gera um PNG de várias configurações em várias posições e olha para ele. O teste `bornes_na_grelha_e_iguais_em_todas_as_posicoes` só apanha bornes fora do sítio.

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
- **Leitura ao passar o rato:** `SimState::tube_reading` e `draw_tube_reading` em `canvas_view.rs`.
