#[test]
fn cores_dos_condutores_pelo_campo_e_num_ficheiro() {
    let mut colors = WireColors::default();
    assert!(!colors.set_hex(Conductor::L1, "#12"), "por acabar não muda");
    assert!(!colors.set_hex(Conductor::L1, "#12345G"));
    assert_eq!(colors.l1, DEFAULT_WIRE_COLORS.l1);
    assert!(colors.set_hex(Conductor::L1, " 123abc "));
    assert_eq!(colors.l1, 0x123ABC);
    colors.swap_pe_stripe();
    assert_eq!(
        (colors.pe, colors.pe_stripe),
        (DEFAULT_WIRE_COLORS.pe_stripe, DEFAULT_WIRE_COLORS.pe)
    );
    let text = colors.to_text();
    assert!(text.contains("L1=#123ABC\n"), "{text}");
    assert_eq!(WireColors::from_text(&text), colors);
    assert_eq!(WireColors::from_text("N=xyz\nlixo"), WireColors::default());
}

use super::*;

#[test]
fn espessura_do_fio_ou_do_projeto() {
    assert_eq!(base_width(4, 0), 1.8);
    assert_eq!(base_width(1, 0), 1.0);
    assert_eq!(base_width(1, 4), 2.6);
    assert_eq!(base_width(9, -1), 1.8);
    assert!(WIRE_THICKNESSES.iter().any(|(l, _)| *l == 4));
}

#[test]
fn contraste_e_contorno() {
    let (white, dark) = (0xFFFFFF, 0x121417);
    // L2 preto: lê-se no claro, precisa de contorno no escuro.
    assert!(halo_for(0x262B31, white).is_none());
    assert!(halo_for(0x262B31, dark).is_some());
    // Um fio branco no tema claro ganha contorno escuro.
    assert!(luminance(halo_for(white, white).unwrap()) < 0.1);
}

#[test]
fn contactos_e_bornes_deixam_passar() {
    let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        pass_through_pairs(&l(&["1", "3", "5", "2", "4", "6"])),
        vec![(0, 3), (1, 4), (2, 5)]
    );
    assert_eq!(pass_through_pairs(&l(&["13", "14"])), vec![(0, 1)]);
    assert_eq!(pass_through_pairs(&l(&["A1", "A2"])), vec![]);
    assert_eq!(pass_through_pairs(&l(&["L1", "T1"])), vec![(0, 1)]);
    assert_eq!(pass_through_pairs(&l(&["2", "3"])), vec![]);
    assert_eq!(pass_through_pairs(&l(&["PE", "PE"])), vec![(0, 1)]);
    assert_eq!(
        pass_through_pairs(&l(&["1", "2", "3", "1", "2", "3"])),
        vec![(0, 3), (1, 4), (2, 5)]
    );
}

#[test]
fn hex_de_cores() {
    assert_eq!(parse_hex("#8b5a2b"), Some(0x8B5A2B));
    assert_eq!(parse_hex("fff"), Some(0xFFFFFF));
    assert_eq!(parse_hex("12"), None);
    assert_eq!(hex(0x2B95D6), "#2B95D6");
}

#[test]
fn caminho_a_noventa_graus() {
    assert_eq!(orthogonal_route((0, 0), (30, 0)), vec![((0, 0), (30, 0))]);
    assert_eq!(
        orthogonal_route((0, 0), (30, 9)),
        vec![((0, 0), (30, 0)), ((30, 0), (30, 9))]
    );
    assert_eq!(
        orthogonal_route((0, 0), (6, 30)),
        vec![((0, 0), (0, 30)), ((0, 30), (6, 30))]
    );
    assert!(orthogonal_route((3, 3), (3, 3)).is_empty());
}

#[test]
fn endireita_fios_diagonais() {
    let mut doc = crate::model::SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_wire(1, 4000, 0, 0, 30, 12));
    doc.items[0].tag = "7".into();
    assert_eq!(straighten(&mut doc), 1);
    assert_eq!(doc.items.len(), 2);
    for w in &doc.items {
        assert!(w.x1 == w.x2 || w.y1 == w.y2);
    }
    assert_eq!((doc.items[0].x2, doc.items[0].y2), (30, 0));
    assert_eq!((doc.items[1].x1, doc.items[1].y1), (30, 0));
    assert_eq!((doc.items[1].x2, doc.items[1].y2), (30, 12));
    assert!(doc.items.iter().all(|w| w.tag == "7"), "é o mesmo fio");
    assert_eq!(straighten(&mut doc), 0);
}

