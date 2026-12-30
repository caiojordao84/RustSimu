# Fontes e roteiro de pesquisa

[Início](../SKILL.md) · [Guia](../HANDOUT.md) · [Decisões](decisoes.md) · [Inventário](inventario.md)

A primeira seção reúne os endereços registrados no comparador elétrico. As demais são referências de apoio para reproduzir e ampliar a pesquisa. O conjunto preserva as fontes identificáveis e a relação de cada uma com o desenho. Não há um histórico completo das buscas antigas. As páginas de catálogo das normas identificam o assunto e a edição. Para declarar conformidade formal, consulte o texto e o símbolo aplicáveis na edição pertinente. Os exemplos de fabricante descrevem produtos específicos. Os PDFs externos ficam nos respectivos editores e podem mudar de endereço ou paginação.

## Referências presentes na revisão elétrica

| Documento | O que examinar | Decisão local que ele ajuda a avaliar |
|---|---|---|
| [IEC 60617, base de símbolos](https://webstore.iec.ch/en/publication/2723) | Categoria e função do símbolo elétrico | Identificar o componente e seus qualificadores antes de escolher o contorno. |
| [IEC 60445, identificação](https://webstore.iec.ch/en/publication/66712) | Terminologia de terminais e condutores | Distinguir fase, neutro e proteção. A edição das legendas por propriedades é uma decisão do RustSimu. |
| [MENNEKES, SCHUKO](https://www.mennekes.org/industry/knowledge/about-product-solutions/product-knowledge/schukor/) | Sistema de tomada e contato de proteção | Separar a composição física da proposta específica de entrada e saída no simulador. |
| [Prancha de enrolamentos, p. 34](https://support.maxem.io/hubfs/IEC%2060617%20SYMBOLS.pdf?hsLang=en#page=34) e [conversão, p. 42](https://support.maxem.io/hubfs/IEC%2060617%20SYMBOLS.pdf?hsLang=en#page=42) | Círculos dos enrolamentos, ligações e sinais de conversão | Aproximar a composição do 3012 à do 3017 e separar CA de CC. |
| [Prancha de proteção e manobra, p. 17](https://support.maxem.io/hubfs/IEC%2060617%20SYMBOLS.pdf?hsLang=en#page=17) e [Schneider Electric, Acti9, p. 41](https://download.se.com/files?p_Doc_Ref=Catalogo+Completo+Acti9#page=41) | Cartucho, seccionamento, relé térmico e variantes de polos | Verificar em qual ramo há cartucho e como a manobra é compartilhada. |
| [Prancha de disjuntores, p. 14](https://support.maxem.io/hubfs/IEC%2060617%20SYMBOLS.pdf?hsLang=en#page=14) e [Schneider Electric, partidas de motor, p. 45](https://download.se.com/files?p_Doc_Ref=A1+-+Enclosed+starters_EN#page=45) | Contato fixo, comando e disparadores | Conferir o símbolo de disjuntor, a separação entre proteção e lâmina e o vínculo mecânico. |
| [Schneider Electric, funcionamento do DR](https://www.se.com/br/pt/faqs/FA159992/) | Condutores envolvidos na detecção diferencial | Conferir o contorno comum dos polos em 6005 e 6006. |
| [Prancha de proteção contra surtos, p. 18](https://support.maxem.io/hubfs/IEC%2060617%20SYMBOLS.pdf?hsLang=en#page=18) | Derivações e limitadores | Distinguir a descarga para PE de uma manobra em série. |

A coletânea de pranchas hospedada pela Maxem é uma referência visual secundária. Confira a origem do símbolo na base IEC quando a distinção depender de uma variante. A numeração das páginas é a usada no comparador. Se o leitor ignorar o fragmento `#page`, procure pelo nome do componente.

Como apoio, veja a [explicação de polos do DR](https://www.se.com/br/pt/faqs/FA405013/). Para conferir variantes comerciais, procure a linha [STI](https://www.se.com/es/es/product-range/897-sti/?parent-subcategory-id=1655) e a ficha do [Siemens 3RV2121-4AA10](https://support.industry.siemens.com/teddatasheet/?caller=SIOS&format=pdf&language=en&mlfbs=3RV2121-4AA10#page=7). Catálogos gerados por região podem exigir nova seleção do produto. Uma linha comercial não estabelece a regra para todas as instalações.

### Contato auxiliar 7000

O usuário forneceu duas referências para a forma do contato fechado. Ambas mostram uma lâmina inclinada que cruza a barra horizontal do contato fixo. A [primeira figura](contato-7000/lamina-reta.png) tem ponta reta e foi adotada na Proposta A. A [segunda figura](contato-7000/lamina-dobrada.png) mostra a ponta dobrada. Os números impressos nas figuras pertencem aos respectivos exemplos. A peça 7000 do RustSimu permanece normalmente aberta, com nomes iniciais 13 e 14 vindos das propriedades. Veja a [comparação dos estados](pranchas/04.png).

## Pneumática, hidráulica, vácuo e medição

| Referência de apoio | Aplicação ao desenho |
|---|---|
| [ISO 1219-1](https://www.iso.org/standard/60184.html), [ISO 1219-2](https://www.iso.org/standard/51200.html) e [ISO 1219-3](https://www.iso.org/standard/62614.html) | Diferenciar símbolo, representação no circuito e composição por módulos. Investigar separadamente as três questões. |
| [SMC, Pneumatic Symbols](https://www.smc.eu/en-eu/products/standards-and-manuals/pneumatic-symbols) | Comparar a mesma função em famílias distintas, contar vias e posições e examinar acionamentos. Verificar a leitura reduzida. |
| [Festo Didactic, material de simbologia, p. 22](https://www.festo.com/media/catalog/156205_documentation.pdf#page=22) | Cruzar a linguagem de válvulas direcionais, bloqueios, controle de pressão e comandos com os símbolos usados em ensino industrial. |
| [SMC, família AQ, p. 3](https://static.smc.eu/pdf/AQ2_EU.pdf#page=3) | Conferir a saída pelo escape rápido e observar o assento nas duas posições. |
| [Festo, geradores VAD e VAK, p. 4](https://ftp.festo.com/Public/PNEUMATIC/SOFTWARE_SERVICE/Documentation/2020/EN/VAD-VAK_EN.PDF#page=4) | Conferir a associação de 1 com ar comprimido, 2 com vácuo e 3 com escape. A marca larga na via 2 segue a referência P/U/R fornecida pelo usuário, preservada em [vacuum_generator_rest.svg](../../../../crates/rustsimu-core/desenhos/vacuo-blocos-ar/vacuum_generator_rest.svg). |
| [Parker, Tecnologia hidráulica industrial, simbologia](https://www.parker.com/literature/Brazil/M2001_2_P_19.pdf#page=2) | Comparar linhas, triângulos, bomba, motor, atuador rotativo, retenção e regulagem em português. |
| [Bosch Rexroth, seleção de válvulas de controle de movimento](https://apps.boschrexroth.com/products/compact-hydraulics/CH-Catalog/pdf/18307-00.pdf#page=11) | Confrontar setas, portas e arranjos em aplicações hidráulicas. Identificar a variante exata antes de aplicar o símbolo. |

Para vacuostatos, o vínculo com a TAG e a resposta dos códigos 7576 e 7588 são decisões do projeto. Consulte o [comparador de medição](../../../../Docs/Estilo-Valvulas-SVG/revisao-hidraulica-sensores.html) e os testes do núcleo. Em uma peça nova identifique a tecnologia e o esquema elétrico exatos do fabricante. Uma foto do invólucro não determina NA, NF, polaridade ou quantidade de terminais.

## Desenho e programação do comparador

- [MDN, viewBox](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/viewBox) orienta o enquadramento comum e a conversão de coordenadas em porcentagens.
- [W3C, caminhos SVG](https://www.w3.org/TR/SVG2/paths.html) descreve os comandos geométricos. A compatibilidade efetiva depende também de `svg_symbol.rs`.
- [MDN, template](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/template) ajuda a organizar variantes inativas até o momento em que são clonadas.
- [MDN, ResizeObserver](https://developer.mozilla.org/en-US/docs/Web/API/ResizeObserver) descreve a observação do tamanho do contêiner para recalcular as legendas.

## Como pesquisar a família seguinte

1. **Nomeie a dúvida.** Por exemplo, no 6004, em qual coluna está N e quais colunas recebem a marca de disparo? A resposta combina o índice do projeto com a função do dispositivo.
2. **Procure pela função e pela variante.** Pesquise em português e inglês com o código do produto. Exemplos de consultas úteis são `fusível seccionador 3P+N esquema STI`, `motor protection circuit breaker wiring diagram GV2ME`, `quick exhaust valve symbol ports`, `vacuum ejector pneumatic diagram` e `hydraulic reversible motor ISO symbol`.
3. **Abra o documento de origem.** Veja a figura inteira, a legenda, o sentido de referência e os símbolos vizinhos. Separe esquema elétrico, desenho mecânico e foto de produto. Confira revisão, região, folha e variante. Se só houver miniatura, mantenha a decisão em aberto.
4. **Compare representações equivalentes.** Normalize escala, alinhe as vias e marque o que ficaria ilegível na paleta. Identifique forma funcional, convenção do projeto e liberdade estética. Registre divergências sem ocultá-las com mudanças de cor.
5. **Desenhe a partir de medidas próprias.** Refaça a geometria na malha do projeto. Evite decalcar material comercial ou colar uma imagem no SVG. Reabra em arquivo isolado e compare a leitura com o núcleo.

### Ficha para copiar na próxima revisão

| Campo | Preenchimento de exemplo |
|---|---|
| Código, nome e escopo | 6004, disjuntor-motor de quatro polos, revisão em HTML |
| Evidência local | O primeiro e o quinto nomes de propriedade são N. Os índices correspondentes são 0 e 4. |
| Dúvida técnica | Quais lâminas recebem a indicação de proteção da proposta? |
| Fonte a citar | Fabricante, documento, modelo, figura ou página, URL, edição e data da consulta efetiva |
| Decisão | Manobra de quatro polos, proteção nas três fases e N à esquerda. |
| Ensaio | Alterar os dois nomes N, fechar e reabrir, comparar todas as posições e inspecionar o neutro. |
| Limite | A alteração da maquete não muda o solucionador. |
