use super::*;

#[test]
fn os_bornes_tem_o_nome_que_a_folha_escreve() {
    for (classe, certos) in [
        (GERADOR, vec![(0, 0), (-6, 6)]),
        (VOLTIMETRO, vec![(0, 0), (0, 12)]),
        (
            CONTROLADOR,
            vec![(0, 0), (0, 18), (-15, 6), (-15, 12), (15, 9)],
        ),
        (
            CONTROLADOR_PID,
            vec![(0, 0), (0, 18), (-15, 6), (-15, 12), (15, 9)],
        ),
    ] {
        let (_, bornes) = svg(classe).expect(classe);
        let onde: Vec<_> = bornes.iter().map(|b| (b.x, b.y)).collect();
        assert_eq!(onde, certos, "{classe}");
        let conceito = crate::symbols::dictionary::global_concept_dictionary()
            .get_by_fluidsim_class(classe)
            .expect(classe);
        let no_desenho: Vec<_> = bornes.iter().map(|b| b.nome.as_str()).collect();
        let na_folha: Vec<_> = nomes(classe).iter().map(|n| n.0).collect();
        assert_eq!(no_desenho, conceito.canonical_pins, "{classe}");
        assert_eq!(no_desenho, na_folha, "{classe}");
    }
    assert!(svg("PVS4").is_none());
}
