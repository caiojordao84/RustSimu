use super::*;

#[test]
fn test_point_on_segment_collinearity() {
    // Horizontal
    assert!(point_on_segment(50, 20, 10, 20, 100, 20));
    assert!(!point_on_segment(50, 21, 10, 20, 100, 20));

    // Vertical
    assert!(point_on_segment(30, 45, 30, 10, 30, 90));
    assert!(!point_on_segment(31, 45, 30, 10, 30, 90));

    // Diagonal
    assert!(point_on_segment(20, 20, 10, 10, 30, 30));
    assert!(!point_on_segment(21, 20, 10, 10, 30, 30));
}

/// As peças de cada veio, pelo lugar delas na folha.
fn shaft_groups(items: &[SchematicItem]) -> Vec<Vec<usize>> {
    let mut out: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (part, shafts) in build_network_graph(items, 0).shafts {
        for shaft in std::collections::BTreeSet::from_iter(shafts) {
            out.entry(shaft).or_default().push(part);
        }
    }
    out.into_values().collect()
}

fn part(id: i32, tipo: i32, at: (i32, i32), orientation: i32) -> SchematicItem {
    let mut item = SchematicItem::new_symbol(id, tipo, at.0, at.1, "");
    item.orientation = orientation;
    item
}

/// Encaixes no mesmo ponto são um veio só; separados, são dois até uma ligação os unir.
#[test]
fn os_eixos_encostados_ou_ligados_sao_um_so() {
    let bench = part(1, 1017, (60, 60), 0);
    let touching = part(2, 1017, (60, 60), 4);
    let apart = part(3, 1017, (72, 60), 4);
    assert_eq!(shaft_groups(&[bench.clone(), touching]).len(), 1);
    let two = [bench, apart];
    assert_eq!(shaft_groups(&two).len(), 2);
    // Os encaixes da ligação ficam a 12 unidades um do outro.
    let link = part(4, 1018, (60, 60), 0);
    let linked = shaft_groups(&[two[0].clone(), two[1].clone(), link.clone()]);
    assert_eq!(linked.len(), 1);
    assert!([0, 1].iter().all(|i| linked[0].contains(i)));
    // A ordem na folha não conta.
    let first = shaft_groups(&[link, two[0].clone(), two[1].clone()]);
    assert_eq!(first.len(), 1);
}

/// Um fio elétrico por cima do encaixe não é um veio, e um veio não junta fios.
#[test]
fn um_fio_nao_toca_no_eixo() {
    let bench = part(1, 1017, (60, 60), 0);
    let wire = SchematicItem::new_wire(2, 4000, 48, 60, 90, 60);
    let graph = build_network_graph(&[bench, wire], 0);
    assert_eq!(graph.shafts.len(), 1);
    assert!(graph.shafts.contains_key(&0));
    assert!(graph.all_points.iter().all(|p| *p != (60, 60)));
}
