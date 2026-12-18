---
name: simbolos-rustsimu
description: Corrige, adapta e cria os símbolos das peças do RustSimu (comando e potência, pneumática, hidráulica) no padrão de grelha do programa, a partir das normas IEC 60617 e ISO 1219-1, usando as folhas do Indutorial e as normas em Docs/refs-skill como referência visual. Usa sempre esta skill quando o pedido envolver o desenho de uma peça da biblioteca: um símbolo errado ou marcado na folha de prova, uma peça nova, uma peça que se desenha igual a outra, bornes desalinhados, um SVG de symbols_qet, os comandos LINE/POLI de symbols*.rs, ou o desenho de uma válvula, cilindro ou bomba em src/pneu, mesmo que o pedido não diga "símbolo".
---

# Símbolos do RustSimu

Cada peça tem **um** desenho nosso, conforme a norma, com os bornes exatamente onde a
simulação os liga. O trabalho é quase sempre **adaptar o desenho que já temos**, não começar
do zero: o desenho existente já tem os bornes certos e o tamanho que encaixa na folha.

## Fontes e licença

- **Normas:** IEC 60617 para o elétrico; ISO 1219-1 para pneumática e hidráulica. A norma decide a forma.
- **Indutorial** (`Docs/refs-skill/indutorial-*.pdf`): serve só para ver o símbolo e conferir o nosso. Os desenhos deles coincidem com os da norma.
  - A licença deles proíbe republicar os ficheiros como biblioteca. Por isso não se copia geometria dos DWG/DXF nem se convertem os ficheiros deles.
  - O nosso desenho é feito por nós, com as nossas medidas.
- **`Docs/refs-skill/` não vai para o repositório** (está no `.gitignore`): tem normas pagas e PDFs de terceiros.
- Para procurar uma referência:

  ```bash
  .claude/skills/simbolos-rustsimu/scripts/ref.sh procura "circuit breaker"
  .claude/skills/simbolos-rustsimu/scripts/ref.sh pagina indutorial-circuit-breaker-symbol-en.pdf 1
  .claude/skills/simbolos-rustsimu/scripts/ref.sh pagina <pdf> <pág> <x> <y> <w> <h>   # recorte a 300 dpi
  ```

  Os PNG vão para `$SAIDA`; usa a pasta de rascunho da sessão. Lê o PNG para ver o símbolo. As folhas do Indutorial têm o símbolo pequeno, por isso recorta a região a 300 dpi. O PDF da ISO 1219-1 é imagem, sem texto pesquisável: abre a página.

## Primeiro: de onde vem o desenho desta peça

Há três caminhos, e o arranjo é diferente em cada um.

1. **Elétrica com ficheiro SVG**: `SymbolDef::svg_paths()` em `src/symbols.rs` devolve o par (repouso, acionado). A folha, a miniatura e a exportação usam esse ficheiro. **Corrige-se o SVG.**
2. **Elétrica sem ficheiro**: desenha-se pelos comandos `idle_cmds` / `active_cmds` do `SymbolDef`, em `src/symbols.rs` ou `src/symbols_phase1.rs`.
   - Exemplos de comandos: `"LINE,x1,y1,x2,y2"`, `"POLI,x,y,..."`, `"RECT,..."`.
   - Unidade bruta: 30 = um módulo (48 px).
   - **Corrige-se o comando.** Os fusíveis seccionadores foram corrigidos assim.
3. **Fluidos (válvulas, cilindros, bombas...)**: não há ficheiros, o desenho é gerado em código. Uma válvula muda de posição durante a simulação (o carretel desliza com `pos ∈ [0,1]`), e há muitas variantes de vias, centros e acionamentos que se combinam. Ver a secção "Fluidos".

Para saber o caminho de uma peça:

```bash
grep -n "<tipo> =>" -A3 src/symbols.rs          # tem svg_paths?
grep -rn "tipo: <tipo>," src/symbols*.rs        # definição: pinos e comandos
```

## O padrão

