# Peças de pneumática e hidráulica a redesenhar

Lista das peças que passam para o estilo dos cilindros novos. Os nomes entre parênteses são os códigos das peças no programa.

## Regras do estilo

| Regra | Valor |
|---|---|
| Escala | 8 px do SVG = 1 unidade da folha |
| Traço | 1 px, preto, sem preenchimento |
| Distância entre bornes | múltiplo de 24 px, na horizontal e na vertical |
| Borne | círculo de raio 4, vermelho, classe `qet-terminal` |
| Ligação do corpo ao borne | triângulo de 8 × 8 px, vazio no ar e cheio no óleo (ISO 1219) |
| Camadas | um nome em inglês por parte (`Piston`, `Rod`, `Spring`...) |
| Ficheiros | `_rest` e `_act`, com as mesmas camadas e os bornes no mesmo sítio |

Entre `_rest` e `_act` o programa calcula as posições intermédias. As peças marcadas com "só repouso" precisam de um ficheiro.

## Feito

- [x] Cilindro de ar de simples efeito (`PAL1`), opção A: o corpo comum aos de óleo, via 1 e respiro por fora do corpo
- [x] Cilindro de ar de duplo efeito (`PAL2`), opção A: o corpo comum aos de óleo, vias 1 e 2 com triângulos vazios

## 1. Válvulas direcionais: um conjunto de partes

As válvulas montam-se com partes, que servem as fixas e as configuráveis, de ar e de óleo. As partes estão em `pecas_valvula.rs` e as válvulas da biblioteca em `valvulas_fixas.rs` (em `crates/rustsimu-core/src/symbols/pneu/`).

As medidas vêm dos desenhos em `crates/rustsimu-core/desenhos/`: casas de 48 px, vias a 24 px, bornes a 72 px (9 u) uns dos outros. Os projetos gravados antes (versão 3 da grelha) são religados ao abrir.

Adiado (decisão de 21/12/2026): os acionamentos novos da folha `actuators.svg` (tração, empurrar e puxar, duas posições, chave, comando auxiliar, pedal bidirecional e com mola, alavanca com mola e com rolete, came, travas, sensíveis, pressão direta, piloto por despressurização, diferenciais, comandos em paralelo, solenoides biestável, de bobinas opostas e proporcional, motor, térmico, realimentação, e as combinações de solenoide com piloto). Cada um tem de entrar nas opções da válvula configurável.

**Casas** (só repouso; o programa desliza o corpo)

- [x] Caixa de uma casa, para 2 e 3 vias
- [x] Caixa de uma casa, para 4 e 5 vias
- [x] Seta de passagem a direito e seta na diagonal
- [x] Via fechada ("T")
- [x] Centro em circulação (P ligado a T)
- [x] Escape de ar

**Acionamentos** (repouso e atuado)

- [x] Mola
- [x] Mola pneumática
- [x] Solenoide
- [x] Piloto pneumático
- [x] Solenoide com piloto (servopilotada)
- [x] Manual geral
- [x] Botão
- [x] Botão cogumelo
- [x] Alavanca
- [x] Alavanca com retenção
- [x] Pedal
- [x] Apalpador
- [x] Rolete
- [x] Rolete escamoteável

**Válvulas de ar que ficam prontas com estas partes**

- [x] 3/2 botão (`PVWM1`), 3/2 rolete (`PVWM3`), 5/2 seletor (`PVWM8`)
- [x] 3/2 piloto (`PVWP1`), 5/2 piloto (`PVWP3`), 5/2 duplo piloto (`PVWP4`)
- [x] 3/2 solenoide (`PVWE1`), 5/2 solenoide (`PVWE4`), 5/2 duplo solenoide (`PVWE3`)
- [x] 5/3 centro fechado (`PVWE5`), centro em escape (`PVWE5E`), centro sob pressão (`PVWE5P`)
- [x] Fim de curso pneumático 3/2 (`PSG1`)
- [x] Configuráveis 3/2, 5/2 e 5/3 (`VALV:`)

**Válvulas de óleo que ficam prontas com estas partes**

- [x] 4/2 solenoide (`HV42E`), 4/2 alavanca (`HV42M`)
- [x] 4/3 centro fechado (`HV43F`), 4/3 centro em circulação (`HV43C`)
- [x] Configuráveis 4/2 e 4/3 (`VALV:`)

## 2. Outras válvulas de ar

Desenhadas em `crates/rustsimu-core/src/symbols/pneu/valvulas_ar.rs` (os temporizadores em `valvulas_fixas.rs`), à escala das válvulas direcionais. Medidas aprovadas nos SVG de `crates/rustsimu-core/desenhos/outras-valvulas-ar/` (revistos a 22/12/2026). Nas peças com esfera, a simulação põe-na do lado da via com menos pressão.

