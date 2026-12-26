# Oficina de continuação

[Início](../SKILL.md) · [Guia ilustrado](../HANDOUT.md) · [Inventário](inventario.md) · [Decisões](decisoes.md) · [Fontes](fontes.md)

A pasta trabalha dentro do repositório: os desenhos de ar e de óleo são os de `crates/rustsimu-core/desenhos`, que o programa compila, e não há outra cópia. O comparador deles está em `Docs/Estilo-Valvulas-SVG`. Quem usa um agente genérico pode indicar o caminho de `SKILL.md` como primeira leitura. Em uma ferramenta que descubra skills por diretório, use o diretório interno `rustsimu-html-svg` do ZIP. Não é preciso instalar a skill para executar os exemplos. Preserve o original como referência.

## 1. Abrir uma bancada de trabalho

Os blocos abaixo usam Bash na pasta desta skill. Python 3.10+ e biblioteca padrão bastam para o exercício e a inspeção estática. Se houver Node no PATH, a inspeção verifica também a sintaxe do JavaScript. O navegador pode abrir os HTMLs por arquivo local, sem rede, servidor, biblioteca de UI nem etapa de compilação.

```bash
export PYTHONDONTWRITEBYTECODE=1
LAB="$(mktemp -d)"
MODELO="$PWD/assets/revisao-alimentacoes.html"
printf '%s\n' "$LAB"
python3 scripts/revisao.py verificar
python3 scripts/revisao.py fluidos
python3 scripts/adicionar.py assets/exercicio-7000/secao.json "$LAB/aula.html"
python3 scripts/revisao.py verificar --base "$MODELO" --html "$LAB/aula.html"
python3 scripts/revisao.py extrair "$LAB/vetores" --html "$LAB/aula.html"
```

Na edição distribuída o primeiro relatório mostra 46 componentes, 139 SVGs e 25 componentes com dois estados. A inspeção de fluidos encontra 76 arquivos e 32 pares, com três deslocamentos documentados. A aula dá 47 componentes, 143 SVGs e 26 com dois estados. O arquivo `aula.html` abre em Contatos auxiliares. Altere 13 e 14, feche o contato e volte à seção Disjuntores. A malha deve passar pelas mesmas coordenadas nas duas colunas. A lâmina de 48 px fica à esquerda em repouso e cruza a barra horizontal à direita ao fechar. O traço vertical contínuo reprova o exercício.

`extrair` escreve os blocos sem a camada de propriedades como `código-versão-estado.svg`, com versão `atual` ou `A` e estado `fixo`, `0` ou `1`. Cada saída precisa de um caminho novo. Para a prova manual, abra `aula.html` e os dois SVGs de proposta também de forma independente. O XML extraído reproduz o bloco, inclusive variáveis CSS. Faça uma cópia com cores resolvidas quando o leitor externo exigir.

Para verificar também o próprio validador, rode `python3 scripts/testes.py`. A rotina trabalha em diretórios temporários. Confere o comprimento, a inclinação e o cruzamento da lâmina, rejeita o fechamento por um único traço vertical, injeta erros de índice, nome fixo, CSS, enquadramento, estado ausente, duplicata, deslocamento e cartucho no neutro e exige que sejam detectados. Em fluidos, o verificador conhece os quatro arquivos estáticos com sufixo `_rest` desta edição. Atualize essa lista se uma nova peça estática usar o mesmo sufixo.

## 2. Consultar a versão real

Troque a variável pelo diretório que contém o Cargo.toml do RustSimu. Mantenha as aspas em caminhos com espaços. A extração usa Cargo e rustc, o lockfile, as dependências e o alvo nativo do checkout. Pode popular o cache de compilação. Nenhum módulo de depuração é acrescentado ao repositório.