#[test]
fn canto_nao_cai_noutro_fio() {
    // O canto habitual (30, 0) cai no meio de um fio vertical que passa ali:
    // escolhe-se o outro, (0, 12).
    let mut doc = crate::model::SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_wire(1, 4000, 0, 0, 30, 12));
    doc.items
        .push(SchematicItem::new_wire(2, 4000, 30, -30, 30, 6));
    straighten(&mut doc);
    assert_eq!((doc.items[0].x2, doc.items[0].y2), (0, 12));
}

/// Peças em `(tipo, TAG, x, y)`, para lhes ligar fios à mão.
fn sheet(parts: &[(i32, &str, i32, i32)]) -> (Vec<SchematicItem>, Vec<Vec<(i32, i32)>>) {
    let items: Vec<SchematicItem> = (parts.iter().enumerate())
        .map(|(k, &(tipo, tag, x, y))| {
            let sym = crate::symbols::find_symbol_ref(tipo).unwrap();
            let mut item = sym.instantiate(k as i32 + 1, x, y, 0);
            item.tag = tag.into();
            item
        })
        .collect();
    let pins = items.iter().map(crate::sim::graph::item_pin_points);
    let pins = pins.collect();
    (items, pins)
}

fn join(items: &mut Vec<SchematicItem>, a: (i32, i32), b: (i32, i32)) -> i32 {
    let id = items.len() as i32 + 100;
    items.push(SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1));
    id
}

const SUPPLY_3F: i32 = 3004;
const CONTACTOR: i32 = 2001;
const CONTACT: i32 = 7000;
const PHASES: [Conductor; 3] = [Conductor::L1, Conductor::L2, Conductor::L3];

#[test]
fn o_ponto_de_estrela_nao_apaga_as_fases() {
    let (mut items, pins) = sheet(&[(SUPPLY_3F, "", 0, 0), (CONTACTOR, "-KY", 0, 60)]);
    let fed: Vec<i32> = (0..3)
        .map(|k| join(&mut items, pins[0][k], pins[1][k]))
        .collect();
    let star = [
        join(&mut items, pins[1][3], pins[1][4]),
        join(&mut items, pins[1][4], pins[1][5]),
    ];
    let roles = compute_roles(&items);
    for (wire, phase) in fed.iter().zip(PHASES) {
        assert_eq!(roles.get(wire), Some(&phase));
    }
    assert!(star.iter().all(|w| !roles.contains_key(w)));
}

#[test]
fn os_polos_desenhados_em_separado_tambem_fazem_estrela() {
    let poles = [0, 1, 2].map(|k| (CONTACT, "-KY", 60 * k, 60));
    let (mut items, pins) = sheet(&[&[(SUPPLY_3F, "", 0, 0)], &poles[..]].concat());
    for k in 0..3 {
        join(&mut items, pins[0][k], pins[k + 1][0]);
    }
    let star = [
        join(&mut items, pins[1][1], pins[2][1]),
        join(&mut items, pins[2][1], pins[3][1]),
    ];
    let roles = compute_roles(&items);
    assert!(star.iter().all(|w| !roles.contains_key(w)));
}

#[test]
fn na_inversao_o_motor_fica_com_as_cores_do_primeiro_contactor() {
    // O segundo contactor troca a L1 com a L3 à entrada, e foi desenhado primeiro.
    let (mut items, pins) = sheet(&[
        (SUPPLY_3F, "", 0, 0),
        (CONTACTOR, "-KM10", 90, 60),
        (CONTACTOR, "-KM2", 0, 60),
    ]);
    for k in 0..3 {
        join(&mut items, pins[0][k], pins[2][k]);
        join(&mut items, pins[0][k], pins[1][2 - k]);
    }
    let out: Vec<i32> = (0..3)
        .map(|k| {
            let ((x, y), far) = (pins[2][3 + k], pins[1][3 + k]);
            let low = y + 30 + 6 * k as i32;
            join(&mut items, (x, y), (x, low));
            join(&mut items, (x, low), (far.0, low));
            join(&mut items, (far.0, low), far)
        })
        .collect();
    let roles = compute_roles(&items);
    for (wire, phase) in out.iter().zip(PHASES) {
        assert_eq!(roles.get(wire), Some(&phase));
    }
}

