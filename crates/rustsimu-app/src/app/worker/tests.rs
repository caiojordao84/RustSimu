use std::sync::mpsc;

use super::*;

#[test]
fn desenha_o_ultimo_pedido_e_a_folha_inteira() {
    let (tx, rx) = mpsc::channel();
    let worker = Worker::new(move |d| {
        let _ = tx.send(d);
    });
    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
    let size = crate::sheet::sheet_size(&doc);
    let area = |zoom| Area {
        view: View {
            zoom,
            ..Default::default()
        },
        width: 200.0,
        height: 100.0,
        dpr: 1.0,
    };
    worker.request(
        Some((crate::sheet::export_sheet(&doc, Default::default()), size)),
        area(1.0),
    );
    for i in 2..=30 {
        worker.request(None, area(i as f32));
    }
    let (mut last, mut overview, mut visible) = (None, false, 0);
    while last != Some(area(30.0)) || !overview {
        match rx.recv_timeout(Duration::from_secs(20)).expect("desenho") {
            Drawn::Visible(_, a, _) => {
                visible += 1;
                last = Some(a);
            }
            Drawn::Overview(f) => overview = f.width == 2048,
        }
    }
    assert!(visible < 30, "os pedidos ultrapassados são ignorados");
}