```bash
REPO="/caminho/para/cade-simu-rs"
BASE="$REPO/Docs/Estilo-Valvulas-SVG/revisao-alimentacoes.html"
git -C "$REPO" status --short
git -C "$REPO" rev-parse --short HEAD
python3 scripts/revisao.py verificar --html "$BASE"
python3 scripts/nucleo.py "$REPO" catalogo 7000 "$LAB/peca"
cat "$LAB/peca/7000.tsv"
python3 scripts/nucleo.py "$REPO" catalogo AuxiliaryContacts "$LAB/familia"
python3 scripts/nucleo.py "$REPO" validar "$LAB/vetores"
```

Escolha o identificador exato de `SymbolCategory`, por exemplo `ContactorsSwitches`, ou um código numérico. Verifique a própria paleta do projeto se ela agregar categorias. A ponte [nucleo.rs](../scripts/nucleo.rs) percorre `symbol_catalog()`. Cada TSV começa com grupo, código, nome, valor e origem da variante ativa. A tabela traz índice, nome padrão, `conn_pos` e `label_pos` em pixels vetoriais. A ordem das linhas é parte do contrato.

- O estado 0 usa `get_themed_symbol_svg_string`. Para 1, a ponte tenta o segundo caminho de `svg_paths()` e, para desenhos por comandos sem par de caminhos, `active_cmds`. Se faltar uma variante, rastreie a geração dinâmica antes de desenhar a coluna Atual. Confirme se o arquivo ativo é realmente diferente.
- A validação procura arquivos `N-A-*.svg` de códigos numéricos. Ela usa `parse_svg_content` e compara os terminais lidos, na ordem, aos do catálogo. Rejeita ajuste automático de grade, desenho vazio e texto. O aviso do 3020 é uma exceção delimitada para as três saídas propostas. Na base incluída passam 71 propostas e na aula passam 73, contando essa exceção.
- A leitura nativa não compara as curvas pixel a pixel, não avalia o circuito nem inspeciona todos os SVGs externos de fluidos. Confirme a implementação de cada família no editor. Se o núcleo mudar de API, atualize a ponte conforme a versão usada e registre a diferença.

## 3. Produzir a próxima seção

1. Faça uma cópia da base mais recente. Leia o histórico local e o [mapa de decisões](decisoes.md). Deixe clara a separação entre o usuário ter aprovado o estilo A e uma determinada proposta já ter sido integrada.
2. Complete uma ficha por peça. Registre código, família, referência, portas com posição e índice, posição de legenda, ações, estados, vias ligadas, partes fixas e divergência observada. Salve a referência de pesquisa e a decisão conforme o [roteiro](fontes.md).
3. Para um conjunto de dois estados, prepare em uma pasta `N.tsv`, `N-0.svg`, `N-1.svg` e os novos `N-A-0.svg` e `N-A-1.svg`. Escolha um único viewBox que contenha os extremos de todos. Observe os [arquivos do exercício](../assets/exercicio-7000). O gerador usa o quadro de A na coluna Atual, tira o título da versão antiga, converte cores conhecidas e associa o índice pelas coordenadas do TSV. Não corrige o desenho original.
4. Adapte [secao.json](../assets/exercicio-7000/secao.json). Use `id` inédito com 2 a 29 caracteres, primeira letra minúscula, demais letras minúsculas ou algarismos. Defina `titulo`, `comando` e `grupos`. Cada grupo tem `nome` e `pecas`. Cada peça tem `codigo` numérico, `nome` e pares de legendas `repouso` e `ativo` na ordem Atual, A. Prefira uma observação verificável por legenda. O primeiro registro abre selecionado. Em peças com quantidades diferentes de bornes em cima e embaixo, como o comutador, acrescente `bornes` à peça, com o rótulo de cada campo editável na ordem de `item.pins`: `["Comum", "Saída NF", "Saída NA"]`. Com `bornes`, a ordem dos terminais é livre, como nos relés com a bobina ao lado do contato. Uma peça sem segundo estado, como uma resistência, não leva `ativo`: entra num grupo só de peças fixas, com um único `N-A-fixo.svg`, e o comando de estado fica oculto.
5. O gerador atende a uma seção nova com uma única chave de estado. Sem `bornes`, a peça precisa dos bornes em y = 0 antes dos de y positivo e da mesma quantidade de entradas e saídas. Use SVGs próprios ou inspecionados. A incorporação de XML no HTML não constitui sanitização. Evite eventos embutidos, recursos remotos e marcação executável.

