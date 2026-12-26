# Decisões de desenho e integração

[Início](../SKILL.md) · [Guia](../HANDOUT.md) · [Oficina](oficina.md) · [Inventário](inventario.md) · [Fontes](fontes.md)

Use este mapa para decidir o que manter ao redesenhar. Ele descreve a versão estudada e os pedidos de revisão. Os casos elétricos especificam a representação destas peças no RustSimu. Eles não constituem instruções para executar uma instalação elétrica.

## 1. Contrato da geometria

Antes de traçar, faça uma linha por porta, com índice, nome padrão, natureza, centro no desenho, orientação de saída, coordenada na folha e posição da legenda. Repita a tabela por estado e compare os centros. Um contato que anima bem mas desloca o fio reprova a revisão.

| Medida observada | Uso |
|---|---|
| 8 px vetoriais por unidade | Converter `conn_pos` e `label_pos` ao extrair o catálogo. Converter de volta na leitura nativa. |
| 48 px ou 6 unidades | Passo principal entre colunas. Use 24 px ou 3 unidades para meias posições previstas. |
| 4 px de raio | Um círculo `qet-terminal` por conexão. Um pivô ou ponto de articulação não recebe essa classe. |
| 1,6 px e 1,2 px | Linha principal e vínculo mecânico nas propostas elétricas. Confira o tracejado do exemplar mais próximo. |
| 1 px | Contorno recorrente em fluidos. Preserve o perfil da família e o sentido de cada seta. |
| 72 × 48 px | Casa da 5/2 de referência. Preserve largura apropriada à quantidade de vias da nova válvula. |

As medidas descrevem o espaço vetorial, independentemente do zoom do navegador. Use régua na malha, compare as caixas dos estados e deixe margem para meio traço, ponta de seta, circunferência e nome mais largo. Para traçar um ponto no círculo de centro (cx, cy) e raio r, use (cx + r cos θ, cy + r sen θ). Em SVG, o y positivo aponta para baixo. Na saída de um eixo horizontal com semiespessura d, a interseção com a circunferência à direita fica em x = cx + √(r² − d²). Isso explica a coordenada 95,81 do 10509, com cx = 72, r = 24 e d = 3. Evita o degrau entre eixo e carcaça.

**Ordem de trabalho.** Trace eixos e terminais. Construa o corpo por módulos. Complete condutores, vias e assentos. Desenhe as partes móveis a partir de um pivô comum. Acrescente marcas funcionais e vínculos. Insira os terminais uma vez. Faça a sobreposição de nomes por último. Compare pelo centro de cada via. O teste de escala deve incluir a peça vizinha que será acoplada ao eixo.

### Croquis e arquivos de produção

Nos [estados de repouso](../../../../crates/rustsimu-core/desenhos/valve_5-2_solenoid_rest.svg) e [atuado](../../../../crates/rustsimu-core/desenhos/valve_5-2_solenoid_act.svg) da 5/2, o título histórico é igual. Identifique a casa conectada pelas vias e confirme o estado pela função. Há pares antigos em que todos os pontos mudam pela mesma translação em x.

| Base do arquivo | x atuado menos x repouso |
|---|---|
| `valve_5-2_solenoid` | -72 px |
| `valve_3-2_push-button` | -48 px |
| `double_rod_cylinder` | -80 px |

O verificador aceita exclusivamente esses deslocamentos legados ou coincidência completa. Compare pela âncora do consumidor. Ao criar um novo par para a folha preserve centros, índices, orientação e escala em coordenadas da folha. Ao converter um croqui com origem fracionária, subtraia a âncora de todos os elementos, incluindo caminhos, conectores e viewBox. Arredondar cada ponto isoladamente deforma o conjunto.

## 2. Perfis SVG e CSS

**Proposta elétrica.** O exemplo completo está em [7000 aberto](../assets/exercicio-7000/7000-A-0.svg) e [7000 fechado](../assets/exercicio-7000/7000-A-1.svg). A raiz contém namespace SVG, dimensões, viewBox, `data-generator="rustsimu-simbolos"`, `data-standard="48px"`, código, versão e estado quando necessário. Declare a forma no espaço final. Use grupos com IDs específicos de peça e estado. Separe as classes dos SVGs vizinhos mesmo quando ambos estão no mesmo documento.

```css
[data-code="7000"][data-version="A"] .rs-line {
  stroke: currentColor;
  stroke-width: 1.6;
  stroke-linecap: round;
  stroke-linejoin: round;
  fill: none;
}
[data-code="7000"][data-version="A"] .qet-terminal {
  fill: var(--red, red);
  stroke: none;
}
```

```xml
<circle class="qet-terminal" data-pin="0" data-kind="electric"
        data-orientation="n" cx="0" cy="0" r="4" fill="red" stroke="none"/>
```

