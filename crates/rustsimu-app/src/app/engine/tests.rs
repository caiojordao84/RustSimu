//! A simulação noutra thread dá o mesmo que na vez da interface.

use std::path::Path;

use rustsimu_core::files::io;

use super::*;

const TICK: u64 = 40;

fn pages(name: &str) -> Vec<ProjectPage> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Projetos")
        .join(name);
    let mut pages = io::load_project(&path).expect(name).pages;
    sim::step_project(&mut pages, 0, true, 0);
    pages
}

fn ask(engine: &mut Engine, pages: &[ProjectPage], steps: u32) {
    let job = Job {
        pages: None,
        active: 0,
        all: true,
        dt_ms: TICK,
        steps,
    };
    engine.begin(job, pages, || Box::new(|| {}));
    assert!(engine.is_busy());
}

fn same(a: &[ProjectPage], b: &[ProjectPage], when: &str) {
    for (a, b) in a.iter().zip(b) {
        assert!(a.doc.sim == b.doc.sim, "{when}: {}", a.name);
    }
}

#[test]
fn noutra_thread_a_simulacao_e_a_mesma() {
    for name in [
        "Estrela triângulo com inversão de rotação automático.toml",
        "Ciclo Eletropneumático.json",
        "Central de Óleo com Acumulador.toml",
    ] {
        let (mut here, mut there) = (pages(name), pages(name));
        let mut engine = Engine::default();
        let buttons: Vec<i32> = (here[0].doc.items.iter())
            .filter(|i| sim::is_item_momentary(i))
            .map(|i| i.id)
            .collect();
        for turn in 0..60 {
            let steps = 1 + turn % 2;
            for _ in 0..steps {
                sim::step_project(&mut here, 0, true, TICK);
            }
            ask(&mut engine, &there, steps);
            assert!(engine.finish(&mut there, true));
            // A meio, um comando: as folhas mudam deste lado e a thread tem de as receber de novo.
            if turn % 10 == 5 {
                for pages in [&mut here, &mut there] {
                    for id in &buttons {
                        sim::press_component_on_sim(&mut pages[0].doc, *id);
                    }
                }
                engine.fresh = false;
            }
            same(&here, &there, &format!("{name}, vez {turn}"));
        }
    }
}

#[test]
fn um_passo_pedido_nunca_se_perde() {
    let mut pages = pages("Ciclo Pneumático.toml");
    let before = pages[0].doc.sim.sim_tick_count;
    let mut engine = Engine::default();
    ask(&mut engine, &pages, 2);
    assert!(engine.finish(&mut pages, true));
    assert!(!engine.is_busy());
    assert!(
        !engine.finish(&mut pages, true),
        "só há um resultado por pedido"
    );
    assert_eq!(pages[0].doc.sim.sim_tick_count, before + 2);
}

#[test]
fn so_um_projeto_pesado_muda_de_thread() {
    let mut engine = Engine::default();
    engine.took(HEAVY / 2);
    assert!(!engine.heavy);
    engine.took(HEAVY * 2);
    assert!(engine.heavy);
    engine.took(HEAVY / 2);
    assert!(engine.heavy, "não anda para trás e para a frente");
    engine.took(LIGHT / 2);
    assert!(!engine.heavy);
}

/// Sem outra thread, um passo mais lento do que o ritmo deixa sempre tempo para desenhar, e não se dão
/// dois de seguida para recuperar.
#[test]
fn um_passo_lento_na_vez_da_interface_deixa_desenhar() {
    let tick = Duration::from_millis(TICK);
    let mut engine = Engine::default();
    engine.took_here(tick / 4, tick);
    assert!(!engine.is_breathing());
    assert_eq!(engine.here(2), 2);
    engine.took_here(tick * 3, tick);
    assert!(engine.is_breathing());
    assert_eq!(engine.here(2), 1);
    std::thread::sleep(BREATH);
    assert!(!engine.is_breathing());
    // Quando volta a acompanhar, volta também a recuperar.
    engine.took_here(tick / 4, tick);
    assert_eq!(engine.here(2), 2);
}

/// Um passo que leva mais de metade do ritmo dá-se sozinho e espera pela imagem dele, mas não para
/// sempre: com a página escondida não vem nenhuma.
#[test]
fn um_passo_demorado_espera_pela_imagem() {
    let tick = Duration::from_millis(TICK);
    let mut engine = Engine::default();
    engine.took_here(tick / 4, tick);
    assert!(!engine.is_unseen() && !engine.seen());
    assert_eq!(engine.most(), 2);
    engine.took_here(tick * 3 / 4, tick);
    assert!(engine.is_unseen());
    assert_eq!(engine.most(), 1);
    assert!(engine.seen(), "a primeira imagem");
    assert!(!engine.is_unseen() && !engine.seen());
    engine.took_here(tick * 3 / 4, tick);
    std::thread::sleep(UNSEEN);
    assert!(!engine.is_unseen());
}
