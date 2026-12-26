use super::*;

fn rede(trocos: &[Troco], bornes: &[Point]) -> Rede {
    Rede {
        trocos: trocos.to_vec(),
        bornes: bornes.iter().copied().collect(),
    }
}

/// Os pontos da grelha por onde a rede passa, e os que são cantos ou pontas.
fn pontos(r: &Rede) -> (HashSet<Point>, HashSet<Point>) {
    let todos = (r.trocos.iter()).flat_map(|&(a, b)| passos(a, b).flat_map(|(p, q)| [p, q]));
    let pontas = r.trocos.iter().flat_map(|&(a, b)| [a, b]);
    (todos.collect(), pontas.chain(r.bornes.clone()).collect())
}

fn separadas(a: &Rede, b: &Rede) -> bool {
    let ((ta, pa), (tb, pb)) = (pontos(a), pontos(b));
    pa.is_disjoint(&tb) && pb.is_disjoint(&ta)
}

/// Os bornes da rede estão todos ligados entre si.
fn inteira(r: &Rede) -> bool {
    let passos = (r.trocos.iter()).flat_map(|&(a, b)| passos(a, b)).collect();
    let bocados = bocados(&passos, &r.bornes);
    bocados.len() == 1
}

#[test]
fn um_cruzamento_fica_como_esta() {
    let mut redes = [
        rede(&[((0, 12), (24, 12))], &[(0, 12), (24, 12)]),
        rede(&[((12, 0), (12, 24))], &[(12, 0), (12, 24)]),
    ];
    let antes = redes.each_ref().map(|r| r.trocos.clone());
    desvia(redes.iter_mut(), std::iter::empty());
    assert_eq!(redes.each_ref().map(|r| r.trocos.clone()), antes);
}

#[test]
fn um_tubo_da_a_volta_a_ponta_de_outro() {
    let mut redes = [
        rede(&[((0, 12), (48, 12))], &[(0, 12), (48, 12)]),
        rede(&[((24, 12), (24, 48))], &[(24, 12), (24, 48)]),
    ];
    desvia(redes.iter_mut(), std::iter::empty());
    let [a, b] = &redes;
    assert!(
        separadas(a, b) && inteira(a) && inteira(b),
        "{:?}",
        a.trocos
    );
    assert_eq!(b.trocos, [((24, 12), (24, 48))], "só um se desvia");
    // Só o bocado à volta da ponta é que sai do sítio.
    assert!(a.trocos.contains(&((0, 12), (21, 12))), "{:?}", a.trocos);
}

#[test]
fn dois_tubos_um_por_cima_do_outro_separam_se() {
    let mut redes = [
        rede(&[((0, 0), (60, 0))], &[(0, 0), (60, 0)]),
        rede(
            &[((12, 0), (48, 0)), ((12, 0), (12, 30)), ((48, 0), (48, 30))],
            &[(12, 30), (48, 30)],
        ),
    ];
    desvia(redes.iter_mut(), std::iter::empty());
    assert!(separadas(&redes[0], &redes[1]));
    assert!(inteira(&redes[0]) && inteira(&redes[1]));
}

#[test]
fn nao_se_passa_por_um_borne_sem_tubo() {
    let mut redes = [rede(&[((0, 0), (30, 0))], &[(0, 0), (30, 0)])];
    desvia(redes.iter_mut(), [(15, 0)].into_iter());
    assert!(!pontos(&redes[0]).0.contains(&(15, 0)));
    assert!(inteira(&redes[0]));
}

#[test]
fn uma_ponta_sem_peca_recua() {
    // O primeiro tubo acabava numa peça que não veio, em cima do borne do segundo.
    let mut redes = [
        rede(&[((0, 0), (30, 0))], &[(0, 0)]),
        rede(&[((30, 0), (30, 30))], &[(30, 0), (30, 30)]),
    ];
    desvia(redes.iter_mut(), std::iter::empty());
    assert_eq!(redes[0].trocos, [((0, 0), (27, 0))]);
    assert_eq!(redes[1].trocos, [((30, 0), (30, 30))]);
}
