# Notas das versões

O que mudou para quem usa o RustSimu. Os pacotes estão na [página de versões](https://github.com/caiojordao84/RustSimu/releases).

## 0.0.3

**Desenhar**

- Uma peça largada sobre os fios corta-os e fica em série. Os bornes alinhados ligam-se sozinhos, e ao apagar um contacto ou uma proteção o fio volta a fechar.
- As três fases traçam-se de uma vez, com ou sem neutro.
- **Blocos prontos:** sete circuitos completos para pôr na folha, e os que guardar da sua seleção.
- **Copiar um aparelho faz outro aparelho:** ao colar, duplicar ou arrastar com `Ctrl` uma bobina com os contactos dela, ficam todos com a mesma TAG nova. Antes, os contactos colados continuavam a obedecer à bobina original. Um contacto copiado sozinho continua na dele.
- **Fios numerados** por potencial, com secção e comprimento, e **cabos** com condutores marcados por número ou cor.
- **Bibliotecas de símbolos** próprias, a partir de `.svg`, e um **editor de símbolos** com guia ilustrado em PDF.
- Os símbolos elétricos foram redesenhados, e os fios encostam às peças também nas folhas exportadas.

**Projeto**

- **Vários projetos abertos** ao mesmo tempo, cada um no seu separador.
- **Árvore de folhas**, por local e função.
- **Legenda da folha** com modelos e um editor próprio.
- **Verificação do projeto** (`F8`): o que ficou por ligar ou por acabar, na parte elétrica, no ar e no óleo.
- A folha no ecrã tem agora a medida do papel.

**Listas e relatórios**

- **Relatórios do projeto:** capa, índice, peças por aparelho, réguas de bornes, ligações e cabos, em PDF, Excel e CSV.
- **Tabela de peças** dentro da folha, sempre atualizada.
- **Catálogo de artigos** com preços, fotografias e fichas técnicas, e importação da tabela de preços do fornecedor.

**Abrir circuitos do FluidSIM (`.ct`)**

- Os tubos chegam a direito aos bornes e as ligações são exatamente as do ficheiro. Muitos saíam na diagonal, cortados ao meio ou nem apareciam.
- As válvulas trazem os comandos do original (piloto de ar, solenoide, rolete, botão, alavanca, mola), com a pilotagem ligada.
- As reguladoras de caudal e as válvulas de simultaneidade vêm de pé, como no original, e ligadas ao circuito.
- O rolete e os sensores ficam ligados ao cilindro que os aciona, pela régua de deslocamento do ficheiro.
- O gerador de sinal, o voltímetro e os controladores têm desenho próprio, com os bornes na grelha e com nome. Ainda não simulam.
- A legenda da folha traz o nome e a data do ficheiro, e a folha é maior do que A4 quando o desenho não cabe.

**Corrigido**

- O PDF com mais de uma folha saía em branco.
- Os fios de potência perdiam a cor da fase em arranques estrela-triângulo e com inversão de sentido.
- Os números dos fios não saíam nas folhas exportadas.
- As letras da folha saíam das caixas ao afastar o zoom.
- A lista de ligações de um borne mudava de ordem de cada vez que se abria.
- Uma válvula de duas posições só com comando manual, sem mola, volta à posição de repouso ao segundo toque.
- Ao abrir um projeto antigo com peças que mudaram de tamanho, os fios religam-se em ângulo reto.
- No Android, o botão Voltar fecha a janela aberta, larga a ferramenta ou para a simulação. Antes saía logo do programa.
- No Android, os botões do fundo das janelas já não ficam por baixo dos botões do sistema.
- Num tablet ao alto ou numa janela estreita, a lista dos relatórios já não fica por cima dos botões.
- A legenda de um `.cad` do CADe_SIMU vinha com campos trocados: a data no subtítulo e o nome do ficheiro na revisão. Ao gravar em `.cad` acontecia o mesmo.
- Os exemplos têm agora o título e a data certos na legenda.

**A saber ao atualizar**

- Os projetos da 0.0.2 abrem como antes.
- Nos `.ct`, as peças digitais, os sinais analógicos e o GRAFCET ainda não vêm. O relatório de conversão diz o que ficou de fora.
- Um projeto já guardado a partir de um `.cad` fica com a legenda que tinha: acerta-se nas propriedades da folha, ou abrindo o `.cad` outra vez.
- O `.cad` não tem lugar para o subtítulo nem para a revisão: não vão ao exportar.
- A interface antiga, feita em Iced, deixou de fazer parte do código.

## 0.0.2

- A aplicação passou a ser uma só para computador, tablet e telemóvel, feita em Slint, em todos os pacotes.
- Primeiro APK para Android.
- Peças de ar e de óleo redesenhadas, com todas as vias à vista.
