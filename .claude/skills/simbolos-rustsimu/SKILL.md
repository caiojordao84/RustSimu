---
name: simbolos-rustsimu
description: Corrige, adapta e cria os símbolos das peças do RustSimu (comando e potência, pneumática, hidráulica) na grelha do programa (1 u = 8 px, módulo de 48 px, contactos com 96 px de altura), com o aspeto do CADe_SIMU e as normas IEC 60617 e ISO 1219-1, usando as folhas do Indutorial e as normas em Docs/refs-skill como referência visual. Usa sempre esta skill quando o pedido envolver o desenho de uma peça da biblioteca: um símbolo errado ou marcado na folha de prova, uma comparação com o CADe_SIMU, uma peça nova, uma peça que se desenha igual a outra, bornes desalinhados ou peça com altura diferente das outras, um SVG de simbolos/IEC, os comandos LINE/POLI de src/symbols, ou o desenho de uma válvula (também a válvula configurável VALV: e os seus acionamentos), cilindro, bomba ou tubo de ar/óleo em crates/rustsimu-core/src/symbols/pneu, mesmo que o pedido não diga "símbolo".
---

# Símbolos do RustSimu

Cada peça tem **um** desenho nosso, na grelha do programa, com os bornes exatamente onde a
simulação os liga. O que se quer é que uma folha do RustSimu se leia como uma do CADe_SIMU:
peças da mesma família com a mesma altura, fases alinhadas, números e etiquetas no mesmo sítio.

## Quem manda na forma

1. **O CADe_SIMU.** Quando o utilizador compara com o CADe_SIMU, o desenho do CADe_SIMU manda (ou fica muito próximo dele). Os nomes das famílias diferem; ver "Famílias" abaixo.
2. **A norma.** IEC 60617 para o elétrico; ISO 1219-1 para pneumática e hidráulica. Decide o que o CADe_SIMU não mostra.
3. **O Indutorial** (`Docs/refs-skill/indutorial-*.pdf`): só para ver o símbolo e conferir o nosso. A licença deles proíbe republicar os ficheiros como biblioteca: não se copia geometria dos DWG/DXF nem se convertem os ficheiros deles. O desenho é nosso, com as medidas da grelha.

`Docs/refs-skill/` não vai para o repositório (está no `.gitignore`): tem normas pagas e PDFs de terceiros. Para procurar uma referência:

```bash
.claude/skills/simbolos-rustsimu/scripts/ref.sh procura "circuit breaker"
.claude/skills/simbolos-rustsimu/scripts/ref.sh pagina <pdf> <pág> [<x> <y> <w> <h>]   # região a 300 dpi
```

Os PNG vão para `$SAIDA` (usa a pasta de rascunho da sessão). O PDF da ISO 1219-1 é imagem: abre a página.

## A grelha

Todas as medidas em px do SVG; entre parênteses, unidades da folha (`conn_pos`).

| Medida | Valor |
|---|---|
| Unidade | 1 u = 8 px. Origem do SVG (0,0) = âncora da peça = borne de cima à esquerda. |
| Passo da grelha | 24 px (3 u). Todo o `conn_pos` é múltiplo de 3. |
| Módulo | 48 px (6 u): distância entre fases vizinhas (1→3→5, L1→L2→L3, polos de um disjuntor). |
| Contactos lado a lado | 72 px (9 u): NA+NF de botões, contactos duplos, fins de curso duplos. |
| Comutador | bornes de baixo a 0 e 48 px, comum em cima a 24 px. |
| **Altura padrão** | **96 px (12 u)** de borne a borne: contactos, botões, bobinas, contactores, disjuntores, fusíveis, relé térmico, diferenciais. É a altura de quase todas as peças com bornes em cima e em baixo (132 de 152): uma peça de comando ou potência com outra altura está errada até prova em contrário. |
| Exceções de altura | 168 px (21 u): disjuntores termomagnéticos 6008–6012 (no CADe_SIMU também são mais altos, por causa da caixa térmica/magnética). Motores e eletrónica de potência: 144 ou 192 px. |

### Zonas de uma peça de 96 px

