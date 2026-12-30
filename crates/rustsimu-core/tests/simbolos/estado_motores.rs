//! A seta dos motores: para onde aponta e quando gira.

use crate::bancada::{new_doc, put, wire};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::{
    transform_offset_f32, ItemSimState, ProjectPage, SchematicDocument, SchematicItem,
};
use rustsimu_core::sim::{step_simulation, step_simulation_pages};
use rustsimu_core::symbols::find_symbol;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgShape};

/// Os motores com veio, sem o freio (1009).
const MOTORES: [i32; 16] = [
    1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1010, 1011, 1012, 1013, 1014, 1015, 1016,
];

/// Ângulos da cauda e da ponta da seta de giro, como se veem na folha (graus, sentido horário).
/// `None` se o desenho não tem seta.
fn arrow(item: &SchematicItem, st: &ItemSimState) -> Option<(f32, f32)> {
    let sym = find_symbol(item.tipo).unwrap();
    let svg = get_parsed_svg(&sym.svg_for_item(item, true, st, st.active).unwrap()).unwrap();
    // A ponta diz qual é a seta: roda à volta do círculo mais pequeno em que cabe.
    let heads: Vec<_> = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Polygon { points, .. } => Some(points[0]),
            _ => None,
        })
        .collect();
    assert!(heads.len() < 2, "{}: uma só seta", item.tipo);
    let head = *heads.first()?;
    let (_, (cx, cy)) = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal: false,
                ..
            } => Some((*r, (*cx, *cy))),
            _ => None,
        })
        .filter(|&(r, (cx, cy))| (head.0 - cx).hypot(head.1 - cy) < r)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let seen = |(x, y): (f32, f32)| {
        let (dx, dy) = transform_offset_f32(x - cx, y - cy, item.orientation);
        dy.atan2(dx).to_degrees()
    };
    let radius = (head.0 - cx).hypot(head.1 - cy);
    // As espiras e o termóstato também são linhas, mas não estão à volta do centro.
    let round = |points: &[(f32, f32)]| {
        (points.iter()).all(|(x, y)| ((x - cx).hypot(y - cy) - radius).abs() < 1.0)
    };
    let arcs: Vec<_> = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Polyline { points } if round(points) => Some(seen(points[0])),
            _ => None,
        })
        .collect();
    assert_eq!(arcs.len(), 1, "{}", item.tipo);
    Some((arcs[0], seen(head)))
}

/// Diferença entre dois ângulos, de -180 a 180.
fn turned(from: f32, to: f32) -> f32 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}

/// Rede trifásica (3004, peça 1) ligada a três bornes de um motor (peça 2), pela ordem dada.
fn three_phase_motor(tipo: i32, first: usize, order: [usize; 3]) -> SchematicDocument {
    let mut doc = new_doc();
    put(&mut doc, 1, 3004, 60, 20, "-X1");
    // Ao lado da rede: um fio a direito até aos bornes de baixo passaria pelos de cima.
    put(&mut doc, 2, tipo, 107, 60, "-M1");
    for (k, phase) in order.into_iter().enumerate() {
        wire(&mut doc, 10 + k as i32, (1, phase), (2, first + k));
    }
    // No Dahlander, a alta velocidade pede os bornes da baixa ligados em estrela.
    if tipo == 1003 && first == 4 {
        wire(&mut doc, 20, (2, 0), (2, 1));
        wire(&mut doc, 21, (2, 1), (2, 2));
    }
    doc
}

/// Graus que a seta andou em `steps` passos de 40 ms, com sinal.
fn degrees_in(doc: &mut SchematicDocument, steps: usize) -> f32 {
    step_simulation(doc, 40);
    let head = |doc: &SchematicDocument| arrow(&doc.items[1], &doc.sim.get(2)).unwrap().1;
    let (mut before, mut total) = (head(doc), 0.0);
    for _ in 0..steps {
        step_simulation(doc, 40);
        let now = head(doc);
        total += turned(before, now);
        before = now;
    }
    total
}

