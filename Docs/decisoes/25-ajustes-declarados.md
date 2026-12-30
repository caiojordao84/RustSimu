# Os ajustes e as falhas declaram-se uma só vez

**Decidido em** 27/12/2026.

## O que se decidiu

Cada peça declara os seus ajustes e as suas falhas numa tabela: a chave, o nome, a unidade, a faixa e o valor inicial. O painel de propriedades, a gravação e a simulação leem-nos dali.

- **Na peça só fica o que não está no valor inicial**, num mapa de chave e texto (`params`). Um projeto antigo abre igual, e um valor estragado conta como o inicial.
- **As chaves vão para os projetos e não mudam.** O nome que se mostra é outro, nas quatro línguas.
- **Um número fora da faixa fica no limite**, e um texto que não é um valor não muda nada.
- **Uma falha é da peça, não da simulação:** guarda-se com o projeto. Duas falhas contrárias, como curto-circuito e circuito interrompido, não ficam ligadas ao mesmo tempo.
- **A faixa e o valor inicial são os da ficha**, e o teste `pecas` compara-os.

## Porquê

As fichas pedem 2594 ajustes e 232 falhas. Uma janela e um campo novo por ajuste não se mantinham nem se conferiam.

## O que ficou de fora

- Mudar os campos que já existem (tempo, pressão, abertura, fusível queimado…). Passam para aqui quando a ficha da peça for provada.
- O `.cad`: não tem onde os guardar, e o relatório de conversão avisa.

## Onde se vê

`rustsimu_core::symbols::params`, com as tabelas em `params/`; o painel em `src/sheet/properties/params.rs`, na aplicação; a prova em [`tests/pecas/`](../../crates/rustsimu-core/tests/pecas/README.md).
