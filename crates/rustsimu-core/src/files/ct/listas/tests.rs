use super::*;

/// A folha com duas bobinas e uma lista no canto pedido, em píxeis do adaptador.
fn com_lista(junta: bool, em_mundo: (i32, i32)) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    for (id, tag, x) in [(1, "K1", 60), (2, "K2", 90)] {
        let mut bobina = SchematicItem::new_symbol(id, 9000, x, 60, tag);
        bobina.tag = tag.into();
        doc.items.push(bobina);
    }
    let px = |v: i32| (0..).find(|&p| px_adaptador_para_world(p) >= v).unwrap();
    let lista = ListaEsquema {
        id: 7,
        x: px(em_mundo.0),
        y: px(em_mundo.1),
        junta,
    };
    super::junta(&mut doc, &[lista]);
    doc
}

fn tabela(doc: &SchematicDocument) -> (&SchematicItem, Vec<&str>) {
    let item = doc.items.iter().find(|i| i.is_parts_table()).unwrap();
    let desenho = doc.tables.get(item.id).unwrap();
    let textos = desenho.labels.iter().map(|l| l.text.as_str());
    (item, textos.filter(|t| t.starts_with('K')).collect())
}

#[test]
fn a_lista_junta_ou_separa_como_no_ficheiro() {
    assert_eq!(tabela(&com_lista(true, (150, 60))).1, ["K1, K2"]);
    assert_eq!(tabela(&com_lista(false, (150, 60))).1, ["K1", "K2"]);
}

/// Num sítio livre fica onde estava; por cima das bobinas, desce para baixo delas.
#[test]
fn a_lista_nao_tapa_o_circuito() {
    let doc = com_lista(true, (150, 60));
    let livre = tabela(&doc).0;
    assert!((livre.x1 - 150).abs() <= 3 && (livre.y1 - 60).abs() <= 3);
    let doc = com_lista(true, (60, 60));
    let (item, _) = tabela(&doc);
    assert!((item.x1 - 60).abs() <= 3, "{}", item.x1);
    // As bobinas acabam em y = 72.
    assert!(item.y1 >= 72, "{}", item.y1);
}
