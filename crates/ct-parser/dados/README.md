# O catálogo de desenhos do FluidSIM

`PIC.BIN` tem os desenhos das peças, em vetores. O programa leva-o dentro, e [`src/pic.rs`](../src/pic.rs) passa-os a
SVG. É usado pelas peças de ar que ainda não têm desenho nosso.

O formato está descrito no início de `pic.rs`. Uma peça nova não se tira daqui: desenha-se em
[`desenhos/`](../../rustsimu-core/desenhos/README.md).