#[test]
fn um_curto_ou_dois_sinais_diferentes_ficam_sem_cor() {
    // L1 e L2 unidas por um fio: nenhuma das duas segue; a L3 sim.
    let (mut items, pins) = sheet(&[(SUPPLY_3F, "", 0, 0), (CONTACTOR, "-KM1", 0, 60)]);
    join(&mut items, pins[0][0], pins[0][1]);
    let fed: Vec<i32> = (0..3)
        .map(|k| join(&mut items, pins[0][k], pins[1][k]))
        .collect();
    let roles = compute_roles(&items);
    let found: Vec<_> = fed.iter().map(|w| roles.get(w).copied()).collect();
    assert_eq!(found, [None, None, Some(Conductor::L3)]);

    // Um fio que tanto recebe a fase como o neutro, por contactos diferentes.
    let supply = (3000..=3015)
        .filter(|t| is_supply(*t))
        .find(|t| {
            let (items, _) = sheet(&[(*t, "", 0, 0)]);
            let sym = crate::symbols::find_symbol_ref(*t).unwrap();
            let names: Vec<String> = sym.world_pins(&items[0]).into_iter().map(|p| p.1).collect();
            let lines: Vec<_> = names
                .iter()
                .map(|n| Conductor::from_supply_pin(n))
                .collect();
            lines == [Some(Conductor::L1), Some(Conductor::N)]
        })
        .unwrap();
    let (mut items, pins) = sheet(&[
        (supply, "", 0, 0),
        (CONTACT, "-S1", 0, 60),
        (CONTACT, "-S2", 60, 60),
    ]);
    let live = join(&mut items, pins[0][0], pins[1][0]);
    let neutral = join(&mut items, pins[0][1], pins[2][0]);
    let shared = join(&mut items, pins[1][1], pins[2][1]);
    let roles = compute_roles(&items);
    assert_eq!(roles.get(&live), Some(&Conductor::L1));
    assert_eq!(roles.get(&neutral), Some(&Conductor::N));
    assert_eq!(roles.get(&shared), None);
}

#[test]
fn as_fontes_novas_dao_cor_aos_fios() {
    // Cada fase à parte, o alternador, a fonte contínua, a bateria e a fonte trifásica.
    use Conductor::{DcNeg, DcPos, L1, L2, L3, PE};
    let supplies: [(i32, &[Conductor]); 7] = [
        (3027, &[L1]),
        (3028, &[L2]),
        (3029, &[L3]),
        (3025, &[L1, L2, L3]),
        (3021, &[DcPos, DcNeg]),
        (3019, &[DcPos, DcNeg]),
        (3018, &[L1, L2, L3, PE, DcPos, DcNeg]),
    ];
    for (tipo, lines) in supplies {
        for (k, line) in lines.iter().enumerate() {
            let (mut items, pins) = sheet(&[(tipo, "", 0, 0), (CONTACT, "-S1", 90, 90)]);
            let wire = join(&mut items, pins[0][k], pins[1][0]);
            let found = compute_roles(&items).get(&wire).copied();
            assert_eq!(found, Some(*line), "{tipo}, borne {k}");
        }
    }
}

#[test]
fn a_linha_nao_atravessa_um_transformador() {
    // Com o neutro num lado do primário, o outro lado não fica neutro.
    let (mut items, pins) = sheet(&[
        (3001, "", 0, 0),
        (TRANSFORMER, "-T1", 30, 60),
        (CONTACT, "-S1", 90, 0),
    ]);
    let neutral = join(&mut items, pins[0][0], pins[1][1]);
    let other = join(&mut items, pins[1][0], pins[2][1]);
    let roles = compute_roles(&items);
    assert_eq!(roles.get(&neutral), Some(&Conductor::N));
    assert_eq!(roles.get(&other), None);
}
