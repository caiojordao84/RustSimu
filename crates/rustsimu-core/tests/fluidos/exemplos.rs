//! Os exemplos com ar e com óleo fazem o ciclo completo e não perdem nada ao gravar.

use crate::bancada::{example, Bench};
use crate::comum::Pasta;
use rustsimu_core::files::io;

#[test]
fn exemplo_eletropneumatico_faz_o_ciclo_completo() {
    let mut b = example("../../Projetos/Ciclo Eletropneumático.json");
    b.run(3);
    assert_eq!(b.stroke("-A1"), 0);
    assert!(b.active("-S1"), "o fim de curso de recuado está premido");

    b.switch("-S0", true);
    b.run(1);
    b.switch("-S0", false);
    b.run_until("avançar", 50, |b| b.stroke("-A1") > 970);
    b.run_until("recuar sozinho", 50, |b| b.stroke("-A1") == 0);
    b.run(20);
    assert_eq!(b.stroke("-A1"), 0, "ciclo único: fica parado em casa");

    b.switch("-S3", true);
    for _ in 0..3 {
        b.run_until("avançar em contínuo", 50, |b| b.stroke("-A1") > 970);
        // Cada curso demora cerca de um segundo, para se conseguir seguir com a vista.
        b.run(5);
        assert!(b.stroke("-A1") > 200, "recuou depressa demais");
        b.run_until("recuar em contínuo", 50, |b| b.stroke("-A1") < 30);
        b.run(5);
        assert!(b.stroke("-A1") < 800, "avançou depressa demais");
    }
}

#[test]
fn projeto_de_teste_dos_cilindros_move_e_pinta_as_camaras() {
    use rustsimu_core::symbols::pneu::cilindro::camaras;
    let mut b = example("tests/fixtures/projetos/Teste Cilindros Pneumáticos.toml");
    let zones = |b: &Bench, tag: &str| {
        let doc = &b.pages[0].doc;
        let item = doc.items.iter().find(|i| i.tag == tag).unwrap();
        camaras(item, &doc.sim)
    };
    b.run(5);
    for tag in ["1A1", "2A1", "3A1"] {
        assert_eq!(b.stroke(tag), 0, "{tag} começa recuado");
    }
    let rest = zones(&b, "2A1");
    assert_eq!(rest.len(), 3, "avanço, e retorno dos dois lados da haste");
    assert_ne!(rest[0].cor, rest[1].cor, "uma escapa e a outra tem pressão");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, true);
    }
    b.run_until("avançar", 50, |b| b.stroke("2A1") == 1000);
    assert!(b.stroke("3A1") < 500, "o avanço regulado é mais lento");
    b.run_until("avançar devagar", 200, |b| b.stroke("3A1") == 1000);
    assert_eq!(b.stroke("1A1"), 1000);
    let out = zones(&b, "2A1");
    assert_eq!(out[0].cor, rest[1].cor, "a pressão passou para o avanço");
    assert!(out[0].area[2] > rest[0].area[2], "a câmara cresceu");
    assert_eq!(zones(&b, "1A1").len(), 1, "a mola não tem ar");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, false);
    }
    for tag in ["1A1", "2A1", "3A1"] {
        b.run_until("recuar", 50, |b| b.stroke(tag) == 0);
    }
}

#[test]
fn exemplo_eletro_hidraulico_faz_o_ciclo_completo() {
    let mut b = example("../../Projetos/Prensa Eletro-hidráulica.json");
    b.switch("-Q1", true);
    b.switch("-S2", true);
    b.run(10);
    assert_eq!(b.stroke("-A1"), 0, "sem bomba a prensa não anda");
    b.switch("-S2", false);

    b.switch("-S1", true);
    b.run(2);
    b.switch("-S1", false);
    b.run(2);
    assert!(b.active("-M1"), "o motor auto-alimenta-se");
    assert!(b.active("-P1"), "a bomba roda com o motor da outra folha");
    assert_eq!(b.stroke("-A1"), 0, "ao centro o óleo volta ao tanque");

    b.switch("-S2", true);
    b.run(1);
    b.switch("-S2", false);
    b.run_until("avançar até ao fim", 100, |b| b.stroke("-A1") > 990);
    b.run_until("pressostato inverter", 20, |b| b.active("-Y2"));
    assert!(!b.active("-Y1"));
    b.run_until("recuar até ao fim de curso", 60, |b| b.active("-S3"));
    b.run(10);
    assert!(!b.active("-Y2") && !b.active("-Y1"), "volta ao centro");
    assert!(b.active("-M1"), "a bomba continua a rodar em vazio");
}

#[test]
fn exemplos_sobrevivem_a_gravar_em_todos_os_formatos_nativos() {
    let dir = Pasta::nova();
    for name in [
        "Ciclo Eletropneumático.json",
        "Prensa Eletro-hidráulica.json",
    ] {
        let pages = example(&format!("../../Projetos/{name}")).pages;
        for ext in ["json", "toml", "qet"] {
            let path = dir.join(format!("copia.{ext}"));
            io::save_project(&path, &pages, 0).unwrap();
            let back = io::load_project(&path).unwrap().pages;
            assert_eq!(back.len(), pages.len(), "{name} em {ext}");
            for (old, new) in pages.iter().zip(&back) {
                for item in &old.doc.items {
                    if item.is_wire() || item.is_junction() {
                        continue;
                    }
                    let same = new
                        .doc
                        .items
                        .iter()
                        .find(|i| i.tag == item.tag && (i.x1, i.y1) == (item.x1, item.y1))
                        .unwrap_or_else(|| panic!("{} perdida em {ext}", item.tag));
                    assert_eq!(same.fluid_links(), item.fluid_links(), "{ext}");
                    assert_eq!(same.value, item.value, "{} em {ext}", item.tag);
                    assert_eq!(same.symbol_id, item.symbol_id, "{} em {ext}", item.tag);
                }
            }
        }
    }
}

#[test]
fn exportar_para_cad_avisa_das_pecas_de_oleo() {
    let b = example("../../Projetos/Prensa Eletro-hidráulica.json");
    let report = rustsimu_core::files::conversion::for_cad_export_in(
        Default::default(),
        &b.pages[0].doc,
        2,
        false,
    );
    for tag in ["-A1", "-V1", "-P1", "-T1"] {
        assert!(
            report
                .dropped
                .iter()
                .any(|l| l.starts_with(&format!("{tag}:"))),
            "{tag} em {:?}",
            report.dropped
        );
    }
    assert_eq!(report.notes.len(), 1, "{report:?}");
}