```
 y=0    ● borne de cima        | número do borne em x+8..x+24, y 0..24  (não desenhar aqui à direita)
 y=0-24   condutor
 y=24-72  corpo: lâmina, bobina (caixa 64×32 em y 32..64), fusível...
 y=48     o comando (botão, punho, térmico) chega à lâmina por aqui, vindo da esquerda
 y=72-96  condutor                | número do borne em x+8..x+24, y 72..96
 y=96   ● borne de baixo
```

- **À esquerda (x de −8 a −72)** ficam os comandos: "E" do botão, cogumelo, punho ⊞, degrau térmico. O tracejado sai deles e chega à lâmina.
- **A etiqueta** (-Q1, -KM1) começa a 8 u à esquerda da âncora, 3 u abaixo (`sheet::tag::tag_position`, usada pela folha, exportações e DXF). Uma peça com comando à esquerda tem a etiqueta alinhada pela direita, a acabar antes do comando: acrescenta o tipo em `tag_right_edge` (x do fim da etiqueta, em u: lado esquerdo do desenho menos 1 u) em vez de apertar o desenho. Nas outras, `labels::tag_clear_of_drawing` empurra para a esquerda só a etiqueta que chegaria ao desenho.
- **Peça rodada ou espelhada:** quem decide é `labels.rs` (`pin_label`, `tag`, `value`, `status`), para a folha, o SVG/PNG/PDF e o DXF. As regras acima são só da peça em pé. Nunca rodar o canto de um texto com `transform_offset`: as letras continuam na horizontal. O teste `textos_das_pecas_tests` mede as sobreposições de todas as peças nas 8 orientações.
- **Os números dos bornes** ficam em `label_pos`, 1 u à direita do condutor. Nas peças de 168 px, os de baixo ficam entre 144 e 168 px. Deixa essa faixa livre (as caixas "|>" do guardamotor acabam em 128 px por isso).

### Multipolo

O 3P é o 1P repetido a cada 48 px, com o comando tracejado a ligar as lâminas na mesma altura. O polo de neutro (N) é igual mas sem o elemento de proteção, e fica à direita (como no CADe_SIMU).

### Traço, cor e estados

| Regra | Valor |
|---|---|
| Traço | `stroke="#111827"`, `stroke-width="2.4"` (fluidos 2.2), `fill="none"`, pontas e uniões `round`, num único `<g>`. |
| Cheios | `fill="#000"` (quadrado do disjuntor, triângulos): o programa pinta-os na cor do traço. |
| Bornes | `<circle class="qet-terminal" cx=".." cy=".." r="4.0" fill="#dc2626" stroke="none" data-label="13" />` |
| Tracejado | só em `<line>` e `<rect>` (`stroke-dasharray="6 5"`). O leitor ignora o tracejado em `polyline`/`path`. |
| Arcos | `<path d="M x y A r r 0 0 1 x y">`: um arco por `path`, sem `Z`. Fecha com uma `<line>`. |
| Texto | Só o que faz parte do símbolo (`M 3~`). Nunca números nem nomes de bornes (Y1+, A1, 13, AV...) nem etiqueta: o nome do borne é uma propriedade que o utilizador muda, e a folha escreve-o em `label_pos`. Vale também para os SVG editados à mão (apaga os `Ports_Label_*`) e é vigiado por `nenhum_desenho_escreve_o_nome_de_um_borne`. Prefere traço a texto: o "\|>" do termomagnético é o condutor mais um ">". |
| Estados | `-0` repouso, `-1` acionado, mesmos bornes. Acionado: `<g stroke="#dc2626"`, título acabado em ` (Ativo)`; caixas e bobinas com fundo `#fee2e2`. Contacto acionado muda de posição; bobina só muda de cor. |
| Raiz | `data-generator="rustsimu-simbolos"`, `data-standard="48px"`, `viewBox` com 16 px de margem. |