- [x] Reguladora de caudal com retenção (`PVS4`): bornes a 9 u; esfera assente (regulada) ou solta (livre)
- [x] Válvula de alternância, OU (`PVS1`): esfera à direita ou à esquerda
- [x] Válvula de duas pressões, E (`PVS3`): só repouso
- [x] Escape rápido (`PVS2`): de 1 para 2, ou de 2 para o escape
- [x] Reguladora de pressão (`PVP1`): só repouso
- [x] Temporizador NF (`PVG2`) e NA (`PVG3`): válvula 3/2 pilotada, com reguladora e depósito entre o piloto e o borne 12

## 3. Fontes e tratamento de ar

Desenhadas em `crates/rustsimu-core/src/symbols/pneu/valvulas_ar.rs`. Medidas aprovadas nos SVG de `crates/rustsimu-core/desenhos/fontes-ar/` (revistos a 22/12/2026).

- [x] Fonte de ar comprimido (`PPE1`): círculo com triângulo vazio; o borne não mudou
- [x] Unidade de conservação (`PRV`): versão simplificada (filtro, reguladora, manómetro) num invólucro a traço-ponto; os bornes passaram de 78 u para 18 u e os projetos antigos religam-se ao abrir
- [x] No gerador de vácuo (`PAV1`), o ar comprimido entra pela via 1 e sai pelo escape atmosférico 3. Com alimentação, a via 2 gera vácuo. O borne 2 fica 6 u abaixo da entrada, com o sinal de sucção (∧) acima dele.

## 4. Cilindros e motores

- [x] Cilindro de óleo de duplo efeito (`HCILD`): o corpo do de ar, com triângulos cheios e vias A e B; o B passou de 18 u para 15 u (projetos antigos religam-se ao abrir)
- [x] Cilindro de óleo de simples efeito (`HCILS`): o corpo do de ar com mola, via A
- [x] Motor pneumático (`PAR2`), opção A. Triângulos vazios e vias 1 e 2. Os dois arcos à esquerda indicam giro, sem atribuir um sentido. Uma via precisa de alimentação e a outra de descarga para o escape ou para a atmosfera. A pressão retida com o centro fechado não sustenta o giro.
- [x] Motor hidráulico de dois sentidos (`HMOTO`), opção A. Triângulos cheios e vias A e B. A seta externa acompanha o sentido calculado pela simulação. A → B corresponde ao sentido horário e B → A ao anti-horário. Em repouso, a seta desaparece.

Os dois motores têm bornes a 9 unidades (72 px), com o eixo livre à direita. O módulo `pneu/motores.rs` incorpora os pares `air_motor` e `hydraulic_motor` de `cilindros-motores/`. O sentido inverso usa os atributos `data-reverse` do arco e da ponta, como no motor 10509.

SVG para rever em `crates/rustsimu-core/desenhos/cilindros-motores/`.

**Atuadores com a eletroválvula embutida** (repouso e atuado)

O módulo `pneu/atuadores.rs` desenha os cilindros, a garra e o atuador rotativo e incorpora os SVGs do motor reversível. Os solenoides ficam sob o corpo, entre os bornes Y1± e Y2±, que mantêm as posições originais. A haste, o carro, as maxilas e o ponteiro acompanham a simulação em passos de 2% do curso. O código da válvula fica por cima do corpo. Os SVGs de referência ficam em `atuadores-eletrovalvula/`.

Revisão dos motores (opção A, 2026-12-22): a haste e o êmbolo têm o fundo da folha e ficam à frente da mola e das paredes (o SVG leva `data-ordem="documento"`); a mola ajusta o passo ao curso; o cilindro sem haste tem guia; o magnético tem a faixa isolada; a garra tem mordentes em L; o atuador rotativo tem o corpo semicircular e o curso de 180°. Os cilindros de óleo `HCILD`/`HCILS` seguem o mesmo desenho, com as letras A e B nas vias e o respiro do simples efeito por fora do corpo. Os motores elétricos 1000–1012 também foram redesenhados, com a seta de giro por fora da carcaça. Os nomes dos bornes elétricos vêm sempre das propriedades.

Atuador linear elétrico 10550 (opção A, 2026-12-24): tem o corpo, a haste, a ponteira e o curso dos cilindros, e é desenhado em `pneu/atuadores.rs`. O motor roda o fuso e a porca leva a haste, que deixa o fuso à vista. Na caixa de comando, por baixo, o triângulo cheio é o comando ativo (`AV` ou `RET`); a haste fica onde parou quando o comando acaba. Os bornes não mudaram de sítio.

Vias de ar dos atuadores com eletroválvula (2026-12-22): os atuadores 10500–10509 passaram a ter os bornes dos solenoides por cima do corpo e, por baixo, a alimentação 1 e os escapes 3/5 da válvula embutida, no estilo das válvulas; só se movem com ar comprimido na via 1. A ventosa 10507 recebe ar comprimido na via 1 para o ejetor e solta-o pelo escape 3. Regra permanente: nenhuma peça de ar ou óleo fica sem as vias desenhadas (teste `todas_as_pecas_de_ar_e_oleo_mostram_as_vias`).