```bash
python3 scripts/adicionar.py "$LAB/familia/secao.json" "$LAB/revisao.html" --base "$BASE"
python3 scripts/revisao.py verificar --html "$LAB/revisao.html" --base "$BASE"
python3 scripts/revisao.py extrair "$LAB/propostas" --html "$LAB/revisao.html"
python3 scripts/nucleo.py "$REPO" validar "$LAB/propostas"
diff -u "$BASE" "$LAB/revisao.html" > "$LAB/mudancas.diff" || test $? -eq 1
```

A opção `--base` do verificador exige que os blocos de vetores anteriormente presentes fiquem idênticos. Para a correção intencional de um desenho antigo, execute também sem essa opção e audite as diferenças esperadas pelo código. A comparação de blocos não cobre o restante do CSS, dos controles e dos textos. Confira o diff completo antes de levar o arquivo ao destino. O gerador para se os marcadores do modelo mudarem. Localize as novas funções e ajuste o gerador, preservando as edições mais novas.

## 4. Adaptar o HTML à mão

**Estrutura.** A referência é um documento UTF-8 em português do Brasil. Mantenha CSS, desenho e script juntos. Preserve a seção, o seletor de componente por grupo, os botões anterior e próximo, as duas figuras com títulos e legendas, o comando do estado, a malha e o painel recolhível de propriedades. Deixe as fontes no fim. Nenhum menu de site é necessário.

| Trecho do comparador | Alteração necessária e conferência |
|---|---|
| `#rs-section`, `parts` e `select` | Adicione a chave nos dois mapas e um seletor com exatamente uma opção inicial. Preserve os códigos das outras seções. |
| `optgroup[data-mode]`, `modes` | Relacione o grupo à ação. `active` só muda a aparência da alimentação. `blown` significa fusão. `closed` e `breaker` fecham contatos. `tripped` indica disparo. `surge` destaca a descarga. Use outro controle se o significado mudar. |
| `template` e `draw` | Para cada versão guarde um bloco sem `data-state` quando fixo ou um por estado 0 e 1. O desenho é clonado com `cloneNode(true)`. Um fixo e um par do mesmo código e versão tornariam o seletor ambíguo. |
| `defaults`, `notes` e `alternateNotes` | Mantenha as propriedades na ordem do catálogo. Cada legenda tem duas metades. O estado alternativo usa seu próprio par. O verificador reconhece um registro por linha e arrays de nomes em JSON. |
| `pinField`, `draw` e `updateLabels` | Mapeie índice e legenda explicitamente para pinos laterais, PE, derivações e portas mistas. Atualize os dois lados com `textContent`. O modelo aceita quatro caracteres por nome. Usuários podem repetir nomes ou deixá-los vazios. |
| `render`, `display` e `fit` | Mostre somente o seletor e o controle aplicáveis. Preserve as edições ao alternar. Recalcule a largura após desenhar e em `ResizeObserver`. |
| `save` e `restore` | Valide seção, opções e arrays recebidos. Guarde apenas dados necessários. O suporte a `window.openai` é opcional. Abrir pelo navegador local não garante persistência após recarregar. |

Para três ou mais posições, use um seletor que enumere cada estado e adapte o validador de chaves, o teste de navegador e a restauração. Para hidráulica veja o segundo HTML. Compare em separado Atual × A e repouso × atuado. Abra o SVG de exportação isoladamente para testar estilos e dependências.

### Enquadramento e sobreposição