**Proposta A (motores e freio 1000–1012, alimentações 3000–3020, fusíveis 5000–5009, disjuntores 6000–6014, contactores e interruptores 2000–2009, contactos auxiliares 7000–7015 e 8016–8019, potência e acionamentos 1050–1067, relés eletrónicos 1070–1076 e 9040–9045, detetores 7500–7600 menos 7576 e 7588, bobinas, temporizadores, lâmpadas e sinais sonoros 9000–9016, botões e comandos 8000–8034, bornes e réguas 4011, 4012 e 4015–4017).** Estas 180 peças vêm do comparador `Docs/Estilo-Valvulas-SVG/revisao-alimentacoes.html` e entram com `.claude/skills/rustsimu-html-svg/scripts/integrar.py`. Não as geres com `desenho.py`: os modelos antigos dessas peças escreviam por cima. O que muda nelas:

- **Motores:** o ficheiro `-1` tem a seta de giro no sentido horário, dentro da carcaça. O programa roda-a (`svg_symbol::with_turned_arrow`) pelo ângulo `stepper_angle_tenths` e pelo sentido `motor_dir`; a seta tem de ser o único `path` e o único `polygon` do desenho. Só nestas peças se aceita texto (`M`, `3~`, `MPP`), com `data-texto="exato"`.

- Traço de 1.6 (vínculo mecânico 1.2), com `data-traco="1.6"` na raiz e `stroke-width` em cada forma: só assim o leitor guarda a espessura relativa (`SvgPen`).
- `data-aviso="1"` numa forma: fica vermelha na folha e na exportação (elo fundido, disparo, descarga). O resto do desenho mantém a cor da peça na simulação, porque o estado se vê na lâmina (`symbols::state_in_drawing`).
- Fusíveis 5000–5004: o ficheiro `-1` tem só o primeiro polo fundido; os outros são compostos a partir dele (`svg_symbol::with_blown_poles`). O neutro é contínuo. Nos seccionadores 5005–5009 o ficheiro `-1` é o fechado, e o cartucho fundido (lâmina e cartucho a vermelho, com o elo aberto entre y 40 e 52) é composto a partir dele (`with_blown_blades`).
- Potência e relés eletrónicos: triângulo vazado está bloqueado, cheio conduz. O ficheiro `-1` mostra o avanço ou a primeira fase; recuo, passos do motor de passo e campo sem armadura são compostos do ficheiro `-0`, enchendo os triângulos da máscara de `symbols::conducting_mask` (um bit por `<polygon>`, pela ordem do ficheiro). Mudar a ordem dos polígonos no SVG obriga a mudar a máscara.
- Detetores: losango cheio quer dizer que detetou. Os ficheiros têm a saída PNP; a NPN (`#npn`) e a de dois fios (`#2fios`) são compostas a partir deles em `svg_symbol.rs`, conforme o valor da peça (`SymbolDef::svg_for_item`). O contacto tem de ficar à direita de x = −12 e o condutor da saída tem de acabar em (44, 48).
- Bobinas e temporizadores: a faixa à esquerda diz o tipo e o núcleo cheio quer dizer atuada. A bobina com retenção (`#retencao`) é composta em `svg_symbol.rs` e o temporizador cíclico usa o desenho do intermitente (`SymbolDef::svg_for_item`). A luz de uma lâmpada não vai no ficheiro: a folha e a exportação enchem a lente com a cor das propriedades, e o ficheiro leva `data-ordem="documento"` para o X ficar por cima.
- Seletoras 8020 e 8021: um ficheiro por posição (`-0` aberta, `-1` I, `-2` II, `-3` III), escolhido por `symbols::config::selector_position`, a mesma função que a simulação usa para ligar os polos. No botão de painel 8023 só a tecla é um `<circle>`, porque o programa enche os círculos com a cor da peça; o aro vai em arcos.
- Os números de baixo descem para junto do borne quando o corpo chega à faixa deles (`SymbolDef::label_offset`).
- Folha de prova: `RUSTSIMU_PROVA=<pasta> cargo test --test simbolos prova_dos_estados -- --ignored`.

O `data-generator` não é decoração: o leitor (`svg_symbol::parse`) só lê "à nossa escala" (1 u = 8 px, sem normalizar) os SVG com `rustsimu-simbolos` ou `cade2svg`. Com outro valor, o desenho passa pela normalização dos símbolos externos e uma peça de um polo encolhe.