- [x] Simples efeito, retorno por mola (`10500`)
- [x] Simples efeito, avanço por mola (`10501`)
- [x] Dupla ação (`10502`)
- [x] Sem haste (`10503`)
- [x] Magnético, para sensores reed (`10504`)
- [x] Haste passante (`10505`)
- [x] Garra paralela ou angular (`10506`)
- [x] Ventosa com gerador de vácuo (`10507`). Ligue a via 2 do gerador `PAV1` ao borne superior 1 da ventosa. Com vácuo, a ventosa se comprime e segura a peça. Quando o vácuo cessa, a peça é liberada. Sem tubo, Y1+ e Y1− comandam o gerador integrado. Os SVGs `fontes-ar/vacuum_suction_cup_rest.svg` e `fontes-ar/vacuum_suction_cup_act.svg` são incorporados ao programa.
- [x] Ventosa simples (`PAV1S`), na paleta de fluidos em Cilindros e motores: só a via 1, para ligar à via 2 do gerador `PAV1`, sem gerador integrado nem bornes elétricos. Com vácuo na via 1, agarra a peça. Os vacuostatos 7576/7588 vigiam a ventosa (10507 ou `PAV1S`) ou o gerador `PAV1` com a mesma TAG; com a TAG de origem `-P`, a única ventosa da folha. O pressostato de ar (`PSW1`, `PEW`) fecha a partir da pressão escrita no valor ("4 bar"); sem valor, com qualquer pressão; nunca com vácuo. Os SVG estão em `vacuo-blocos-ar/`, com um terceiro estado: a peça encostada, sem força que a segure.
- [x] Atuador rotativo (`10508`)
- [x] Motor pneumático reversível (`10509`), opção A. A seta externa à esquerda deixa o eixo livre. Com a válvula de fábrica 5/3C, Y1 gira no sentido horário e Y2 no anti-horário. Sem comando ou com os dois comandos ativos, o motor para, a seta desaparece e a marca mantém o último ângulo. A marca percorre uma órbita de 9 px em passos de 1% da volta. A paleta, a simulação e a exportação usam os SVGs incorporados `atuadores-eletrovalvula/reversible_air_motor_rest.svg` e `reversible_air_motor_act.svg`.

## 5. Hidráulica: central e válvulas

- [x] Reservatório (`HTANQ`): só repouso
- [x] Bomba de caudal constante (`HBOMB`): repouso e a rodar
- [x] Acumulador de gás (`HACUM`): vazio e cheio
- [x] Limitadora de pressão (`HLIMP`): fechada e a descarregar
- [x] Válvula de retenção (`HRETN`): fechada e aberta
- [x] Reguladora de caudal (`HREGB`): só repouso
- [x] Reguladora de caudal com retenção (`HREGU`): repouso e atuado

- [x] Bloqueio e pressão (40 peças, `HCORT` a `HCARF`): aprovados em 28/12/2026. As vias e os estados de cada uma estão em `symbols/pneu/bloqueio_oleo/tabela.rs`
- [x] Caudal, atuadores e medida (20 peças, `HBOC` a `HVAZM`): aprovados em 28/12/2026. As vias de cada uma estão em `symbols/pneu/caudal_oleo.rs`, `cilindro.rs`, `atuadores_oleo.rs` e `medida_oleo.rs`

Opção A da revisão (2026-12-23), em `crates/rustsimu-core/desenhos/hidraulica/`. As peças de duas vias têm 9 u (72 px) entre a de cima e a de baixo, como as válvulas; os projetos antigos religam-se ao abrir (versão 6 da grelha). O código lê os SVG em `pneu/svg_editaveis.rs`: os bornes saem dos círculos `qet-terminal` e os nomes das vias do grupo `Port_Names`.

## 6. Sensores e medição

- [x] Manómetro de ar (`152841`) e de óleo (`HMANO`): só repouso; a leitura aparece dentro do círculo
- [x] Pressostato de ar (`PSW1`) e de óleo (`HPRES`): repouso e atuado
- [x] Conversor de pressão em sinal elétrico (`PEW`): repouso e atuado
- [x] Vacuostatos eletrónicos NA (`7576`) e NF (`7588`): sem vácuo e com vácuo

Opção A da revisão (2026-12-23), em `crates/rustsimu-core/desenhos/sensores-medicao/`. O pressostato de ar e o conversor têm o contacto desenhado por cima do corpo (13–14 e A1–A2), que fecha com a pressão e também se liga por cabos; os nomes vêm das propriedades da peça e é a folha que os escreve. Os vacuostatos têm `+`, `-` e `Q` por cima e a tomada de vácuo `1` por baixo; continuam a seguir a ventosa ou o gerador pela TAG. O pressostato de óleo (`HPRES`) só tem a tomada de óleo e comanda o contacto da mesma TAG.

## Fora desta lista

Os símbolos do QElectroTech ficam com o desenho de origem.
