use super::simplify_wire_segments;

#[test]
fn trocos_seguidos_passam_a_um_so() {
    let fios = simplify_wire_segments(vec![
        ((12, 0), (6, 0)),
        ((0, 0), (6, 0)),
        ((0, 0), (0, 6)),
        ((3, 3), (3, 3)),
    ]);
    assert_eq!(fios, [((0, 0), (0, 6)), ((0, 0), (12, 0))]);
}

#[test]
fn quatro_pontas_em_cruz_continuam_juntas() {
    let fios = simplify_wire_segments(vec![
        ((0, 6), (6, 6)),
        ((6, 6), (12, 6)),
        ((6, 0), (6, 6)),
        ((6, 6), (6, 12)),
    ]);
    // O horizontal fica partido na união; o vertical passa.
    let certos = [((0, 6), (6, 6)), ((6, 0), (6, 12)), ((6, 6), (12, 6))];
    assert_eq!(fios, certos);
}

#[test]
fn um_cruzamento_sem_pontas_nao_liga() {
    let cruz = vec![((0, 6), (12, 6)), ((6, 0), (6, 12))];
    assert_eq!(simplify_wire_segments(cruz.clone()), cruz);
}