## Modelos (scripts/desenho.py)

O kit `scripts/desenho.py` tem as funções e os modelos já aprovados. Usa-os em vez de inventar coordenadas:

| Função | Desenha | Medidas |
|---|---|---|
| `contacto(d, nf, acionado, bornes)` | contacto NA/NF de um polo | condutores 0–24 e 72–96; lâmina de (0,72) a (−24,24) NA ou (24,24) NF; gancho NF em y 28.8 até x 28.8; devolve o x da lâmina em y=48 |
| `botao`, `fim_de_curso`, `termico_aux`, `emergencia` | contacto + comando | "E" em x −44; triângulo na lâmina; degrau "⊐" em x −40; cogumelo r=12 em x −48, trinco "V", abertura positiva |
| `punho(d, cx, cy, lado)` | comando manual ⊞ com barra | termomagnético (−42, 38) lado 24; diferencial (−40, 26) lado 18 |
| `degrau(d, p, y0, y1)` | elemento térmico no condutor | relé térmico 6007 |
| `termomagnetico(polos, a)` | disjuntor termomagnético 6008–6012 | lâmina 28–64; caixas 48×22 em y 84 e 106; tracejados em y 95 e 117; borne de baixo a 168 |
| `disjuntor(polos, a, altura)` | guardamotor 6000–6004 ("disjuntor" no CADe_SIMU) | lâmina 24–72, quadrado cheio a 78% da lâmina, tracejado entre quadrados |
| `diferencial(polos, a)` | 6005, 6006 | lâmina 14–42, toroide (oval) em y 48–62 |
| `limitador(linhas, pe, a)` | 6013, 6014 | ▼ 26–38, ▲ 42–54, barramento em y 66, caixa tracejada |
| `rele_termico(a)` | 6007 (CADe_SIMU) | degrau para a esquerda em cada polo (y 32–56, 16 px) e bloco 24×48 em x −48 |
| `rearme(d, xb)`, `termico(d, x)` | contactos do relé térmico 8016–8019 (CADe_SIMU) | "Π" do rearme em x −48..−32 com tracejado até à lâmina; degrau "⊐" 9.6×32 à direita (x 30.4, ou 60.8 no comutador) |

```bash
python3 .claude/skills/simbolos-rustsimu/scripts/desenho.py <pasta-rascunho> [tipo ...]
```

Gera primeiro para a pasta de rascunho, olha, e só depois põe na biblioteca (`catalogo.py`, passo 4). Uma peça nova entra como função em `desenho.py` e linha em `MODELOS`.

## Famílias (nomes do CADe_SIMU ≠ nomes do nosso catálogo)

| CADe_SIMU | Nosso catálogo | Desenho |
|---|---|---|
| disjuntor termomagnético | disjuntor termomagnético 6010 (1P), 6011 (1P+N), 6008 (2P), 6009 (3P), 6012 (3P+N) | punho ⊞, caixa por polo com térmico e "\|>" |
| disjuntor | guardamotor 6000 (1P), 6001 (1P+N), 6002 (2P), 6003 (3P), 6004 (4P) | quadrado cheio na lâmina |
| disjuntor diferencial | 6005, 6006 | punho e toroide |
| limitador de sobrevoltagem | 6013, 6014 | ▼▲ e barramento até PE |

Os nomes ainda estão trocados; a separação PT-PT/PT-BR vai resolvê-los. Não renomeies peças nesta skill.

## De onde vem o desenho de uma peça

1. **Elétrica com SVG**: `SymbolDef::svg_paths()` lê de `simbolos/IEC/biblioteca.toml` o par (repouso, acionado). A folha, a miniatura e a exportação usam esse ficheiro. **Corrige-se o SVG.**
2. **Elétrica sem SVG**: comandos `idle_cmds` / `active_cmds` (`"LINE,x1,y1,x2,y2"`, `"POLI,..."`) em `crates/rustsimu-core/src/symbols/catalog/`, um ficheiro por família. Unidade bruta: 30 = 48 px. Os comandos vindos do CADe_SIMU têm a altura certa: são boa referência para a altura de uma peça.
3. **Fluidos**: gerados em código (secção "Fluidos").