O viewBox descreve `x0 y0 w h`. Use a mesma relação de aspecto e o mesmo fator de escala para os dois desenhos. O modelo limita a arte por largura, altura e ampliação de 3,1 vezes. A altura da cena varia de 196 a 286 px. Preserve `min-width:0`, regras de contêiner e o tema por variáveis. A malha pertence ao fundo de `.rs-art`. Para cada eixo, o tamanho do ladrilho é `48 × 100 / extensão` por cento e sua posição é `-origem × 100 / (extensão - 48)` por cento. Se a extensão for 48, evite dividir por zero, use um deslocamento em unidades de contêiner ou amplie o quadro.

Calcule a posição da legenda após determinar o ponto de ancoragem. Na horizontal use `(labelX - x0) × 100 / w` e na vertical `(labelY - y0) × 100 / h`. No desenho de dois níveis use x + 7, y superior + 9 e y inferior - 9. O DPS usa recuo 5. Nas fontes do modelo, identificadas por y0 menor que -20, centralize em x e y = -50. Há ajustes para 3015, 3010 e polaridades de CC. Uma nova família pode ter y0 negativo sem ser uma fonte. Crie uma regra explícita para ela. `fit` só comprime horizontalmente quando o nome ultrapassa o espaço disponível. Se o texto virar um risco, abra o quadro ou reposicione a legenda.

## 5. Fazer a inspeção visual

Use Node com Playwright e Chromium compatível para automatizar a verificação. Se já estiverem disponíveis, só o último comando é necessário. A instalação opcional abaixo fica no laboratório. Ela exige rede. Para usar um executável instalado, defina `CHROMIUM` com seu caminho em vez de baixar o navegador.

```bash
npm install --prefix "$LAB/web" playwright
export NODE_PATH="$LAB/web/node_modules"
"$LAB/web/node_modules/.bin/playwright" install chromium
node scripts/navegador.cjs "$LAB/aula.html" "$LAB/telas"
```

O primeiro parâmetro substitui a página elétrica do pacote. Os outros quatro arquivos são lidos do pacote. O segundo parâmetro opcional grava capturas gerais. A rotina bloqueia HTTP e HTTPS, percorre os seletores, verifica os estados, altera o primeiro nome elétrico e procura cortes e transbordamento em 320 px claro, 736 px escuro e 1024 px claro. Inspecione ainda as linhas e as colisões ao alternar rapidamente. Use teclado, zoom, nomes largos e repetidos, cor monocromática e rótulos extremos. Verifique a navegação circular, o retorno de uma seção à outra e a abertura pelo celular. Capturas gerais não substituem a revisão de cada símbolo.

## 6. Reproduzir a publicação do guia

Edite [HANDOUT.md](../HANDOUT.md) em uma cópia editorial. Cada título de segundo nível inicia uma página. O primeiro parágrafo é a abertura. Há um par de desenhos por página em `pares` de [publicar.py](../scripts/publicar.py). A ordem dos pares deve acompanhar os capítulos. O script desenha as propriedades elétricas por cima dos símbolos exclusivamente para a impressão. Ele incorpora as fontes ao PDF e interrompe a publicação quando o texto invade a margem inferior. Não é um conversor Markdown geral.

Instale ReportLab no ambiente de Python. O PATH deve conter `rsvg-convert`, `pdftoppm` e `fc-match` com DejaVu Sans normal, negrito e mono. Pode definir `RUSTSIMU_FONT_DIR` apontando para a pasta dos três TTF no lugar de `fc-match`. O comando substitui o PDF e as imagens em `references/pranchas` na cópia editorial.

```bash
python3 scripts/publicar.py
pdftoppm -scale-to 1100 -png Handout-RustSimu.pdf "$LAB/pagina"
```

Inspecione cada página, compare os nomes de bornes com a versão corrente e confira a correspondência entre figura e legenda. Antes de compartilhar, abra a pasta em outro caminho e repita o exercício. Para a passagem ao próximo agente, entregue as decisões, as divergências ainda abertas e os registros do que foi executado.
