//! Mede quanto custa cada imagem da folha: `cargo run --release -p rustsimu-app
//! --example tempo_de_desenho -- [projeto.json]`.

use rustsimu_app::sheet::{export_sheet, sheet_size, SheetRenderer, View};
use std::time::Instant;

fn main() {
    let doc = match std::env::args_os().nth(1) {
        Some(p) => {
            let proj = rustsimu_core::files::io::load_project(p.as_ref()).expect("projeto");
            proj.pages.into_iter().next().expect("folha").doc
        }
        None => rustsimu_core::files::starter::build_dol_starter_preset(),
    };
    let (w, h, dpr) = (744.0, 1237.0, 2.0);
    let mut doc = doc;
    let (sw, sh) = sheet_size(&doc);
    let view = View::fit(sw, sh, w, h);
    const N: u32 = 20;
    let time = |f: &mut dyn FnMut()| {
        let t = Instant::now();
        (0..N).for_each(|_| f());
        t.elapsed() / N
    };
    let step = time(&mut || rustsimu_core::sim::step_simulation(&mut doc, 40));
    let export = time(&mut || {
        drop(export_sheet(
            &doc,
            rustsimu_app::sheet::Look {
                simulation: true,
                dark: false,
                plain_wires: false,
                ..Default::default()
            },
        ))
    });
    let svg = export_sheet(
        &doc,
        rustsimu_app::sheet::Look {
            simulation: true,
            dark: false,
            plain_wires: false,
            ..Default::default()
        },
    );
    let (mut one, mut many) = (SheetRenderer::with_threads(1), SheetRenderer::new());
    one.set_svg(&svg);
    let parse = time(&mut || many.set_svg(&svg));
    let draw = |r: &SheetRenderer| time(&mut || drop(r.render(view, w, h, dpr)));
    println!(
        "{} peças: simular {step:?}, exportar {export:?} | noutra thread: interpretar {parse:?}, \
         desenhar {:?} com um núcleo, {:?} com vários",
        doc.items.len(),
        draw(&one),
        draw(&many)
    );
}
