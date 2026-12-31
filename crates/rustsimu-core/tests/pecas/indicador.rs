//! O indicador de estado (FS591): com a simulação parada, o que um cilindro já deixa atuado
//! desenha-se atuado, com a seta; a correr, vale o estado real.

use super::ensaio::{fluid, rig, set, End, FORMATS, PART};
use crate::comum::bancada::{Bench, CONTACT_NO, LAMP};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::project::rulers;
use rustsimu_core::sim::fluids::mark_held;
use rustsimu_core::symbols::params::air::PISTON_POSITION;
use rustsimu_core::symbols::pneu::regua::{self, Marca, REGUA};

const LIMIT_SWITCH: i32 = 8012;

/// Um cilindro de 200 mm parado em `mm`, com o 1V1S1 e o 1V1S2 nas pontas, em contactos e em
/// válvulas de rolete.
fn cylinder(mm: f64) -> Bench {
    let mut b = rig("PAL2", &[("1", End::Empty), ("2", End::Empty)]);
    set(&mut b, PART, PISTON_POSITION, mm);
    let (sheet, id) = b.id_of(PART);
    let items = &mut b.doc(sheet).items;
    let item = items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links("1S1", "1S2");
    b.branch(400, (LIMIT_SWITCH, "1S1"), (LAMP, "H1"));
    b.branch(440, (LIMIT_SWITCH, "1S2"), (LAMP, "H2"));
    b
}

/// As TAGs marcadas na folha parada.
fn held(b: &mut Bench, sheet: usize) -> Vec<String> {
    mark_held(&mut b.pages);
    let doc = b.doc(sheet);
    let marked = doc.items.iter().filter(|i| doc.sim.held.contains(&i.id));
    let mut tags: Vec<String> = marked.map(|i| i.tag.clone()).collect();
    tags.sort();
    tags
}

/// Parado, mostra o que o primeiro passo da simulação vai encontrar, e volta a mostrá-lo depois de
/// guardar e reabrir.
#[test]
fn mostra_o_que_o_cilindro_deixa_atuado() {
    for (mm, tags) in [(0.0, vec!["1S1"]), (100.0, vec![]), (200.0, vec!["1S2"])] {
        let mut b = cylinder(mm);
        assert_eq!(held(&mut b, 0), tags, "a {mm} mm");
        for format in FORMATS {
            let mut b = b.reopened(format);
            let doc = b.doc(0);
            let marked = doc.items.iter().filter(|i| doc.sim.held.contains(&i.id));
            let marked: Vec<_> = marked.map(|i| i.tag.as_str()).collect();
            assert_eq!(marked, tags, "a {mm} mm, ao abrir o {format}");
            b.run_ms(300);
            for tag in ["1S1", "1S2"] {
                assert_eq!(b.active(tag), tags.contains(&tag), "{tag} a {mm} mm");
            }
        }
    }
}

/// Muda logo que o cilindro muda, e só fica o que tem a TAG de um dos sensores.
#[test]
fn segue_o_que_se_muda_na_folha() {
    let mut b = cylinder(0.0);
    assert_eq!(held(&mut b, 0), ["1S1"]);
    assert!(!mark_held(&mut b.pages), "nada mudou");
    set(&mut b, PART, PISTON_POSITION, 200.0);
    assert!(mark_held(&mut b.pages));
    assert_eq!(held(&mut b, 0), ["1S2"]);
    let (_, id) = b.id_of("1S2");
    b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap().tag = "S9".into();
    assert!(held(&mut b, 0).is_empty());
}

/// As válvulas de rolete também, menos a de rolete escamoteável, que só atua de passagem.
#[test]
fn as_valvulas_de_rolete_tambem() {
    for (class, shown) in [("PVWM3", true), ("PVWM4", true), ("PVWM5", false)] {
        let mut b = cylinder(0.0);
        let id = b.id_of("1S1").1;
        b.doc(0).items.retain(|i| i.id != id);
        fluid(&mut b, class, "1S1", (120, 400));
        assert_eq!(!held(&mut b, 0).is_empty(), shown, "{class}");
    }
}

/// Uma marca da régua a meio do curso, e um contacto noutra folha.
#[test]
fn as_marcas_da_regua_e_as_outras_folhas_contam() {
    let mut b = cylinder(100.0);
    let at = b.port(PART, "1");
    fluid(&mut b, REGUA, "régua", (at.0, at.1 - 12));
    let ruler = (b.doc(0).items.iter_mut()).find(|i| regua::e_regua(i));
    regua::poe_marcas(ruler.unwrap(), &[Marca::em("1S5", 100.0)]);
    rulers::refresh(&mut b.pages);
    let other = Bench::new(2).pages.pop().unwrap();
    b.pages.push(other);
    b.branch_on(1, 60, (CONTACT_NO, "1S5"), (LAMP, "H3"));
    assert!(held(&mut b, 0).is_empty());
    assert_eq!(held(&mut b, 1), ["1S5"]);
}

/// A seta sai na exportação da folha parada, e nunca na da simulação.
#[test]
fn a_seta_so_se_ve_parada() {
    let svg = |b: &Bench, simulation| {
        let options = ExportOptions {
            simulation,
            ..Default::default()
        };
        export_to_svg(&b.pages[0].doc, None, options)
    };
    let mut b = cylinder(100.0);
    held(&mut b, 0);
    let free = svg(&b, false);
    let mut b = cylinder(0.0);
    let running = svg(&b, true);
    held(&mut b, 0);
    let shown = svg(&b, false);
    let polygons = |text: &str| text.matches("<polygon").count();
    assert_eq!(polygons(&shown), polygons(&free) + 1);
    assert_eq!(svg(&b, true), running);
}
