use super::*;
use rustsimu_core::editing::properties::apply;
use rustsimu_core::library::libraries;
use rustsimu_core::model::parts_list::PartsList;
use rustsimu_core::symbols;

static NONE: std::sync::LazyLock<Libraries> = std::sync::LazyLock::new(Default::default);
const LANG: AppLanguage = AppLanguage::Pt;

fn examples() -> Vec<Editor> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Projetos/");
    let files = [
        "Prensa Eletro-hidráulica.json",
        "Ciclo Eletropneumático.json",
        "Partida Direta.json",
    ];
    files
        .iter()
        .map(|file| {
            let path = std::path::Path::new(dir).join(file);
            let p = rustsimu_core::files::io::load_project(&path).unwrap();
            Editor::new(p.pages, 0, p.parts)
        })
        .collect()
}

/// Escolher uma opção deixa-a escolhida; só os passos (velocidade, traço, tempo,
/// pressão e vazão) não ficam.
#[test]
fn cada_opcao_fica_escolhida() {
    let mut checked = 0;
    for mut e in examples() {
        for page in 0..e.pages.len() {
            e.show_page(page);
            let mut wires = 0;
            for item in e.doc().items.clone() {
                // Os fios mostram todos as mesmas linhas: bastam alguns.
                wires += usize::from(item.is_conductor());
                if item.is_conductor() && wires > 5 {
                    continue;
                }
                for (i, row) in rows(LANG, &e, &NONE, &item).into_iter().enumerate() {
                    let mut was = false;
                    let tries: Vec<(usize, Change)> = match row {
                        Row::Choices { choices, .. } => {
                            let all = choices.into_iter().enumerate();
                            all.map(|(n, c)| (n, c.change)).collect()
                        }
                        Row::Check { change, on, .. } => {
                            was = on;
                            vec![(0, change)]
                        }
                        _ => continue,
                    };
                    for (n, change) in tries {
                        if matches!(
                            change,
                            Change::ActuatorSpeed(..)
                                | Change::StrokeAdjust(_)
                                | Change::ArcSweepDegrees(_)
                                | Change::TimerAdjust(_)
                                | Change::TimerOffAdjust(_)
                                | Change::PressureAdjust(_)
                                | Change::FlowAdjust(_)
                                | Change::TextSizeAdjust(_)
                        ) {
                            continue;
                        }
                        // Um fio são vários troços: muda-se na folha.
                        let on_sheet = match &change {
                            Change::Wire(c) => e.edit(|doc| {
                                numbering::change(&mut doc.items, &[item.id], c);
                            }),
                            _ => false,
                        };
                        let mut after = item.clone();
                        apply(&mut after, change.clone());
                        let on = match rows(LANG, &e, &NONE, &after).get(i) {
                            Some(Row::Choices { choices, .. }) => choices[n].on,
                            Some(Row::Check { on, .. }) => *on != was,
                            _ => false,
                        };
                        if on_sheet {
                            e.undo();
                        }
                        assert!(on, "tipo {} «{}»: {change:?}", item.tipo, item.tag);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 500, "só experimentou {checked} opções");
}

/// Os ajustes declarados aparecem sozinhos, com as falhas contrárias a excluírem-se.
#[test]
fn o_botao_mostra_os_seus_ajustes_e_falhas() {
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    e.edit(|doc| {
        rustsimu_core::editing::place_native(doc, 8000, (60, 60), 0, false);
    });
    let mut item = e.doc().items[0].clone();
    let checks = |item: &SchematicItem| -> Vec<(String, bool, Change)> {
        let shown = rows(LANG, &e, &NONE, item);
        let at = |t: &str| (shown.iter()).position(|r| *r == Row::Heading(t.into()));
        let (settings, faults) = (at("Ajustes").unwrap(), at("Falhas").unwrap());
        assert!(settings < faults);
        let checks = shown[settings..].iter().filter_map(|r| match r {
            Row::Check { label, on, change } => Some((label.clone(), *on, change.clone())),
            _ => None,
        });
        checks.take(3).collect()
    };
    let on = |item: &SchematicItem| checks(item).iter().map(|c| c.1).collect::<Vec<_>>();
    assert_eq!(checks(&item)[1].0, "Curto-circuito entre os bornes");
    assert_eq!(on(&item), [false, false, false]);
    for (row, expected) in [
        (0, [true, false, false]),
        (1, [true, true, false]),
        (2, [true, false, true]),
        (2, [true, false, false]),
        (0, [false, false, false]),
    ] {
        let change = checks(&item)[row].2.clone();
        apply(&mut item, change);
        assert_eq!(on(&item), expected, "linha {row}");
    }
}

#[test]
fn o_painel_de_um_cabo_mostra_o_cabo_inteiro() {
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    e.edit(|doc| {
        for x in [60, 66] {
            rustsimu_core::editing::draw_wire(doc, 4000, (x, 30), (x, 150), true);
        }
        for y in [60, 90] {
            let shape = rustsimu_core::editing::Shape::Cable;
            rustsimu_core::editing::place_shape(doc, LANG, shape, (51, y), (75, y));
        }
    });
    let ids: Vec<i32> = (e.doc().items.iter().filter(|i| i.is_cable()))
        .map(|i| i.id)
        .collect();
    let change = |e: &mut Editor, input: Input, text: &str| {
        let change = change_for(input, e.item(ids[1]).unwrap(), text.into());
        let Some(Change::Cable(change)) = change else {
            panic!("{input:?}: {change:?}");
        };
        e.change_cable(ids[1], &change, None);
    };
    change(&mut e, Input::CableName, "-W1");
    change(&mut e, Input::CableKind, "LiYY 2x1");
    change(&mut e, Input::CableLength, "3,5");
    assert_eq!(
        change_for(Input::CableLength, e.item(ids[1]).unwrap(), "3m?".into()),
        None
    );
    // O outro traço do cabo mostra o mesmo.
    let shown = rows(LANG, &e, &NONE, e.item(ids[0]).unwrap());
    let value = |input: Input| {
        let mut fields = shown.iter().filter_map(|r| match r {
            Row::Text(f) if f.input == input => Some(f.value.clone()),
            _ => None,
        });
        fields.next_back().unwrap()
    };
    assert_eq!(value(Input::CableKind), "LiYY 2x1");
    assert_eq!(value(Input::CableLength), "3,5");
    assert!(shown.contains(&Row::Note("Condutores: 1, 2".into())));
    let has_parts = |r: &Row| matches!(r, Row::Heading(t) if t == "Lista de peças");
    assert!(shown.iter().any(has_parts));
    let on = shown.iter().find_map(|r| match r {
        Row::Choices { choices, .. } => choices.iter().find(|c| c.on),
        _ => None,
    });
    assert_eq!(on.unwrap().text, "Números");
}

#[test]
fn o_painel_de_um_fio_vale_para_o_fio_todo() {
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    e.edit(|doc| {
        for (a, b) in [((30, 30), (90, 90)), ((150, 30), (150, 90))] {
            rustsimu_core::editing::draw_wire(doc, 4000, a, b, true);
        }
    });
    let ids: Vec<i32> = e.doc().items.iter().map(|i| i.id).collect();
    assert_eq!(ids.len(), 3);
    let shown = |e: &Editor, id: i32| rows(LANG, e, &NONE, e.item(id).unwrap());
    let sections = |rows: &[Row]| {
        let chips = rows.iter().find_map(|r| match r {
            Row::Choices { choices, .. } => Some(choices.clone()),
            _ => None,
        });
        let on = chips.unwrap().into_iter().filter(|c| c.on);
        on.map(|c| c.text).collect::<Vec<_>>()
    };
    e.select_many(ids.iter().copied(), false);
    let note = LANG.format(
        "O número e o comprimento são só deste fio; o resto muda nos {} selecionados.",
        &[&2],
    );
    assert!(shown(&e, ids[0]).contains(&Row::Note(note)));
    let chosen = e.wires_with(ids[0]);
    assert_eq!(chosen.len(), 3);
    e.edit(|doc| {
        let section = WireChange::Section("2.5".into());
        numbering::change(&mut doc.items, &chosen, &section);
    });
    for id in &ids {
        assert_eq!(sections(&shown(&e, *id)), ["2,5"]);
    }
    // Fora da seleção, só o próprio fio.
    e.select(Some(ids[2]));
    assert_eq!(e.wires_with(ids[0]), [ids[0]]);
    assert_eq!(
        change_for(Input::WireLength, e.item(ids[0]).unwrap(), "3,".into()),
        Some(Change::Wire(WireChange::Length(Some(300))))
    );
    assert_eq!(
        change_for(Input::WireLength, e.item(ids[0]).unwrap(), "x".into()),
        None
    );
}

#[test]
fn o_motor_mostra_o_que_esta_no_desenho() {
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    e.edit(|doc| {
        let motor = SchematicItem::new_symbol(1, 1000, 30, 30, "-M1");
        doc.items.push(motor);
    });
    let item = e.item(1).unwrap().clone();
    let rows = rows(LANG, &e, &NONE, &item);
    let has = |input| {
        rows.iter()
            .any(|r| matches!(r, Row::Text(f) if f.input == input))
    };
    for input in [Input::Tag, Input::Function, Input::Value, Input::Pin(0)] {
        assert!(has(input), "falta {input:?}: {rows:#?}");
    }
    assert!(
        rows.iter().any(|r| matches!(r, Row::Pair(..))),
        "marca e preço"
    );
    assert!(place(&e, &item).starts_with("#1 · 1."));
}

/// Um contacto sem bobina propõe as que há, também as das outras folhas.
#[test]
fn um_contacto_solto_propoe_as_bobinas_que_ha() {
    use rustsimu_core::model::{ProjectPage, SchematicDocument};
    let sheet = |parts: &[(i32, i32, &str)]| {
        let mut doc = SchematicDocument::default();
        for &(id, tipo, tag) in parts {
            let item = SchematicItem::new_symbol(id, tipo, 60, 60 * id, tag);
            doc.items.push(item);
        }
        ProjectPage::new(1, "Folha", doc)
    };
    let pages = vec![
        sheet(&[(1, 7000, "-KM9"), (2, 9000, "-KM10"), (3, 9000, "-KM2")]),
        sheet(&[(1, 9000, "-KM1"), (2, 9003, "-Y1"), (3, 7000, "-KM2")]),
    ];
    let e = Editor::new(pages, 0, PartsList::default());
    let offered = |item: &SchematicItem| -> Option<Vec<String>> {
        rows(LANG, &e, &NONE, item)
            .into_iter()
            .find_map(|r| match r {
                Row::Choices { label, choices } if label == tr(LANG, "Vincular a:") => {
                    Some(choices.into_iter().map(|c| c.text).collect())
                }
                _ => None,
            })
    };
    let loose = &e.pages[0].doc.items[0];
    let tags = ["-KM1", "-KM2", "-KM10"].map(String::from);
    assert_eq!(offered(loose), Some(tags.to_vec()));
    // Vinculado a uma bobina da outra folha; uma bobina não se vincula a nada.
    assert_eq!(offered(&e.pages[1].doc.items[2]), None);
    assert_eq!(offered(&e.pages[0].doc.items[1]), None);
}

#[test]
fn as_ligacoes_levam_a_pecas_que_existem() {
    let mut found = 0;
    for mut e in examples() {
        for page in 0..e.pages.len() {
            e.show_page(page);
            for item in &e.doc().items {
                for row in links(LANG, &e, item) {
                    if let Row::Link { page, id, .. } = row {
                        assert!(e.pages[page].doc.items.iter().any(|i| i.id == id));
                        found += 1;
                    }
                }
            }
        }
    }
    assert!(found > 50);
}

#[test]
fn uma_peca_escolhe_entre_o_nosso_desenho_e_os_das_bibliotecas() {
    let dir = std::env::temp_dir().join(format!("rustsimu-escolha-{}", std::process::id()));
    let mut own = Libraries::open(dir.clone());
    let key = own.create("Escolha").unwrap();
    let coil = symbols::find_symbol_ref(9000).unwrap();
    let coil = rustsimu_core::model::symbol::Symbol::from_ours(coil, LANG).unwrap();
    let id = own.put(&key, None, coil.clone()).unwrap();
    let mut doc = rustsimu_core::model::SchematicDocument::default();
    let at = (60, 60);
    let coil_id = rustsimu_core::editing::place_native(&mut doc, 9000, at, 0, false).unwrap();
    let e = Editor::new(
        vec![rustsimu_core::model::ProjectPage::new(1, "Um", doc)],
        0,
        Default::default(),
    );
    let shown = |own: &Libraries, item: &SchematicItem| {
        let rows = rows(LANG, &e, own, item).into_iter();
        let label = LANG.tr("Símbolo");
        let mut found = rows.filter_map(|r| match r {
            Row::Choices { label: l, choices } if l == label => Some(choices),
            _ => None,
        });
        found
            .next()
            .map(|c| c.iter().map(|c| c.on).collect::<Vec<_>>())
    };
    let mut doc = e.doc().clone();
    assert_eq!(shown(&own, &doc.items[0]), Some(vec![true, false]));
    assert_eq!(shown(&NONE, &doc.items[0]), None);
    let to = libraries::known(&format!("{key}/{id}"));
    assert!(libraries::redraw(&mut doc, coil_id, to));
    assert_eq!(shown(&own, &doc.items[0]), Some(vec![false, true]));
    // Noutro computador, sem a biblioteca, continua a ser o que o projeto traz.
    assert_eq!(shown(&NONE, &doc.items[0]), Some(vec![false, true]));
    // Mudou na biblioteca: nenhum é o da peça, até se tocar nele.
    let changed = rustsimu_core::model::symbol::Symbol {
        name: "Outro".into(),
        ..coil
    };
    own.put(&key, Some(&id), changed).unwrap();
    assert_eq!(shown(&own, &doc.items[0]), Some(vec![false, false]));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Uma reguladora só tem a pressão para escolher; a vazão máxima é da fonte.
#[test]
fn uma_reguladora_nao_e_uma_fonte() {
    let e = examples().remove(0);
    for (class, supply) in [
        ("PPE1", true),
        ("PRV", false),
        ("PVP1", false),
        ("PPE2", false),
    ] {
        let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
        item.symbol_id = Some(class.into());
        let all = rows(LANG, &e, &NONE, &item);
        let has = |input: Input| {
            all.iter()
                .any(|r| matches!(r, Row::Text(field) if field.input == input))
        };
        let shown = (has(Input::Pressure), has(Input::Flow));
        assert_eq!(shown, (true, supply), "{class}");
    }
}

/// Uma resistência mostra as faixas do valor dela, e escolher uma cor muda o valor.
#[test]
fn as_faixas_de_uma_resistencia_mudam_o_valor() {
    let e = examples().remove(0);
    let mut item = SchematicItem::new_symbol(1, 1050, 0, 0, "-R1");
    item.value = "4,7 kΩ".into();
    let bands = |item: &SchematicItem| {
        let all = rows(LANG, &e, &NONE, item).into_iter();
        let mut found = all.filter_map(|r| match r {
            Row::Bands(bands) => Some(bands),
            _ => None,
        });
        found.next().expect("as faixas")
    };
    let colours = |item: &SchematicItem| {
        let of = |b: &Band| b.choices.iter().find(|c| c.on).map(|c| c.text.clone());
        bands(item).iter().map(of).collect::<Vec<_>>()
    };
    let named = |names: &[&'static str]| -> Vec<_> {
        (names.iter())
            .map(|&n| Some(LANG.tr(n).to_string()))
            .collect()
    };
    let start = named(&["Amarelo", "Violeta", "Vermelho", "Dourado"]);
    assert_eq!(colours(&item), start);
    let orange = LANG.tr("Laranja");
    let third = bands(&item).swap_remove(2);
    let choice = third.choices.into_iter().find(|c| c.text == orange);
    rustsimu_core::editing::properties::apply(&mut item, choice.unwrap().change);
    assert_eq!(
        rustsimu_core::symbols::params::number(&item, "ohms"),
        Some(47e3)
    );
    // Um valor de três algarismos não cabe em quatro faixas: vê-se o mais próximo, e um aviso.
    item.value = "4720".into();
    assert_eq!(colours(&item), start);
    let notes = rows(LANG, &e, &NONE, &item).into_iter();
    assert!(notes.into_iter().any(|r| matches!(r, Row::Note(_))));
}