```bash
grep -n '"t<tipo>"' -A8 simbolos/IEC/biblioteca.toml   # tem desenho?
grep -rn "tipo: <tipo>," crates/rustsimu-core/src/symbols/        # pinos, comandos, bounds
```

## Passos (peça elétrica)

1. **Identificar.** Tipo, nome, pinos (`nume_pin(i, "rótulo", nx, ny)`: `conn_pos = ((nx-5)/5, (ny+15)/5)`), caminho do desenho, e a família na tabela acima.
2. **Ver a referência.** Se o utilizador mandou capturas do CADe_SIMU, são a referência. Senão, `ref.sh`. Para ver a nossa peça como o programa a desenha:
   - folha de prova: `RUSTSIMU_PROVA=<pasta> cargo test --test simbolos prova_da_biblioteca -- --ignored` e `rsvg-convert` para PNG;
   - um projeto inteiro (`.cad`, `.json`): `export::export_drawn_region_to_png(&proj.pages[0].doc, ExportOptions::default(), 1.5)` num teste temporário. Usa o mesmo leitor que a folha.
3. **Desenhar** com o kit, nas medidas da grelha. Confere: altura padrão? fases a 48 px? zona dos números livre? comando à esquerda?
4. **Guardar.**
   - Os desenhos das nossas peças estão em `simbolos/IEC/`, um `.svg` por estado, e `simbolos/IEC/biblioteca.toml` diz quais são os de cada tipo (`like = "t6003"`). O programa lê-os daí: não há caminhos no código.
   - Peça que já lá está: `python3 .claude/skills/simbolos-rustsimu/scripts/catalogo.py <tipo> <pasta-rascunho>`. Peça nova: acrescenta `<kind> "<grupo>"`.
   - Nunca reescrevas `simbolos/QET/` (elementos do QElectroTech). Dois tipos nunca partilham ficheiro.
5. **Verificar.**

   ```bash
   cargo test --test simbolos --test simulacao --test ficheiros
   ```

   - `bornes_do_desenho_onde_a_peca_os_tem` compara os bornes no ficheiro **e** depois de lidos pelo programa.
   - Testes antigos podem fixar caminhos ou medidas velhas: atualiza-os sem enfraquecer o que verificam.
   - Olha para o resultado e mostra ao utilizador o antes e o depois. É ele quem aprova.
6. **Fechar** com a lista do `AGENTS.md`: fmt, clippy `-D warnings`, a suíte toda.

## Mudar os pinos de uma peça

Mudar a posição de um borne já não é só desenho: mexe na simulação, nos projetos guardados e nos circuitos de exemplo. **Pede autorização ao utilizador primeiro.** Com ela:

1. Muda o `ny`/`nx` do `nume_pin` e o `bounds` do `SymbolDef`.
2. Projetos guardados: sobe `CURRENT_PIN_GRID_VERSION` (`crates/rustsimu-core/src/model/mod.rs`) e acrescenta a peça a uma tabela de movimentos em `crates/rustsimu-core/src/files/grid_migration.rs` (como `NATIVE_MOVES_V2`: tipo, índice do pino, posição antiga). Ao abrir, os cabos seguem os bornes. Um `.cad` do CADe_SIMU não é migrado: as posições dele já são as do CADe_SIMU.
3. Testa a migração (ver `disjuntores_encurtados_mantem_os_cabos_de_projetos_antigos` em `crates/rustsimu-core/tests/ficheiros/projetos_antigos.rs`), com e sem rotação.
4. Procura circuitos montados em código com a peça (`grep -rn "new_symbol(.*, <tipo>,\|find_symbol(<tipo>)" src tests`): o arranque direto de `files::starter` e vários testes de simulação ligam cabos às posições dos bornes.
5. Se a peça entrou na altura padrão, tira-a de `NATIVE_HALF_MODULE` em `crates/rustsimu-core/tests/simbolos/grelha.rs`.

## Fluidos

