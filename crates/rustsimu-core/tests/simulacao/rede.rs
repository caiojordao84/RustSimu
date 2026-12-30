//! A rede com valores: os ensaios C01 a C08, C56, C57 e C59 de `Lote-C-criterios.md`, na folha.
//!
//! Os valores esperados são os do documento, feitos à parte. A margem em contínua é de 0,1 %.

use crate::comum::bancada::{near, Bench, LAMP};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::network::BranchReading;
use rustsimu_core::model::{Potential, SchematicItem};
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::find_symbol_ref;
use rustsimu_core::text::i18n::AppLanguage;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const COIL: i32 = 9000;

/// Um circuito escrito como lista de peças e de ligações, sem desenho: cada ponto comum é uma
/// linha horizontal só dele, e cada borne desce até à sua.
pub struct Net(pub Bench);

impl Net {
    /// Cada peça: o tipo, a TAG, o valor e o ponto a que vai cada borne.
    pub fn new(parts: &[(i32, &str, &str, &[usize])]) -> Self {
        let mut b = Bench::new(1);
        for (n, &(tipo, tag, value, nets)) in parts.iter().enumerate() {
            let id = b.native(tipo, tag, (60 * n as i32 + 30, 30));
            let part = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
            if tipo == SOURCE {
                part.params.insert("volts".into(), value.into());
            } else {
                part.value = value.into();
            }
            let pins = find_symbol_ref(tipo).unwrap().world_pins(part);
            for (k, (pin, &net)) in pins.iter().zip(nets).enumerate() {
                let ((x, y), line) = (pin.2, 300 + 6 * net as i32);
                // O primeiro borne sai pela esquerda, para não atravessar a peça; os outros têm
                // cada um a sua coluna à direita, para os fios não se tocarem.
                let path = if k == 0 {
                    vec![(x, y), (x - 15, y), (x - 15, line), (0, line)]
                } else {
                    let column = 60 * (n as i32 + 1) + 2 * k as i32;
                    // Com outro borne por baixo, o fio sai por cima da peça.
                    let above = pins.iter().any(|p| p.2 .0 == x && p.2 .1 > y);
                    let level = if above {
                        24 - k as i32
                    } else {
                        150 + 6 * k as i32
                    };
                    vec![
                        (x, y),
                        (x, level),
                        (column, level),
                        (column, line),
                        (0, line),
                    ]
                };
                let doc = b.doc(0);
                for ends in path.windows(2).filter(|e| e[0] != e[1]) {
                    let id = doc.next_id();
                    let ((x1, y1), (x2, y2)) = (ends[0], ends[1]);
                    let wire = SchematicItem::new_wire(id, 4000, x1, y1, x2, y2);
                    doc.items.push(wire);
                }
            }
        }
        b.run(2);
        Self(b)
    }

    pub fn pole(&self, tag: &str) -> BranchReading {
        let (sheet, id) = self.0.id_of(tag);
        let branches = &self.0.pages[sheet].doc.sim.electric.branches;
        branches
            .get(&id)
            .unwrap_or_else(|| panic!("{tag} sem conta"))[0]
    }

    fn volts(&self, tag: &str) -> f64 {
        self.pole(tag).volts.shown()
    }

    fn amps(&self, tag: &str) -> f64 {
        self.pole(tag).amps.shown()
    }

    fn source_amps(&self, tag: &str) -> f64 {
        let (sheet, id) = self.0.id_of(tag);
        self.0.pages[sheet].doc.sim.electric.sources[&id].amps.dc
    }

    pub fn set(&mut self, tag: &str, key: &'static str, value: &str) {
        self.0.change(tag, Change::Param(key, value.into()));
        self.0.run(2);
    }

    pub fn read(&self, tag: &str) -> String {
        let all = readings(AppLanguage::PtPt, &self.0.pages[0].doc, 100);
        all.into_iter().find(|r| r.tag == tag).expect(tag).value
    }
}