O índice é a associação com `item.pins`. Na versão Atual pode ser necessário associá-lo pela posição se o XML foi produzido em outra ordem. Em A ordene os círculos pelo índice. Oriente n, s, e, w pela direção externa do fio. Nos terminais elétricos de comando, potência e peças mistas, proíba nomes fixos em `TEXT`, `text` e `tspan`. Uma renomeação pela propriedade precisa aparecer na folha e nos dois lados do comparador. O perfil das novas propostas elétricas distribuídas evita todos os textos SVG. Outros símbolos podem conter marcas funcionais legítimas. Confira sua finalidade separadamente.

**Fluidos.** Em SVGs independentes do acervo é comum encontrar `.cls-1` para contornos, `.cls-2` para sólidos, `.cls-3` para traços auxiliares, `.cls-4` para nomes de vias e `.cls-5` para conectores. A numeração varia entre os arquivos. Verifique a regra real antes de reutilizar uma classe. Em arquivos com múltiplos desenhos embutidos, restrinja os seletores ao símbolo ou prefixe classes e IDs. Ao alterar um ID, atualize `href`, `url(#...)`, referências CSS e eventuais buscas por ID no código.

- Prefira `currentColor` para aceitar o tema do comparador. Em SVG avulso, declare a cor inicial quando a família exigir. Dê aos traços críticos também atributos SVG explícitos. Verifique se o fundo transparente permite ler os limites no tema escuro.
- Para o leitor nativo, inspecione `parse_svg_fill_attr`. `none` significa sem pintura, preto reconhecido significa sólido, branco tem tratamento próprio e outras cores podem receber tonalização. Quando houver triângulo hidráulico, confirme o preenchimento sólido na figura lida. Declare `stroke-dasharray` também no elemento que o leitor consome.
- Prefira `line`, `polyline`, `polygon`, `circle`, `ellipse` e `rect`. Um arco simples com `M … A …` deve ser testado no leitor. Inspecione `parse_svg_path_d` e `parse_svg_arc_d` antes de usar curvas compostas. A prévia Web pode usar `defs` e `use`. Para a proposta elétrica exportada, expanda referências, aplique as transformações às coordenadas e descarte dependências externas. Preserve os originais históricos.
- Para novas peças mistas siga o modelo de [vacuostato](../../../../crates/rustsimu-core/desenhos/sensores-medicao/air_vacuum_switch_no_rest.svg). Diferencie `data-kind="electric"` e `data-kind="fluid"`. Para as vias de fluido, `data-name` e o grupo `Port_Names` podem identificar a função. Alguns componentes mais antigos mapeiam os nomes pelo código Rust. Confira qual caminho monta o desenho antes de converter metadados.

## 3. Escolhas elétricas que não podem se perder

| Família | Como avaliar a proposta |
|---|---|
| 3000 a 3020 | Conserve o eixo da haste, diâmetro de terminal, alinhamento de fase, N e PE. Nos sinais de CC, centralize a polaridade apenas se a propriedade ainda for um sinal. Um nome maior deve ocupar a posição externa. |
| 3012 e 3017 | Repita a linguagem de dois círculos sobrepostos. Os enrolamentos se cruzam visualmente. Não insira ponto de conexão na interseção. Faça as hastes terminar no contorno. |
| 3020 | Duas fileiras L, PE, N. O modelo atual estudado oferece três pontos. A maquete acrescenta três saídas em y = 96 px. A exceção da ponte espera exatamente (0,12), (6,12), (12,12) na folha. A integração precisa de uma decisão para os projetos antigos e da circulação por pares. |
| 5001 e 5004 | A proposta de fusível simples em 1P+N e 3P+N mantém o neutro contínuo. O grupo `Neutral` contém uma única linha entre y = 4 e 92. A fusão destacada interrompe a primeira fase. |
| 5002 e 5007 | São duas fases. Ambas recebem cartucho. Quatro terminais por si só não identificam um neutro. |
| 5006 e 5009 | A lâmina do neutro acompanha o comando do seccionador, sem cartucho. Centre cada cartucho de fase sobre a própria lâmina e use vínculo tracejado entre polos. |
| 6000 a 6004 | No 6004, N ocupa a primeira coluna. Os dois nomes N estão nos índices 0 e 4. A marca de proteção acompanha as três fases. A quarta lâmina também se move. |
| 6008 a 6012 | Separe o disparador térmico e a indicação magnética do vínculo. Em 6011 e 6012 o neutro seccionado fica à direita. |
| 6005 e 6006 | Represente o contorno comum de medição diferencial incluindo N. Mantenha os polos separados e as lâminas solidárias. |
| 6007 | O indicador de disparo é a parte que muda. O solucionador estudado preserva 0–3, 1–4 e 2–5 nos bimetais principais. |
| 6013 e 6014 | Centre o PE entre colunas. A ação manual modelada indica o primeiro ramo para PE, respectivamente 0–2 e 0–4. Mantenha os outros ramos legíveis. |