Gerados em código, com o kit `Desenho` de `crates/rustsimu-core/src/symbols/pneu/hidraulica.rs` (px a 300 dpi, relativos ao borne de cima à esquerda): `caixa`, `seta`, `linha`, `tracejada`, `circulo`, `triangulo`, `mola`, `texto`, `borne("P", mx, my)` (em módulos de 48 px), `fecha()`. As partes das válvulas (setas, tampões, escapes, acionamentos) estão em `crates/rustsimu-core/src/symbols/pneu/pecas_valvula.rs`. Uma válvula não é um ficheiro porque o carretel desliza na simulação (`pos ∈ [0,1]`) e as variantes de vias, centros e acionamentos combinam-se.

- Válvulas direcionais: casas de 48 px de altura, vias a 24 px umas das outras e a 12 px da aresta, bornes a 72 px (9 u) uns dos outros (ver `references/fluidos.md`). O carretel desloca-se `pos` × largura de uma posição. As medidas das partes vêm dos SVG do utilizador em `crates/rustsimu-core/desenhos/`.
- Válvulas direcionais fixas: tabela em `crates/rustsimu-core/src/symbols/pneu/valvulas_fixas.rs`, desenhadas pelo mesmo motor das configuráveis. Cilindros de ar: `crates/rustsimu-core/src/symbols/pneu/cilindro.rs`. Hidráulica: `svg_hidraulico` em `crates/rustsimu-core/src/symbols/pneu/hidraulica.rs`. O resto vem do `PIC.BIN` do FluidSIM (`svg_v1_classe_pos` em `crates/rustsimu-core/src/symbols/pneu/symbols.rs`). Algumas peças têm arcos soltos (PAV1, PVS4): corrige-se redesenhando com o kit, num ramo antes da descodificação.
- Peça nova: desenho com o kit → conceito (`conceitos()` em `ar.rs` ou `PECAS` em `hidraulica.rs`) → paleta (`crates/rustsimu-core/src/symbols/pneu/palette.rs`, confirmar `ensure_svg_registrados`) → grupo em `fluid_group` (`crates/rustsimu-core/src/library/mod.rs`).
- ISO 1219-1: as vias entram pela posição de repouso; o acionamento desenha-se do lado da posição que comanda; a mola fica do lado oposto ao comando que vence.
- **Todas as vias de ar e de óleo são desenhadas**, sem exceção (programa de ensino). Borne com o número escrito pela folha (o nome vem de `label_pos`), escape com o triângulo das válvulas (`pecas_valvula::escape`), com borne ou, se livre, com o número junto. Uma peça com solenoide e fluido (atuadores 10500–10509) tem os bornes elétricos por cima e as vias por baixo. Vigiado por `todas_as_pecas_de_ar_e_oleo_mostram_as_vias`.
- **Válvulas direcionais novas são configuráveis**, não classes novas. Uma combinação de vias, casas e acionamentos é um código `VALV:` com desenho gerado em `crates/rustsimu-core/src/symbols/pneu/valvula.rs`. Antes de mexer numa válvula, num acionamento, nos tubos ou na cor pela pressão, lê `references/fluidos.md`: tem o formato do código, a grelha da válvula, os nomes ISO 5599 dos pilotos e o mapa casa → estado do motor.

## Armadilhas já vistas

- **Bornes puxados para casar com um SVG de fora.** Os disjuntores 6000, 6003 e 6004 tinham os bornes de baixo a 120 e 168 px para acertar com desenhos do QElectroTech; os comandos do CADe_SIMU tinham 96 px. Corrige-se o desenho, nunca o pino, para casar com um SVG.
- **Desenhos de outros programas** trazem os bornes noutra escala (20, 30, 40 px). Mede antes de aproveitar.
- **Leitura vs. ficheiro.** Um SVG pode estar certo no ficheiro e sair errado na folha (gerador, tracejado em `polyline`, `Z` em arcos). Vê sempre como o programa o desenha.
- **Etiqueta por cima do desenho.** Comandos à esquerda colidem com a etiqueta, sobretudo com etiquetas longas (-KM10): acrescenta o tipo a `tag_right_edge`. Confirma com etiquetas de 2 a 4 caracteres.
- **Números dos bornes por cima do desenho.** Caixas e ovais acabam antes da zona dos números (24 px antes do borne de baixo).