/// A margem do documento para contínua.
fn dc(what: &str, value: f64, expected: f64) {
    near(what, value, expected, (expected.abs() * 1e-3).max(1e-9));
}

#[test]
fn c01_ohm_e_potencia() {
    let mut net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "1 kΩ", &[1, 0]),
    ]);
    dc("corrente", net.amps("-R1"), 0.012);
    dc("potência", net.pole("-R1").watts(), 0.144);
    dc("fonte", net.source_amps("-G1"), 0.012);
    assert_eq!(net.read("-R1"), "12 V · 12 mA · 144 mW");
    net = Net::new(&[
        (SOURCE, "-G1", "12", &[0, 1]),
        (RESISTOR, "-R1", "1 kΩ", &[1, 0]),
    ]);
    dc("invertida", net.amps("-R1"), -0.012);
    dc("potência", net.pole("-R1").watts(), 0.144);
}

#[test]
fn c02_kirchhoff_nos_ramos() {
    let net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "1k", &[1, 2]),
        (RESISTOR, "-R2", "2k", &[2, 0]),
        (RESISTOR, "-R3", "2000", &[2, 0]),
    ]);
    dc("nó A", net.volts("-R2"), 6.0);
    dc("entra", net.amps("-R1"), 0.006);
    dc("sai por R2", net.amps("-R2"), 0.003);
    dc("sai por R3", net.amps("-R3"), 0.003);
    let left = net.amps("-R1") - net.amps("-R2") - net.amps("-R3");
    near("nó", left, 0.0, 1e-12);
    let loop_volts = 12.0 - net.volts("-R1") - net.volts("-R2");
    near("malha", loop_volts, 0.0, 1e-9);
    // O que a fonte dá é o que as resistências gastam.
    let spent: f64 = ["-R1", "-R2", "-R3"]
        .map(|r| net.pole(r).watts())
        .iter()
        .sum();
    near("energia", 12.0 * net.source_amps("-G1"), spent, 1e-9);
}

#[test]
fn c03_serie_e_paralelo() {
    let series = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "100", &[1, 2]),
        (RESISTOR, "-R2", "300", &[2, 0]),
    ]);
    dc("série", series.source_amps("-G1"), 0.030);
    dc("R1", series.volts("-R1"), 3.0);
    dc("R2", series.volts("-R2"), 9.0);
    let parallel = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "100", &[1, 0]),
        (RESISTOR, "-R2", "300", &[1, 0]),
    ]);
    dc("paralelo", parallel.source_amps("-G1"), 0.160);
}

#[test]
fn c04_ponte_de_wheatstone() {
    let bridge = |last: &str| {
        let net = Net::new(&[
            (SOURCE, "-G1", "10", &[1, 0]),
            (RESISTOR, "-R1", "1k", &[1, 2]),
            (RESISTOR, "-R2", "1k", &[2, 0]),
            (RESISTOR, "-R3", "1k", &[1, 3]),
            (RESISTOR, "-R4", last, &[3, 0]),
        ]);
        net.volts("-R2") - net.volts("-R4")
    };
    near("equilíbrio", bridge("1k"), 0.0, 1e-9);
    dc("desequilíbrio", bridge("1,1 kΩ"), -0.238_095);
}

#[test]
fn c05_thevenin_e_norton() {
    let divider = |load: &[(i32, &str, &str, &[usize])]| {
        let mut parts: Vec<(i32, &str, &str, &[usize])> = vec![
            (SOURCE, "-G1", "12", &[1, 0]),
            (RESISTOR, "-R1", "2k", &[1, 2]),
            (RESISTOR, "-R2", "1k", &[2, 0]),
        ];
        parts.extend(load);
        Net::new(&parts)
    };
    dc("em vazio", divider(&[]).volts("-R2"), 4.0);
    let loaded = divider(&[(RESISTOR, "-RL", "1k", &[2, 0])]);
    dc("com carga", loaded.volts("-RL"), 2.4);
    let shorted = divider(&[(RESISTOR, "-RL", "0.001", &[2, 0])]);
    dc("Norton", shorted.amps("-RL"), 0.006);
    let same = Net::new(&[
        (SOURCE, "-G1", "4", &[1, 0]),
        (RESISTOR, "-R1", "666.666667", &[1, 2]),
        (RESISTOR, "-RL", "1k", &[2, 0]),
    ]);
    dc("equivalente", same.volts("-RL"), 2.4);
}

