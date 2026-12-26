//! A válvula que se monta por opções: vias, posições e acionamentos.

use crate::bancada::{Bench, SOLENOID, SWITCH};
use crate::comum::Pasta;
use fluidos::contrato::{EstadoCarretel, ParVias, Valvula};
use fluidos::motor::{valvula_3_2_nc, valvula_5_2, valvula_5_3, Centro53};
use fluidos::oleo::{valvula_4_2, valvula_4_3, Centro43};
use rustsimu_core::files::io;
use rustsimu_core::sim::is_item_manual;
use rustsimu_core::symbols::pneu::valvula::{ConfigValvula, Eletro, Lado, Manual};
use rustsimu_core::symbols::pneu::{hidraulica as h, svg_v1_classe};

fn cylinder_ports(class: &str) -> Vec<String> {
    svg_v1_classe(class, false)
        .unwrap()
        .1
        .into_iter()
        .map(|p| p.nome)
        .collect()
}

#[test]
fn valvula_configuravel_5_2_comanda_o_cilindro_pelo_solenoide() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.valve(
        &ConfigValvula::predefinida_5_2(),
        "1V1",
        (120, 102),
        ["", ""],
    );
    b.part("PAL2", "1A1", (126, 12));
    let cyl = cylinder_ports("PAL2");
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.tube(("1V1", "4"), ("1A1", &cyl[0]), false);
    b.tube(("1V1", "2"), ("1A1", &cyl[1]), false);
    b.branch(300, (SWITCH, "S1"), (SOLENOID, "1Y1"));
    b.run(20);
    let rest = b.stroke("1A1");
    assert!(!b.active("1V1"));
    b.switch("S1", true);
    b.run(30);
    assert!(b.active("1V1"));
    assert_eq!(b.stroke("1A1"), 1000 - rest, "o solenoide comuta a válvula");
    b.switch("S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), rest, "a mola devolve-a");
}

#[test]
fn valvula_configuravel_manual_com_mola_e_um_botao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo = Lado {
        manual: Some(Manual::Botao),
        ..Lado::default()
    };
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.valve(&cfg, "1S1", (120, 102), ["", ""]);
    b.part("PAL1", "1A1", (126, 12));
    b.tube(("F1", "1"), ("1S1", "1"), false);
    b.tube(("1S1", "2"), ("1A1", &cylinder_ports("PAL1")[0]), false);
    let item = b.pages[0]
        .doc
        .items
        .iter()
        .find(|i| i.tag == "1S1")
        .unwrap();
    assert!(is_item_manual(item));
    assert!(rustsimu_core::sim::rules::is_item_momentary(item));
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("1S1", true);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 1000);
    b.switch("1S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 0);
}

/// Uma 3/2 corrediça: sem mola, fica onde a mão a deixa e volta com a mão.
#[test]
fn valvula_so_de_mao_vai_e_volta_com_a_mao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    let manual = Lado {
        manual: Some(Manual::Alavanca),
        ..Lado::default()
    };
    (cfg.esquerdo, cfg.direito) = (manual.clone(), manual);
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.valve(&cfg, "1S1", (120, 102), ["", ""]);
    b.part("PAL1", "1A1", (126, 12));
    b.tube(("F1", "1"), ("1S1", "1"), false);
    b.tube(("1S1", "2"), ("1A1", &cylinder_ports("PAL1")[0]), false);
    for (ligada, curso) in [(false, 0), (true, 1000), (false, 0)] {
        b.switch("1S1", ligada);
        b.run(30);
        assert_eq!(b.stroke("1A1"), curso, "ligada: {ligada}");
    }
}

#[test]
fn valvula_configuravel_pilotada_por_pressao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo = Lado {
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    b.valve(&cfg, "1V1", (180, 102), ["", ""]);
    b.part("PAL1", "1A1", (186, 12));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.tube(("S1", "2"), ("1V1", "12"), false);
    b.tube(("1V1", "2"), ("1A1", &cylinder_ports("PAL1")[0]), false);
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("S1", true);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 1000, "o piloto 12 comuta a válvula");
    b.switch("S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 0);
}

#[test]
fn servopilotada_nao_comuta_sem_alimentacao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo.pilotada = true;
    let mut b = Bench::new(1);
    b.valve(&cfg, "1V1", (120, 102), ["", ""]);
    b.branch(300, (SWITCH, "S1"), (SOLENOID, "1Y1"));
    b.switch("S1", true);
    b.run(5);
    assert!(
        !b.active("1V1"),
        "sem ar na via 1 o servo não empurra o carretel"
    );
    b.part("PPE1", "F1", (0, 300));
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.run(5);
    assert!(b.active("1V1"));
}