#[test]
fn a_seta_do_motor_aponta_para_onde_ele_gira_em_qualquer_posicao() {
    for tipo in MOTORES {
        for orientation in 0..8 {
            let item = find_symbol(tipo)
                .unwrap()
                .instantiate(1, 60, 60, orientation);
            for dir in [1i8, -1] {
                let at = |angle: i32| {
                    let st = ItemSimState {
                        active: true,
                        motor_dir: dir,
                        stepper_angle_tenths: angle.rem_euclid(3600),
                        ..Default::default()
                    };
                    arrow(&item, &st).expect("motor a girar")
                };
                let name = format!("{tipo}, posição {orientation}, sentido {dir}");
                let sign = f32::from(dir);
                for angle in [0, 450, 1870, 3500] {
                    let (tail, head) = at(angle);
                    // A ponta está à frente da cauda, 110° no sentido do giro.
                    assert!((turned(tail, head) * sign - 110.0).abs() < 1.0, "{name}");
                    // E a seta inteira avança para esse lado.
                    let next = at(angle + i32::from(dir) * 72);
                    assert!((turned(head, next.1) * sign - 7.2).abs() < 0.1, "{name}");
                }
            }
        }
    }
}

#[test]
fn motor_sem_giro_nao_tem_seta() {
    use rustsimu_core::model::MotorMode;
    for tipo in MOTORES {
        let sym = find_symbol(tipo).unwrap();
        let item = sym.instantiate(1, 60, 60, 0);
        let stopped = ItemSimState::default();
        let braked = ItemSimState {
            motor_mode: MotorMode::Braked,
            ..stopped
        };
        let fault = ItemSimState {
            fault: true,
            ..stopped
        };
        for st in [stopped, braked, fault] {
            assert_eq!(arrow(&item, &st), None, "{tipo}");
        }
        // Fora da simulação também não, seja qual for o estado que ficou guardado.
        let turning = ItemSimState {
            active: true,
            motor_dir: 1,
            ..stopped
        };
        let key = sym.svg_for_item(&item, false, &turning, true).unwrap();
        assert_eq!(key, sym.svg_paths().unwrap().0, "{tipo}");
    }
}

#[test]
fn trocar_duas_fases_inverte_a_seta_e_a_alta_velocidade_anda_ao_dobro() {
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1.0, "{a} em vez de {b}");
    // 25 passos de 40 ms: um segundo, meia volta.
    near(
        degrees_in(&mut three_phase_motor(1000, 0, [0, 1, 2]), 25),
        180.0,
    );
    near(
        degrees_in(&mut three_phase_motor(1000, 0, [1, 0, 2]), 25),
        -180.0,
    );
    for tipo in [1003, 1005] {
        near(
            degrees_in(&mut three_phase_motor(tipo, 0, [0, 1, 2]), 25),
            120.0,
        );
        near(
            degrees_in(&mut three_phase_motor(tipo, 4, [0, 1, 2]), 25),
            240.0,
        );
        near(
            degrees_in(&mut three_phase_motor(tipo, 4, [1, 0, 2]), 25),
            -240.0,
        );
    }
    // A exportação mostra o sentido.
    let picture = |order| {
        let mut doc = three_phase_motor(1000, 0, order);
        step_simulation(&mut doc, 40);
        let opts = ExportOptions {
            simulation: true,
            ..Default::default()
        };
        export_to_svg(&doc, Some(&[2]), opts)
    };
    assert_ne!(picture([0, 1, 2]), picture([1, 0, 2]));
}

#[test]
fn motor_alimentado_por_outra_folha_tambem_gira() {
    // Folha 1: rede e três saídas de referência. Folha 2: três entradas e o motor.
    let mut supply = new_doc();
    put(&mut supply, 1, 3004, 60, 20, "-X1");
    let mut load = new_doc();
    put(&mut load, 2, 1000, 60, 60, "-M1");
    for n in 0..3 {
        let id = 20 + n as i32;
        let tag = format!("L{}", n + 1);
        for (doc, tipo, pin) in [(&mut supply, 4013, (1, n)), (&mut load, 4014, (2, n))] {
            let i = doc.items.iter().find(|i| i.id == pin.0).unwrap();
            let (x, y) = find_symbol(i.tipo).unwrap().world_pins(i)[pin.1].2;
            // Um fio curto leva o borne ao ponto da referência.
            let far = if tipo == 4013 { y + 6 } else { y - 6 };
            doc.items
                .push(SchematicItem::new_wire(id + 10, 4000, x, y, x, far));
            let mut reference = SchematicItem::new_junction(id, x, far);
            reference.tipo = tipo;
            reference.tag = tag.clone();
            doc.items.push(reference);
        }
    }
    let mut pages = vec![
        ProjectPage::new(1, "Potência", supply),
        ProjectPage::new(2, "Motor", load),
    ];
    for _ in 0..26 {
        step_simulation_pages(&mut pages, 40);
    }
    let st = pages[1].doc.sim.get(2);
    assert_eq!(st.motor_dir, 1);
    assert!(
        (1700..=1900).contains(&st.stepper_angle_tenths),
        "{}",
        st.stepper_angle_tenths
    );
}