#[test]
fn c06_fonte_real() {
    let net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-Ri", "2", &[1, 2]),
        (RESISTOR, "-RL", "4", &[2, 0]),
    ]);
    dc("corrente", net.amps("-RL"), 2.0);
    dc("bornes", net.volts("-RL"), 8.0);
    dc("carga", net.pole("-RL").watts(), 16.0);
    dc("interna", net.pole("-Ri").watts(), 8.0);
}

/// O potenciómetro ainda não é uma peça: são as duas partes dele, uma de cada lado do cursor.
#[test]
fn c08_divisor_do_potenciometro() {
    let mut net = Net::new(&[
        (SOURCE, "-G1", "10", &[1, 0]),
        (RESISTOR, "-R1", "7.5k", &[1, 2]),
        (RESISTOR, "-R2", "2.5k", &[2, 0]),
        (RESISTOR, "-RL", "2.5k", &[2, 0]),
    ]);
    dc("com carga", net.volts("-RL"), 1.428_57);
    net.0.change("-RL", Change::Fault("open", true));
    net.0.run(2);
    dc("em vazio", net.volts("-R2"), 2.5);
}

#[test]
fn c56_ilhas_sem_referencia() {
    let net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "1k", &[1, 0]),
        (SOURCE, "-G2", "5", &[3, 2]),
        (RESISTOR, "-R2", "1k", &[3, 2]),
        // A sonda, entre as duas ilhas.
        (RESISTOR, "-RP", "100M", &[1, 3]),
    ]);
    dc("primeira", net.amps("-R1"), 0.012);
    dc("segunda", net.amps("-R2"), 0.005);
    near("pela sonda", net.amps("-RP"), 0.0, 1e-12);
    let apart = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "1k", &[1, 0]),
        (SOURCE, "-G2", "5", &[3, 2]),
        (RESISTOR, "-R2", "1k", &[3, 2]),
    ]);
    let doc = &apart.0.pages[0].doc;
    let node = |tag: &str| {
        let graph = rustsimu_core::sim::graph::build_network_graph(&doc.items, 0);
        let at = doc.items.iter().position(|i| i.tag == tag).unwrap();
        graph.item_pin_nodes[&at][0]
    };
    let between = doc.sim.electric.between(node("-R1"), node("-R2"));
    assert_eq!(between, None, "entre ilhas não se sabe");
}

#[test]
fn c57_conflito_de_fontes() {
    let mut net = Net::new(&[
        (SOURCE, "-G1", "5", &[1, 0]),
        (SOURCE, "-G2", "12", &[1, 0]),
        (RESISTOR, "-R1", "1k", &[1, 0]),
    ]);
    let ids = ["-G1", "-G2"].map(|t| net.0.id_of(t).1);
    let conflicts = &net.0.pages[0].doc.sim.electric.conflicts;
    assert_eq!(conflicts, &[(ids[0], ids[1])]);
    assert_eq!(net.read("-G1"), "Tensões diferentes no mesmo ponto: -G2");
    net.0.doc(0).items.retain(|i| i.id != ids[1]);
    net.0.run(2);
    assert!(net.0.pages[0].doc.sim.electric.conflicts.is_empty());
    dc("depois", net.amps("-R1"), 0.005);
}

