---
name: rustsimu-html-svg
description: Cria e amplia comparadores HTML de símbolos SVG do RustSimu em português do Brasil. Use na revisão visual de elementos elétricos, pneumáticos e hidráulicos, na preparação de desenhos por estado e na verificação de bornes e integração com rustsimu-core.
---

# Revisar símbolos do RustSimu

Leia o pedido atual, o AGENTS.md que rege o checkout e o [handout](HANDOUT.md). Os mesmos passos valem para agentes sem suporte a skills. Todos os caminhos do pacote são relativos a esta pasta. Os comandos abaixo partem dela. Use uma cópia de trabalho, de preferência a versão mais recente no projeto.

## Escolha o destino

- Para uma seção elétrica, amplie o HTML que o usuário já está revisando. Referência principal em [revisao-alimentacoes.html](assets/Estilo-Valvulas-SVG/revisao-alimentacoes.html). Preserve as outras seções. Mostre Atual e Proposta A em escala idêntica.
- Em fluidos, use os SVGs editáveis e consulte [hidráulica e sensores](assets/Estilo-Valvulas-SVG/revisao-hidraulica-sensores.html) para composição, leitura e exportação. Para uma prévia simples, siga a estrutura enxuta do comparador elétrico. Os três arquivos em [estudos](assets/estudos) registram fases anteriores. Novos desenhos seguem a opção A.
- Se o pedido for uma revisão em HTML, limite a entrega à revisão. Alterar a biblioteca, o comportamento físico, a pinagem ou projetos existentes depende do escopo pedido. Algumas peças do núcleo incorporam diretamente arquivos em Docs. Confira o consumidor antes de editar um SVG.
- Em caso de conflito, confronte código atual, propriedades, testes e referência aceita. Registre a divergência e a decisão. Um número, uma cor ou o nome do arquivo isolado não provam a função.

## Fluxo que deve ser reproduzível

1. Obtenha as peças e os bornes reais. Consulte [procedimentos e comandos](references/oficina.md) para extrair uma categoria. Não deduza a paleta por intervalos de código. Faça uma tabela de posições e estados antes de desenhar.
2. Confira uma referência técnica e uma de fabricante apropriadas ao dispositivo. Use [fontes e limites](references/fontes.md) como ponto de partida. Separe função, convenção do projeto e escolha estética.
3. Leia o [mapa de decisões](references/decisoes.md) e o SVG de referência da família. Conserve a âncora, a ordem de item.pins e as posições em todos os estados. Em peças mistas, represente também alimentação, retorno ou escape conforme o componente. Nomes elétricos vêm das propriedades, inclusive Y1± e Y2±. Desenhe os nomes na camada da folha ou na sobreposição HTML, nunca nos comandos ou no SVG elétrico.
4. Redesenhe por geometria. Crie estados explícitos, atualize CSS e atributos necessários ao leitor nativo. O componente ativo precisa ser distinguível mesmo quando a cor não muda. Evite sobrepor traços, círculos duplicados, texto sobre condutores e ligações mecânicas que pareçam fios.
5. Confronte os estados lado a lado, edite um borne, alterne a malha, confira 320, 736 e 1024 px e os temas claro e escuro. Verifique a geometria no leitor Rust antes de declarar compatibilidade. Para simulação, use também um circuito com resultado esperado independente.
6. Entregue o caminho efetivo, códigos, decisões não solicitadas, limitações, referências consultadas e o que realmente foi testado. Indique se houve integração. Não anuncie aprovação normativa com base numa revisão gráfica.

## Primeiro ensaio

Em uma pasta de trabalho com permissão de escrita, gere uma cópia com o exemplo de contato auxiliar NA. O código 7000 é um exercício e não integra a revisão principal. Confira a [comparação dos estados](references/pranchas/04.png). A lâmina inclinada fica afastada em repouso e cruza a barra fixa ao fechar. Preserve o contato visível nos dois estados.

```bash
python3 scripts/revisao.py verificar
python3 scripts/revisao.py fluidos
python3 scripts/adicionar.py assets/exercicio-7000/secao.json ensaio.html
python3 scripts/revisao.py verificar --html ensaio.html --base assets/Estilo-Valvulas-SVG/revisao-alimentacoes.html
```

O gerador atende ao perfil de dois estados, com entradas superiores e saídas inferiores em quantidades iguais. Para bornes laterais, derivações, múltiplos estados ou peças compostas, adapte o mapa e os testes conforme o [roteiro técnico](references/oficina.md). Nunca use o exemplo para substituir seções mais novas.

## Roteiro de continuação

O [inventário](references/inventario.md) reúne as peças, estados e arquivos da cópia. Para retomar, registre o componente de referência, a discrepância observada, a propriedade de cada borne, o que deve se mover e o que deve ficar fixo. Os arquivos de circuitos são evidência histórica. A versão corrente do simulador define a pinagem que deverá ser ensaiada.
