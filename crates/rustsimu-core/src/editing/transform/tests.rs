use super::*;

#[test]
fn composicao_das_orientacoes() {
    // Quatro rotações voltam ao início, em qualquer orientação.
    for o in 0..8 {
        let mut k = o;
        for _ in 0..4 {
            k = compose(Op::RotateCw, k);
        }
        assert_eq!(k, o);
        assert_eq!(compose(Op::RotateCcw, compose(Op::RotateCw, o)), o);
        assert_eq!(compose(Op::MirrorH, compose(Op::MirrorH, o)), o);
        assert_eq!(compose(Op::MirrorV, compose(Op::MirrorV, o)), o);
    }
    assert_eq!(compose(Op::RotateCw, 0), 1);
    assert_eq!(compose(Op::MirrorH, 0), 4);
    assert_eq!(compose(Op::MirrorV, 0), 5);
}