#[test]
fn c59_propriedades_reais() {
    let mut net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (RESISTOR, "-R1", "1 kΩ", &[1, 0]),
    ]);
    dc("antes", net.amps("-R1"), 0.012);
    net.set("-R1", "ohms", "2000");
    for format in ["toml", "json", "qet"] {
        for ms in [10, 50, 100] {
            let mut copy = net.0.reopened(format);
            copy.tick_ms = ms;
            copy.run(2);
            let copy = Net(copy);
            dc(format, copy.amps("-R1"), 0.006);
            let item = copy.0.pages[0].doc.items.iter().find(|i| i.tag == "-R1");
            assert_eq!(item.unwrap().value, "2 kΩ", "{format}");
        }
    }
}

#[test]
fn fontes_em_serie_somam_e_opostas_descontam() {
    let net = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (3019, "-GB1", "12V", &[2, 1]),
        (RESISTOR, "-R1", "1k", &[2, 0]),
    ]);
    dc("24 V", net.amps("-R1"), 0.024);
    let opposed = Net::new(&[
        (SOURCE, "-G1", "12", &[1, 0]),
        (SOURCE, "-G2", "5", &[1, 2]),
        (RESISTOR, "-R1", "1k", &[2, 0]),
    ]);
    dc("7 V", opposed.amps("-R1"), 0.007);
}

#[test]
fn a_tensao_decide_se_a_carga_trabalha() {
    // Uma lâmpada de 24 V e 6 W tem 96 Ω.
    for (ohms, lit) in [("1", true), ("96", true), ("1 MΩ", false)] {
        let net = Net::new(&[
            (SOURCE, "-G1", "24", &[1, 0]),
            (RESISTOR, "-R1", ohms, &[1, 2]),
            (LAMP, "-H1", "24 V", &[2, 0]),
        ]);
        assert_eq!(net.0.active("-H1"), lit, "{ohms}");
    }
    for (volts, lit, pulled) in [("1", false, false), ("10", true, false), ("24", true, true)] {
        let net = Net::new(&[
            (SOURCE, "-G1", volts, &[1, 0]),
            (LAMP, "-H1", "24 V", &[1, 0]),
            (COIL, "-K1", "24 V", &[1, 0]),
        ]);
        assert_eq!(net.0.active("-H1"), lit, "lâmpada a {volts} V");
        assert_eq!(net.0.active("-K1"), pulled, "bobina a {volts} V");
    }
}

/// Uma resistência não é um fio: entre o positivo e o negativo não há curto-circuito.
#[test]
fn uma_resistencia_entre_os_polos_nao_e_um_curto() {
    let net = Net::new(&[
        (3010, "-G1", "", &[1, 0]),
        (RESISTOR, "-R1", "100", &[1, 0]),
        (LAMP, "-H1", "", &[1, 0]),
    ]);
    dc("corrente", net.amps("-R1"), 0.24);
    assert!(net.0.active("-H1"));
    let sim = &net.0.pages[0].doc.sim;
    let short =
        |i: &&SchematicItem| i.is_wire() && sim.get(i.id).potential == Potential::ShortCircuit;
    assert_eq!(net.0.pages[0].doc.items.iter().filter(short).count(), 0);
}

/// A corrente é a mesma nas duas, e a tensão reparte-se: acendem as duas, mais fracas.
#[test]
fn cargas_em_serie_repartem_a_tensao() {
    let lamps = Net::new(&[
        (SOURCE, "-G1", "24", &[1, 0]),
        (LAMP, "-H1", "24 V", &[1, 2]),
        (LAMP, "-H2", "24 V", &[2, 0]),
    ]);
    for tag in ["-H1", "-H2"] {
        dc(tag, lamps.volts(tag), 12.0);
        assert!(lamps.0.active(tag), "{tag}");
    }
    // 96 Ω e 192 Ω: a bobina fica com 16 V, e só atrai com 16,8.
    let coil = Net::new(&[
        (SOURCE, "-G1", "24", &[1, 0]),
        (LAMP, "-H1", "24 V", &[1, 2]),
        (COIL, "-K1", "24 V", &[2, 0]),
    ]);
    dc("bobina", coil.volts("-K1"), 16.0);
    assert!(coil.0.active("-H1") && !coil.0.active("-K1"));
}