### Contato auxiliar NA 7000

Compare a [vista aberta](../assets/exercicio-7000/7000-A-0.svg) com a [fechada](../assets/exercicio-7000/7000-A-1.svg). A referência escolhida tem lâmina reta e inclinada. Preserve o terminal superior em (0, 0), o inferior em (0, 96), o pivô em (0, 72) e a barra de (0, 34) a (21, 34). A geometria fixa é idêntica nos dois desenhos.

- **Repouso.** A extremidade livre fica em x = -16,417 e y = 26,895 px. Na altura da barra, a lâmina passa 13,83 px à esquerda do início da barra.
- **Acionado.** A extremidade livre fica em x = 16,417 e y = 26,895 px. A lâmina cruza o interior da barra em x = 13,83, com ponta visível acima dela e barra visível à direita do cruzamento. Não acrescente um terceiro borne nem esconda a inclinação quando o contato fechar.
- **Identificação.** Os nomes iniciais 13 e 14 pertencem às propriedades da peça. Use os [anexos de referência](fontes.md#contato-auxiliar-7000) para a forma e o catálogo para a função.

**Ponto de atenção na simulação.** Em `sim/solver/` o acionamento dos fusíveis simples é agrupado por peça. O desenho de fusão individual de 5001 e 5004 representa uma proposta. Para migrar, defina o resultado esperado de cada par antes da modificação e teste em separado a fase interrompida, as outras fases e N. Renomear N na interface não deve deslocar o polo protegido. Também verifique os pares em `sim/rules.rs`.

## 4. Válvulas e fontes de ar

O [painel de acionamentos](../../../../crates/rustsimu-core/desenhos/actuators.svg) é o catálogo visual. Ao corrigir mola, botão, solenoide, piloto ou rolete, pesquise todas as cópias em SVG, construtores Rust, painéis e estados. Compare o mesmo módulo dos dois lados, inclusive o espelhamento da barra oblíqua. Um painel de ilustração não estabelece quais opções estão habilitadas no editor.

1. Na 3/2 com botão verifique alimentação, trabalho e escape em duas posições. Na 5/2 teste os dois caminhos simultâneos e a via bloqueada. Na 5/3 e 4/3 identifique a função central da configuração. Não deduza o tipo de centro pela quantidade de casas.
2. Na OU PVS1 confira a seleção 1 para 3 ou 2 para 3. A esfera encosta na sede oposta sem atravessá-la. Na E PVS3 ensaie cada entrada isolada e depois as duas. Na PVS2 compare alimentação de 1 para 2 com descarga de 2 para 3.
3. Na PVS4 confira o caminho regulado de 1 para 2 e o livre no sentido oposto. Diferencie o assento da retenção dos arcos do estrangulador. Na PVP1 separe seta de regulagem, mola e borda. Nos temporizadores PVG2 e PVG3 mantenha reservatório e quadro fixos. Confira antes do prazo, no limiar, depois do prazo e na despressurização. No estudo antigo do NA falta a variante original atuada.
4. Em PPE1 e PRV preserve a posição da conexão com o restante da rede. Em PAV1 use 1 para entrada de ar, 2 para vácuo e 3 para descarga. A marca da via 2 é uma polilinha em forma de circunflexo largo. A via 3 do desenho de referência termina em escape atmosférico. Há dois círculos conectáveis. Não acrescente um terceiro ponto só porque há três números.

## 5. Conjuntos, instrumentos e movimento

| Peça | Geometria e ensaio |
|---|---|
| PAV1S | Ventosa simples ligada pela via 1 à via 2 de PAV1. Teste com e sem alimentação no ejetor. |
| 10507 | Conjunto com ejetor integrado. Consulte `symbols/pneu/atuadores.rs`. Y1+ e Y1- ficam em (48,-48) e (96,-48). As vias 1 e 3 ficam em (24,72) e (144,72) em px. Experimente comando sem alimentação de ar e depois com ar. |
| 10509 | As quatro propriedades Y1+, Y1-, Y2+, Y2- ficam em x = 0, 48, 96, 144 e y = -48. As vias 1, 3, 5 ficam em x = 72, 96, 48 e y = 72 nessa ordem. Eixo à direita. Arco de giro à esquerda. Ponto móvel em órbita de raio 9. Ao parar, retenha o ângulo e retire a seta. |
| PAR2 e HMOTO | Bornes separados verticalmente por 72 px. O primeiro indica giro sem sentido especificado e usa triângulos vazios. No segundo use triângulos cheios e seta coerente com A para B ou B para A. Compare passagem, retorno obstruído e centro fechado. Pressão retida isoladamente não sustenta a rotação. |
| Cilindros, garra e rotativo | Examine curso inicial, metade e fim. Verifique comprimento da haste, compressão da mola, batentes, simetria da garra e folga ao redor do carro. Mantenha a carcaça e os bornes elétricos fixos. Em 10503 a linha superior fica em -9 unidades da folha. |
| HTANQ, HBOMB e HACUM | Preserve a leitura de reservatório, conversão de energia e armazenamento. Compare o sentido do triângulo da bomba com o do motor. |
| HLIMP, HRETN, HREGB e HREGU | Separe alívio, bloqueio, regulagem e bypass. Teste os dois sentidos e a atuação em torno do ajuste. |
| 152841 e HMANO | Verifique a tomada, o centro do ponteiro e o espaço para o valor em repouso e no máximo. A indicação dinâmica pertence ao instrumento em execução. |
| PSW1, PEW e HPRES | Os padrões elétricos dos dois primeiros são 13/14 e A1/A2. Separe os fios da tomada de fluido. No terceiro confira a associação por TAG em vez de desenhar bornes adicionais. |
| 7576 e 7588 | Propriedades +, -, Q em x = -24, 0, 24 e y = -72. Via 1 em (0,0). Ensaiar NA e NF com e sem vácuo, alimentação e TAG do dispositivo monitorado. |

## 6. Do HTML para o simulador

A revisão visual pode terminar no HTML. Quando o pedido inclui integração, identifique o consumidor verdadeiro antes da edição. Vários arquivos em Docs entram no executável por `include_str!`. Algumas peças são geradas por comandos ou compostas dinamicamente e exigem outra rota.

| Pergunta | Caminhos a partir da raiz do checkout |
|---|---|
| Que regras e exceções estão em vigor? | `AGENTS.md`, `Docs/normas/Padronizacao-Grid-Bornes-SVG.md` e `Docs/normas/Pecas-Fluidos-Novo-Estilo.md`. Verifique divergências com o código atual. |
| Onde começa a peça? | Em `crates/rustsimu-core/src/symbols/` procure `mod.rs`, `catalog/` (as definições, um ficheiro por família), `canonical.rs`, `svg_symbol.rs`, `pneu/palette.rs`, `pneu/symbols.rs` e `pneu/qet_map.rs`. |
| Onde nasce a geometria? | Sob `symbols/pneu/` procure `pecas_valvula.rs`, `valvulas_ar.rs`, `valvulas_fixas.rs`, `valvula.rs`, `atuadores.rs`, `cilindro.rs`, `motores.rs`, `ar.rs`, `hidraulica.rs` e `svg_editaveis.rs`. Siga os IDs até os arquivos incorporados. |
| Onde êmbolo, contatos e fluido mudam? | `sim/solver.rs` e `sim/solver/`, `sim/rules.rs`, `sim/fluids.rs` e `sim/fluids/`, `sim/actuators.rs` e `sim/timers.rs`. Verifique também o cache e as chaves de estado da peça. |
| Como preservar projetos? | Confira `editing/properties.rs`, `model/`, `files/io.rs`, `symbols/canonical.rs` e o carregamento de cabos. Respeite as fronteiras do núcleo e as regras do AGENTS.md atual. |

Exemplos de busca a partir do checkout e testes focados antes da validação completa.

```bash
rg -n '10509|reversible_air_motor|include_str!' crates/rustsimu-core/src/symbols/pneu
rg -n '5004|6004|6014|3020' crates/rustsimu-core/src/sim
cargo test --test simbolos
cargo test --test ficheiros pecas_de_oleo_e_vacuostatos_redesenhados_mantem_os_cabos
cargo test --test fluidos vacuo
cargo test --test fluidos par2_roda_nos_dois_lados_e_para_ao_fechar_o_centro
cargo test --test fluidos hmoto_inverte_com_a_4_3_e_para_sem_vazao
cargo test --test fluidos motor_pneumatico_10509_inverte_a_seta_e_conserva_o_angulo_no_centro
```

A validação completa do checkout estudado segue esta ordem. Consulte o AGENTS.md vigente para alvos adicionais. As duas últimas linhas abrem a aplicação em sessões separadas.

```bash
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test --all-targets
cargo run
cargo run --release
```

No editor, coloque a peça, ligue todas as vias, renomeie bornes, gire, espelhe quando aplicável e alterne os estados. Salve uma cópia em formato nativo, reabra e inspecione os extremos dos fios em cada folha. Exporte e confira o resultado. Para uma mudança de comportamento, defina uma tabela de estímulo, saída, sentido e instante esperado a partir da função e da documentação. Compare com o valor medido na simulação. A ida e volta pelo mesmo código pode reproduzir o mesmo erro.
