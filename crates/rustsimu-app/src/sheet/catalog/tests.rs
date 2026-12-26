use super::*;

#[test]
fn so_o_grupo_aberto_mostra_as_pecas() {
    let lang = AppLanguage::default();
    for domain in 0..3 {
        let mut c = Catalog {
            domain,
            ..Default::default()
        };
        let closed = c.rows(lang);
        assert!(closed.len() > 2);
        assert!(closed.iter().all(|r| matches!(r, Row::Group { .. })));
        let Row::Group { name, count, .. } = closed[1].clone() else {
            unreachable!()
        };
        c.open = Some(name);
        assert_eq!(c.rows(lang).len(), closed.len() + count);
    }
}

#[test]
fn procurar_encontra_pecas_e_diz_quando_nao_ha() {
    let lang = AppLanguage::default();
    let mut c = Catalog {
        query: "motor".into(),
        ..Default::default()
    };
    let rows = c.rows(lang);
    assert!(matches!(rows[0], Row::Part { .. }));
    c.query = "zzzzzz".into();
    assert!(matches!(c.rows(lang)[..], [Row::Note(_)]));
}

#[test]
fn os_artigos_do_utilizador_aparecem_primeiro() {
    let lang = AppLanguage::default();
    let mut own = articles::Catalog::default();
    for (reference, part) in [("LC1D09", "t9000"), ("Calha 40x60", ""), ("4G1,5", "cabo")] {
        own.add(articles::Article {
            reference: reference.into(),
            part: part.into(),
            ..Default::default()
        });
    }
    let mut c = Catalog::default();
    let plain = c.rows(lang).len();
    let rows = c.rows_with(lang, &own, &Libraries::default());
    // A calha não se desenha: não está na biblioteca.
    assert!(matches!(
        &rows[0],
        Row::Group {
            count: 2,
            open: false,
            ..
        }
    ));
    assert_eq!(rows.len(), plain + 1);
    let Row::Group { name, .. } = rows[0].clone() else {
        unreachable!()
    };
    c.open = Some(name);
    assert_eq!(
        c.rows_with(lang, &own, &Libraries::default()).len(),
        plain + 3
    );
    c.query = "lc1".into();
    let rows = c.rows_with(lang, &own, &Libraries::default());
    assert!(
        matches!(&rows[..], [Row::Article { name, .. }] if name == "LC1D09"),
        "{rows:?}"
    );
    // No separador da pneumática não há contactores.
    c.domain = 1;
    assert!(matches!(
        c.rows_with(lang, &own, &Libraries::default())[..],
        [Row::Note(_)]
    ));
}

#[test]
fn cada_biblioteca_do_utilizador_e_um_grupo() {
    let lang = AppLanguage::default();
    let dir = std::env::temp_dir().join(format!("rustsimu-grupos-{}", std::process::id()));
    let mut libraries = Libraries::open(dir.clone());
    // Duas com o mesmo nome continuam a ser duas.
    let keys = ["Fábrica", "Fábrica"].map(|name| libraries.create(name).unwrap());
    for key in &keys {
        let def = rustsimu_core::symbols::find_symbol_ref(9000).unwrap();
        let coil = Symbol::from_ours(def, lang).unwrap();
        libraries.put(key, None, coil).unwrap();
    }
    let none = articles::Catalog::default();
    let mut c = Catalog::default();
    let plain = c.rows(lang).len();
    let rows = c.rows_with(lang, &none, &libraries);
    assert_eq!(rows.len(), plain + 2);
    let Row::Library { group, name, .. } = rows[1].clone() else {
        unreachable!()
    };
    assert_eq!(name, "Fábrica");
    c.open = Some(group);
    let rows = c.rows_with(lang, &none, &libraries);
    assert_eq!(rows.len(), plain + 3);
    let Row::Part { part, .. } = &rows[2] else {
        panic!("{:?}", rows[2]);
    };
    assert!(c.icon(part, true).size().width > 0);
    c.query = "fábrica".into();
    let rows = c.rows_with(lang, &none, &libraries);
    assert_eq!(rows.len(), 2, "{rows:?}");
    c.domain = 1;
    let rows = c.rows_with(lang, &none, &libraries);
    assert!(matches!(rows[..], [Row::Note(_)]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn os_blocos_prontos_estao_no_separador_deles_e_na_procura() {
    let lang = AppLanguage::default();
    let all = crate::windows::circuits::Bench::default().entries(lang);
    let names = |c: &Catalog| -> Vec<String> {
        let rows = c.with_circuits(c.rows(lang), lang, all.clone());
        let circuits = rows.iter().filter_map(|r| match r {
            Row::Circuit { entry, .. } => Some(entry.name().to_string()),
            _ => None,
        });
        circuits.collect()
    };
    let mut c = Catalog::default();
    assert!(names(&c).is_empty());
    c.open = Some("Blocos prontos".into());
    let electric = names(&c);
    assert!(electric.contains(&"Partida direta".to_string()));
    c.domain = 1;
    let air = names(&c);
    c.domain = 2;
    let oil = names(&c);
    assert_eq!(electric.len() + air.len() + oil.len(), all.len());
    assert_eq!(oil, ["Cilindro hidráulico com válvula 4/3"]);

    // A procurar ficam depois das peças e antes de "Mais símbolos".
    c.domain = 0;
    c.query = "motor".into();
    let rows = c.with_circuits(c.rows(lang), lang, all.clone());
    let circuit = |r: &Row| matches!(r, Row::Circuit { note, .. } if note == "bloco");
    let at = rows.iter().position(circuit).unwrap();
    assert!(at > 0 && matches!(rows[at - 1], Row::Part { .. }));
    let more = rows.iter().position(|r| matches!(r, Row::Note(_)));
    assert!(more.is_none_or(|more| more > at));
    c.query = "estrela-tri".into();
    assert!(names(&c).contains(&"Partida estrela-triângulo".to_string()));
}

/// Como no computador: as peças do FluidSIM com comando elétrico têm uma nota à direita.
#[test]
fn nota_das_pecas_com_comando_eletrico() {
    let lang = AppLanguage::default();
    let notes = |c: &Catalog| -> Vec<String> {
        c.rows(lang)
            .into_iter()
            .filter_map(|r| match r {
                Row::Part { note, .. } if !note.is_empty() => Some(note),
                _ => None,
            })
            .collect()
    };
    let mut c = Catalog {
        domain: 1,
        ..Default::default()
    };
    let groups: Vec<String> = c
        .rows(lang)
        .into_iter()
        .filter_map(|r| match r {
            Row::Group { name, .. } => Some(name),
            _ => None,
        })
        .collect();
    let electric = groups.into_iter().any(|g| {
        c.open = Some(g);
        notes(&c).iter().any(|n| n == "elétrica")
    });
    assert!(electric);
}

#[test]
fn as_pecas_tem_desenho() {
    let mut c = Catalog::default();
    for part in [LibraryPart::Native(9000), LibraryPart::Fluid("PAL2".into())] {
        for dark in [true, false] {
            assert!(c.icon(&part, dark).size().width > 0, "{part:?}");
        }
    }
}
