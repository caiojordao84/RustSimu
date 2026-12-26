# A grelha, os bornes e os ficheiros SVG

Todos os desenhos, a folha e as exportações usam a mesma grelha. Um fio só liga se acabar exatamente no
borne, e por isso o borne manda: corrige-se o desenho, nunca o borne. A razão está na
[decisão 4](../decisoes/04-grelha.md).

## As medidas

| | No papel | No SVG | Na folha |
|---|---:|---:|---:|
| **Módulo** | 4 mm | 48 px | 6 u |
| **Meio módulo** | 2 mm | 24 px | 3 u |
| Raio de um borne | 0,33 mm | 4 px | 0,5 u |

- Um borne fica num múltiplo do módulo ou, se o desenho não o permitir, de meio módulo.
- O módulo é a distância entre fases vizinhas: L1, L2, L3; 1, 3, 5; U1, V1, W1.
- 1 unidade da folha são 8 px do SVG.

No código estão em `crates/rustsimu-core/src/model/mod.rs` (`GRID_MODULE_UNITS`, `SUB_GRID_UNITS`,
`TERMINAL_RADIUS_UNITS`…) e em `model/page.rs` (`SVG_SCALE`).

## O que um SVG de `simbolos/` tem de ter

1. Na raiz, `data-standard="48px"`. Os nossos levam também `data-generator="rustsimu-simbolos"`: é o que diz ao
   programa que o desenho já está na escala certa.
2. Um círculo por borne, com a classe `qet-terminal` e o nome em `data-label`:

   ```xml
   <circle class="qet-terminal" cx="48.00" cy="0.00" r="4.0" fill="#dc2626" stroke="none" data-label="3" />
   ```

3. A origem (0, 0) na âncora da peça, que é o borne de cima à esquerda.
4. O traço de cada forma ou do grupo em `stroke-width`. Os desenhos novos declaram o traço de base em
   `data-traco`, para o programa respeitar as espessuras relativas.
5. O desenho a chegar ao **centro** de cada borne, que é onde o fio ou o tubo acaba. Uma linha que pare na borda do
   círculo é prolongada ao ler o ficheiro; um triângulo ou uma caixa não.
6. O nome do borne **nunca** escrito no desenho de uma peça elétrica: a folha é que o escreve.

As medidas de cada família (alturas, zonas dos textos, espessuras) estão na skill `simbolos-rustsimu`.

## Símbolos de outros programas

Um símbolo de fora é ajustado uma só vez, ao ser lido (`symbols/grid_fit.rs`): procura-se a escala mais próxima
da original que ponha os bornes na grelha e, se não houver nenhuma, estica-se o desenho entre os bornes o mínimo
necessário. Um que já esteja alinhado não é tocado.

Os do CADe_SIMU têm 30 unidades de desenho por módulo: multiplicam-se por 1,6 para dar os 48 px.

## Nas exportações

O SVG sai com 8 px por unidade, ou seja, 48 px por módulo: aberto no Inkscape com uma grelha de 4 mm, tudo cai
em cima dela. O PDF e as imagens saem desse SVG, e o PNG de uma folha inteira tem 300 pontos por polegada.

## O que vigia isto

| Teste | O que confere |
|---|---|
| `crates/rustsimu-core/tests/simbolos/grelha.rs` | Os bornes de todo o catálogo na grelha |
| `crates/rustsimu-core/tests/simbolos/desenho.rs` | Os bornes do desenho onde a peça os tem, e nenhum nome escrito |
| `o_desenho_das_nossas_pecas_chega_a_todos_os_bornes` | O desenho até ao centro de cada borne |
| `crates/rustsimu-core/src/symbols/canonical/tests.rs` | Cada ficheiro das duas pastas é de um símbolo, e nenhum falta |

Para juntar elementos do QElectroTech há o conversor `elmt2svg`
(`cargo run -p rustsimu-core --bin elmt2svg -- <pasta>`) e, para uma peça nossa, o
`.claude/skills/simbolos-rustsimu/scripts/catalogo.py`.
