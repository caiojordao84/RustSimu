# O `.ct` do FluidSIM só se importa

**Decidido em** 17/12/2026.

## O que se decidiu

Um `.ct` abre-se e passa às nossas peças. **Não se grava em `.ct`.** As ligações do ficheiro são as que ficam: nenhum tubo se perde nem se liga a outro por passar por cima dele.

## Porquê

A exportação perdia quase tudo e não havia maneira de a confirmar sem o programa original. Um ficheiro que parece bom e não abre é pior do que não o fazer.

## O que ficou de fora

Os exemplos que vêm com o FluidSIM são da Festo e **não se juntam ao repositório**, nem os ficheiros nem os desenhos. Desde antes desta regra, estão lá quatro projetos já decifrados, com que o leitor se testa (pelo menos dois são desses exemplos), e o catálogo de desenhos `PIC.BIN`. Os testes com a coleção inteira correm a pedido, com `RUSTSIMU_CT=<pasta>`.

O que ainda não se traduz está em [Pecas-CT-Em-Falta.md](../Pecas-CT-Em-Falta.md).

## Onde se vê

`crates/ct-parser` lê o ficheiro, `files/ct/` passa-o às nossas peças. O teste é o `ficheiros/fluidsim.rs`.