| Regra | Valor |
|---|---|
| Escala | 1 unidade da folha = 8 px. Um módulo (fases vizinhas: 1→3→5, L1→L2→L3) = 48 px. Meio módulo = 24 px. |
| Origem | O (0,0) do SVG é a âncora da peça. Cada borne fica **exatamente** em `conn_pos × 8` px. |
| Grelha | `conn_pos` em múltiplos de 3 unidades; no SVG, múltiplos de 24 px. |
| Traço | `stroke="#111827"`, `stroke-width="2.4"` (fluidos 2.2), `fill="none"`, pontas e uniões `round`, num único `<g>`. |
| Bornes | `<circle class="qet-terminal" cx=".." cy=".." r="4.0" fill="#dc2626" stroke="none" data-label="13" />` |
| Texto | Não escrever os números dos bornes nem a etiqueta (-K1): o programa desenha-os em `label_pos`. Só entra texto que faz parte do símbolo (`I>`, `M 3~`). |
| Estados | `-0` repouso, `-1` acionado, com os mesmos bornes nos mesmos sítios. O acionado desenha-se a vermelho (`<g stroke="#dc2626"`, título acabado em ` (Ativo)`); as bobinas e os corpos fechados levam também fundo `#fee2e2`. O contacto acionado muda de posição; a bobina só muda de cor. |
| Raiz | `data-standard="48px"`, `data-generator="rustsimu-simbolos"`, `viewBox` com uns 16 px de margem à volta do desenho. |

**Porque a origem tem de ser a âncora.** Se os bornes do SVG não estão em `conn_pos × 8`, o leitor estica o desenho até os bornes coincidirem, e a peça fica deformada. O teste `bornes_do_desenho_onde_a_peca_os_tem` apanha isto: todos os SVG das peças estão no padrão, e o teste falha se um deixar de estar.

**Cor.** Usa só `#111827` para traços (e `#000` nos preenchimentos das setas dos fluidos). `adapt_svg_colors` troca estas cores no tema escuro; uma cor inventada fica preta no fundo escuro.

## Passos (peça elétrica)

1. **Identificar a peça.** Regista o tipo, o nome, cada pino (`nume_pin(i, "rótulo", lx, ly)` e `conn_pos`) e o caminho do desenho. Confirma o que o utilizador disse que está errado.
2. **Ver a referência.** Usa `ref.sh` para a norma e o Indutorial. Para o nosso desenho atual, gera a folha de prova:

   ```bash
   RUSTSIMU_PROVA=<pasta> cargo test --test fase9_tests folha_de_prova -- --ignored
   for f in <pasta>/*.svg; do rsvg-convert "$f" -o "${f%.svg}.png"; done
   ```

   Escreve numa frase o que difere da norma (ex.: "falta a cruz do disjuntor no contacto", "o fusível não está na lâmina").
3. **Desenhar.**
   - Parte do SVG ou dos comandos atuais e altera só o que difere.
   - Mantém os bornes e o tamanho geral, para que os projetos existentes continuem ligados.
   - Faz o estado acionado com os mesmos bornes.
   - Peças da mesma família ficam com o mesmo ar: o 3P é o 1P repetido a cada 48 px, com o comando tracejado a ligar as lâminas.
4. **Guardar.**
   - Se o catálogo já tem um desenho nosso para este tipo em `cade_native` (procura o slug `<tipo>_` em `symbols_qet/slug_map.json`), reescreve esse ficheiro: não deixes dois desenhos para a mesma peça. Muitos vieram da conversão automática do CADe_SIMU (`data-generator="cade2svg"`): têm os bornes certos mas o desenho tosco.
   - Senão, ficheiro novo em `symbols_qet/cade_native/000-<id>-<estado>.svg`. O `<id>` são 5 dígitos hexadecimais; usa o próximo livre:

     ```bash
     ls symbols_qet/cade_native | sort | tail -1
     ```

   - Regista-o no catálogo (o teste `test_canonical_catalog_validation_d2` exige que cada SVG em disco tenha entrada):

     ```bash
     python3 .claude/skills/simbolos-rustsimu/scripts/catalogo.py <tipo> <id> <kind>   # ex.: 6003 02452 circuit_breaker
     ```

   - Aponta o `svg_paths()` do tipo para o ficheiro novo, com um comentário que diga o que mudou e porquê.
   - **Não reescrevas ficheiros de `symbols_qet/electric/`**: são elementos do QElectroTech, partilhados pela procura e pela importação. Para mudar um desenho que vem de lá, cria um ficheiro nosso em `cade_native` e aponta para ele.
   - Dois tipos nunca apontam para o mesmo ficheiro. O teste `cada_peca_tem_o_seu_desenho` verifica isto.
5. **Verificar.**

   ```bash
   cargo test --test simbolos_padrao_tests --test grelha_tests --test fase9_tests
   cargo test --test integration_tests -- canonical svg   # catálogo e testes antigos de desenho
   ```

   - Testes antigos podem fixar o caminho do ficheiro velho (ex.: `test_svg_push_button_rendering_and_animation`). Atualiza-os para o desenho novo, sem enfraquecer o que verificam.

   - Gera a folha de prova outra vez e **olha** para a peça: os testes não veem se o desenho está bonito.
   - Mostra ao utilizador o antes e o depois, lado a lado. É ele quem marca os símbolos.