#[test]
fn valvula_configuravel_de_oleo_4_3_para_ao_centro() {
    let mut b = Bench::new(1);
    b.part(h::RESERVATORIO, "T1", (0, 200));
    b.part(h::RESERVATORIO, "T2", (90, 203));
    b.part(h::RESERVATORIO, "T3", (150, 209));
    b.part(h::BOMBA, "P1", (0, 150));
    b.part(h::LIMITADORA, "V9", (90, 153));
    b.valve(
        &ConfigValvula::predefinida_4_3(),
        "1V1",
        (60, 84),
        ["YA", "YB"],
    );
    b.part(h::CILINDRO_DUPLO, "1A1", (63, 12));
    b.tube(("P1", "S"), ("T1", "T"), true);
    b.tube(("V9", "T"), ("T2", "T"), true);
    b.tube(("1V1", "T"), ("T3", "T"), true);
    b.tube(("P1", "P"), ("V9", "P"), true);
    b.tube(("P1", "P"), ("1V1", "P"), true);
    b.tube(("1V1", "A"), ("1A1", "A"), true);
    b.tube(("1V1", "B"), ("1A1", "B"), true);
    b.branch(300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch(340, (SWITCH, "SB"), (SOLENOID, "YB"));
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("SA", true);
    b.run(8);
    b.switch("SA", false);
    b.run(2);
    let middle = b.stroke("1A1");
    assert!(middle > 0 && middle < 1000, "curso {middle}");
    b.run(20);
    assert_eq!(b.stroke("1A1"), middle, "o centro fechado segura a carga");
    assert!(b.pages[0].doc.sim.mixed_fluid_wires.is_empty());
}

/// As válvulas de sempre como predefinições: a tabela de vias é a mesma em cada posição.
#[test]
fn predefinicoes_tem_as_tabelas_das_valvulas_antigas() {
    fn pares(v: &Valvula) -> Vec<(String, String)> {
        let mut p: Vec<(String, String)> = v
            .pares_ligados()
            .iter()
            .map(|ParVias { a, b }| {
                let (a, b) = (a.clone(), b.clone());
                if a <= b {
                    (a, b)
                } else {
                    (b, a)
                }
            })
            .collect();
        p.sort();
        p
    }
    let estados = [
        EstadoCarretel::Repouso,
        EstadoCarretel::Acionado,
        EstadoCarretel::Centro,
    ];
    type Antiga = Box<dyn Fn(EstadoCarretel) -> Valvula>;
    let casos: Vec<(&str, ConfigValvula, Antiga)> = vec![
        (
            "3/2 (PVWM1, PVWE1)",
            ConfigValvula::predefinida_3_2(),
            Box::new(|e| valvula_3_2_nc(e, Vec::new())),
        ),
        (
            "5/2 (PVWE4, PVWM8)",
            ConfigValvula::predefinida_5_2(),
            Box::new(|e| valvula_5_2(e, Vec::new())),
        ),
        (
            "5/3 centro fechado (PVWE5)",
            ConfigValvula::predefinida_5_3(),
            Box::new(|e| valvula_5_3(e, Centro53::Fechado)),
        ),
        (
            "5/3 centro em escape (PVWE5E)",
            {
                let mut c = ConfigValvula::predefinida_5_3();
                c.casas[1] = vec![(2, 3), (4, 5)];
                c
            },
            Box::new(|e| valvula_5_3(e, Centro53::Escape)),
        ),
        (
            "5/3 centro sob pressão (PVWE5P)",
            {
                let mut c = ConfigValvula::predefinida_5_3();
                c.casas[1] = vec![(1, 2), (1, 4)];
                c
            },
            Box::new(|e| valvula_5_3(e, Centro53::Pressao)),
        ),
        (
            "4/2 (HV42E, HV42M)",
            ConfigValvula::predefinida_4_2(),
            Box::new(valvula_4_2),
        ),
        (
            "4/3 centro fechado (HV43F)",
            ConfigValvula::predefinida_4_3(),
            Box::new(|e| valvula_4_3(e, Centro43::Fechado)),
        ),
        (
            "4/3 em circulação (HV43C)",
            {
                let mut c = ConfigValvula::predefinida_4_3();
                c.casas[1] = vec![(1, 3)];
                c
            },
            Box::new(|e| valvula_4_3(e, Centro43::Circulacao)),
        ),
    ];
    for (nome, cfg, antiga) in casos {
        for e in estados {
            let old = antiga(e);
            if old.estado != e || (e == EstadoCarretel::Centro && !old.tem_centro()) {
                continue;
            }
            let new = Valvula::nova(e, cfg.tabela(), Vec::new());
            assert_eq!(pares(&new), pares(&old), "{nome} em {e:?}");
        }
        // Em repouso, a predefinição desenha-se e simula na mesma posição que a antiga.
        let rest = if cfg.casas.len() == 3 {
            EstadoCarretel::Centro
        } else {
            EstadoCarretel::Repouso
        };
        assert_eq!(cfg.estado_da_posicao(cfg.inicial), rest, "{nome}");
    }
}

#[test]
fn valvula_configuravel_sobrevive_a_gravar_em_todos_os_formatos_nativos() {
    let mut cfg = ConfigValvula::predefinida_5_3();
    cfg.esquerdo.manual = Some(Manual::Alavanca);
    cfg.descricao = Some("Válvula do avanço; lenta".into());
    let mut b = Bench::new(1);
    b.valve(&cfg, "1V1", (120, 102), ["Y1", "Y2"]);
    let dir = Pasta::nova();
    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("valvula.{ext}"));
        io::save_project(&path, &b.pages, 0).unwrap();
        let back = io::load_project(&path).unwrap().pages;
        let item = back[0]
            .doc
            .items
            .iter()
            .find(|i| i.tag == "1V1")
            .unwrap_or_else(|| panic!("válvula perdida em {ext}"));
        let read = ConfigValvula::de_codigo(item.symbol_id_or_slug().unwrap())
            .unwrap_or_else(|| panic!("configuração perdida em {ext}"));
        assert_eq!(read, cfg, "{ext}");
        assert_eq!(item.fluid_links(), ["Y1", "Y2"], "{ext}");
    }
}