6. **Fechar.** Corre a lista do `AGENTS.md`: fmt, clippy `-D warnings`, a suíte toda.

Se mudares os **pinos** de uma peça (posição ou número), isso já não é só desenho: mexe na simulação, na importação de `.cad` e nos projetos guardados. Pára e fala com o utilizador antes.

## Fluidos

O desenho é gerado em código, sobre o kit `Desenho` de `src/pneu/hidraulica.rs`. A unidade é px a 300 dpi, relativa ao borne de cima à esquerda.

| Função | Desenha |
|---|---|
| `caixa(x, y, w, h)` | uma posição da válvula |
| `seta(de, para)` | via com sentido |
| `linha(&[pts])` | via ou ligação simples |
| `tracejada(&[pts])` | linha de pilotagem |
| `circulo(cx, cy, r)` | círculo |
| `triangulo([p; 3])` | triângulo cheio (energia) |
| `mola(x, y, largura)` | mola |
| `solenoide(x, y)` | solenoide |
| `texto(x, y, "a")` | texto |
| `borne("P", mx, my)` | borne, em módulos de 48 px |
| `fecha()` | devolve o SVG e os bornes |

O tampão de via fechada é `tampao(d, x, y, comprimento)`.

**Medidas que já usamos** (segue-as para tudo ficar com o mesmo ar):
- Cada posição tem 144 × 96 px.
- As vias ficam a 48 px umas das outras, a 24 px da aresta da caixa.
- As vias externas descem 48 px até ao borne.
- O deslocamento do carretel é `pos` × largura de uma posição.

**Onde está cada peça:**
- Pneumática própria: `svg_ar` em `src/pneu/ar.rs` (5/3 com três centros).
- Hidráulica: `svg_hidraulico` em `src/pneu/hidraulica.rs`.
- O resto ainda vem das imagens do FluidSIM (`PIC.BIN`, via `svg_v1_classe_pos` em `src/pneu/symbols.rs`). Algumas têm defeitos de descodificação (arcos soltos em PAV1, PVS4). Corrigir uma destas é redesenhá-la com o kit: acrescenta um ramo em `svg_ar`, ou num `svg_*` próprio, antes da descodificação do PIC.

**Peça nova de fluidos:**
1. Desenho com o kit.
2. Conceito: `conceitos()` em `ar.rs`, ou `PECAS` em `hidraulica.rs`.
3. Entrada na paleta (`src/pneu/palette.rs`). Confirma que entra em `ensure_svg_registrados`: foi isso que deixou as 5/3 sem desenho.
4. Grupo em `fluid_group` (`src/ui/library.rs`).

A ISO 1219-1 manda:
- as vias entram pela posição de repouso;
- o acionamento desenha-se no lado da posição que ele comanda;
- a mola fica do lado oposto ao comando que vence.

## Armadilhas já vistas

- **6003/6004 (disjuntor termomagnético)** usavam o ficheiro do guardamotor. Agora têm desenho próprio (`000-02452`, `000-02453`): cruz no contacto, lâmina e comando tracejado. É um bom exemplo do padrão.
- **9003 (bobina de solenoide)** vinha do QElectroTech com A1/A2 a 48 px, contra 96 px nos pinos da peça, e aparecia esticada. Foi refeita em `000-02454` com a bobina do contactor como modelo: mesma caixa, mesmos bornes, mais a diagonal e o indicador de válvula. É o caso típico de bornes noutra escala.
- **Fusíveis seccionadores 5005/5006/5007/5009** não tinham o fusível na lâmina. Foram corrigidos nos comandos `POLI`.
- Um desenho de outro programa trazido "tal como está" costuma ter os bornes noutra escala (20, 30 ou 40 px). Mede os bornes antes de aproveitar um.
- **Guardamotor, relé térmico, botões, fins de curso, contactos térmicos e emergências** (6007–6009, 8000, 8001, 8012, 8013, 8016, 8017, 8030, 8033, 8034) usavam ficheiros do QElectroTech noutra escala. Foram refeitos nos ficheiros `cade_native` que já estavam registados para eles, com a geometria de contacto do 7002: lâmina de y=24 a y=72, comando a chegar em y=48 pela esquerda. Os comandos seguem a IEC 60617: "E" no botão, triângulo na lâmina no fim de curso, degrau "⊐" no térmico, "I>" mais degrau no guardamotor, cogumelo com trinco "V" e abertura positiva na emergência.
