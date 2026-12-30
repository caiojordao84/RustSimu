//! A prova dos motores de contínua e universais, da bancada e da ligação de eixos (FS344 a FS350,
//! FS417 e FS584).
//!
//! Uma máquina tem de cumprir a placa dela: à tensão e com o binário nominais, a rotação e a
//! corrente da placa; sem carga, a rotação em vazio. O resto sai de contas feitas aqui.

use super::contas::root;
use super::ensaio::set;
use super::passivos::{close, everywhere, text};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::measures::machines::{absorbed_watts, shaft_torque, speed_rpm};
use rustsimu_core::symbols::params::{of, Kind};
use std::f64::consts::TAU;

const BATTERY: i32 = 3021;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const MAGNET: i32 = 1006;
const SEPARATE: i32 = 1007;
const UNIVERSAL: i32 = 1013;
const UNIVERSAL_SEPARATE: i32 = 1014;
const SERIES: i32 = 1015;
const SHUNT: i32 = 1016;
const TEST_BENCH: i32 = 1017;
const LINK: i32 = 1018;

/// Onde o motor fica na folha.
const AT: (i32, i32) = (132, 90);

pub(super) fn pick(b: &mut Bench, tag: &str, key: &'static str, option: &str) {
    b.change(tag, Change::Param(key, option.to_string()));
}

/// Um fio de um borne a outro, pela altura `y`.
fn lead(b: &mut Bench, from: (&str, &str), to: (&str, &str), y: i32) {
    super::ensaio::lead(b, from, to, y);
}

/// Onde está o encaixe do eixo de um motor em `AT`.
fn shaft_of(tipo: i32) -> (i32, i32) {
    let down = if matches!(tipo, UNIVERSAL | SERIES | SHUNT) {
        12
    } else {
        9
    };
    (AT.0 - 6, AT.1 + down)
}

/// Um motor ligado a uma fonte de contínua ou, num universal, à rede, sem nada no eixo.
pub(super) fn motor(tipo: i32, volts: f64, ac: bool) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, "-M1", AT);
    let (plus, minus) = if ac {
        b.native(PHASE, "-L1", (60, 60));
        b.native(NEUTRAL, "-N1", (84, 60));
        set(&mut b, "-L1", "rms", volts);
        (("-L1", "L1"), ("-N1", "N"))
    } else {
        b.native(BATTERY, "-G1", (60, 60));
        set(&mut b, "-G1", "volts", volts);
        (("-G1", "+"), ("-G1", "-"))
    };
    match tipo {
        MAGNET | SERIES | SHUNT => {
            lead(&mut b, plus, ("-M1", "+"), 78);
            lead(&mut b, minus, ("-M1", "-"), 81);
        }
        UNIVERSAL => {
            lead(&mut b, plus, ("-M1", "1"), 78);
            lead(&mut b, minus, ("-M1", "2"), 81);
        }
        SEPARATE => {
            lead(&mut b, plus, ("-M1", "A1"), 78);
            lead(&mut b, minus, ("-M1", "A2"), 81);
            lead(&mut b, plus, ("-M1", "F1"), 78);
            lead(&mut b, minus, ("-M1", "F2"), 81);
        }
        // O campo em série com a armadura.
        _ => {
            lead(&mut b, plus, ("-M1", "A1"), 78);
            lead(&mut b, ("-M1", "A2"), ("-M1", "D1"), 84);
            lead(&mut b, minus, ("-M1", "D2"), 81);
        }
    }
    b
}

/// Encosta a bancada ao motor.
pub(super) fn with_bench(mut b: Bench, tipo: i32, control: &str) -> Bench {
    b.native(TEST_BENCH, "-B1", shaft_of(tipo));
    pick(&mut b, "-B1", "control", control);
    b
}

fn read<T>(
    b: &Bench,
    tag: &str,
    f: impl Fn(&rustsimu_core::model::SchematicItem, &rustsimu_core::model::SimState) -> Option<T>,
) -> T {
    let (sheet, id) = b.id_of(tag);
    let doc = &b.pages[sheet].doc;
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    f(item, &doc.sim).unwrap_or_else(|| panic!("{tag} não tem leitura"))
}

pub(super) fn rpm(b: &Bench) -> f64 {
    read(b, "-M1", speed_rpm)
}

pub(super) fn torque(b: &Bench, tag: &str) -> f64 {
    read(b, tag, shaft_torque)
}

/// A corrente eficaz da armadura.
pub(super) fn amps(b: &Bench) -> f64 {
    super::passivos::pole(b, "-M1").shown_amps().abs()
}

/// A placa de uma máquina: W, 1/min, V, A e a razão da rotação em vazio.
#[derive(Clone, Copy)]
pub(super) struct Plate {
    watts: f64,
    rpm: f64,
    volts: f64,
    amps: f64,
    ratio: f64,
}

impl Plate {
    fn speed(&self) -> f64 {
        self.rpm * TAU / 60.0
    }

    pub(super) fn torque(&self) -> f64 {
        self.watts / self.speed()
    }

    /// Escreve-a no motor, com uma inércia que arranca em cerca de um décimo de segundo.
    fn write(&self, b: &mut Bench) {
        set(b, "-M1", "plate_kw", self.watts / 1e3);
        set(b, "-M1", "plate_rpm", self.rpm);
        set(b, "-M1", "plate_volts", self.volts);
        set(b, "-M1", "plate_amps", self.amps);
        set(b, "-M1", "no_load_ratio", self.ratio);
        set(b, "-M1", "inertia", 0.05 * self.torque() / self.speed());
    }

    /// Fluxo, resistência e atrito nominal de uma máquina de fluxo constante, à parte do programa.
    fn constant_flux(&self) -> [f64; 3] {
        let (w, t) = (self.speed(), self.torque());
        let ohms = |k: f64| (self.volts - k * w) / self.amps;
        let friction = |k: f64| k * self.amps - t;
        // Em vazio a corrente vence só o atrito: U = R·i + k·ω₀.
        let k = root(t / self.amps, self.volts / w, |k| {
            let i = friction(k) * self.ratio / k;
            ohms(k) * i + k * w * self.ratio - self.volts
        });
        [k, ohms(k), friction(k)]
    }
}

pub(super) const DC_PLATE: Plate = Plate {
    watts: 300.0,
    rpm: 2000.0,
    volts: 220.0,
    amps: 1.8,
    ratio: 1.1,
};
pub(super) const SERIES_PLATE: Plate = Plate {
    amps: 1.9,
    ratio: 1.7,
    ..DC_PLATE
};
const UNIVERSAL_PLATE: Plate = Plate {
    watts: 200.0,
    rpm: 3000.0,
    volts: 230.0,
    amps: 3.0,
    ratio: 1.5,
};

/// Com o binário da placa, a rotação e a corrente dela.
fn keeps_rated_point(tipo: i32, plate: Plate, ac: bool, tune: impl Fn(&mut Bench)) {
    let mut loaded = with_bench(motor(tipo, plate.volts, ac), tipo, "brake");
    plate.write(&mut loaded);
    set(&mut loaded, "-B1", "torque", plate.torque());
    set(&mut loaded, "-B1", "inertia", 1e-6);
    tune(&mut loaded);
    if ac {
        // O binário pulsa duas vezes por período: com pouca inércia a rotação média não é a da placa.
        set(
            &mut loaded,
            "-M1",
            "inertia",
            0.5 * plate.torque() / plate.speed(),
        );
    }
    loaded.run_ms(3000);
    let name = format!("{tipo} {:.0} W {:.0} 1/min", plate.watts, plate.rpm);
    close(&format!("{name}: rotação"), rpm(&loaded), plate.rpm);
    let field = if tipo == SHUNT { 0.3 } else { 0.0 };
    close(
        &format!("{name}: corrente"),
        amps(&loaded),
        plate.amps + field,
    );
    close(
        &format!("{name}: binário"),
        torque(&loaded, "-M1"),
        plate.torque(),
    );
    close(
        &format!("{name}: na bancada"),
        torque(&loaded, "-B1"),
        plate.torque(),
    );
}

/// O mesmo, e sem carga a rotação em vazio.
fn keeps_plate(tipo: i32, plate: Plate, ac: bool, tune: impl Fn(&mut Bench)) {
    keeps_rated_point(tipo, plate, ac, &tune);
    let mut free = motor(tipo, plate.volts, ac);
    plate.write(&mut free);
    tune(&mut free);
    if ac {
        set(
            &mut free,
            "-M1",
            "inertia",
            0.3 * plate.torque() / plate.speed(),
        );
    }
    free.run_ms(5000);
    close(
        &format!("{tipo} {:.0} W: vazio", plate.watts),
        rpm(&free),
        plate.rpm * plate.ratio,
    );
}

#[test]
fn cada_motor_cumpre_a_placa_com_carga_e_em_vazio() {
    keeps_plate(MAGNET, DC_PLATE, false, |_| {});
    keeps_plate(SHUNT, DC_PLATE, false, |_| {});
    keeps_plate(SEPARATE, DC_PLATE, false, |_| {});
    keeps_plate(SERIES, SERIES_PLATE, false, |_| {});
}

#[test]
fn os_universais_cumprem_a_placa_em_alternada_e_em_continua() {
    for tipo in [UNIVERSAL, UNIVERSAL_SEPARATE] {
        keeps_plate(tipo, UNIVERSAL_PLATE, true, |_| {});
        let by_dc = Plate {
            volts: 140.0,
            ..UNIVERSAL_PLATE
        };
        keeps_plate(tipo, by_dc, false, |b| pick(b, "-M1", "data", "dc"));
    }
    // A razão: a placa de 230 V em alternada roda igual com 230 / 1,643 V em contínua.
    let steady = UNIVERSAL_PLATE.volts / 1.643;
    let mut b = with_bench(motor(UNIVERSAL, steady, false), UNIVERSAL, "brake");
    set(&mut b, "-B1", "torque", UNIVERSAL_PLATE.torque());
    b.run_ms(4000);
    close("rotação em contínua", rpm(&b), 3000.0);
    close("corrente em contínua", amps(&b), 3.0);
}

#[test]
fn a_placa_nos_extremos() {
    let small = Plate {
        watts: 50.0,
        rpm: 30_000.0,
        volts: 12.0,
        amps: 6.0,
        ratio: 1.2,
    };
    let big = Plate {
        watts: 30_000.0,
        rpm: 1000.0,
        volts: 400.0,
        amps: 100.0,
        ratio: 1.05,
    };
    let slow = Plate {
        watts: 1.0,
        rpm: 1.0,
        volts: 24.0,
        amps: 1.0,
        ratio: 1.001,
    };
    let loose = Plate {
        watts: 20.0,
        ratio: 10.0,
        ..DC_PLATE
    };
    for plate in [small, big, slow, loose] {
        // Um binário acima do máximo da bancada só se vê em vazio.
        let reachable = plate.torque() <= 100.0;
        if reachable {
            keeps_plate(MAGNET, plate, false, |_| {});
        } else {
            let mut free = motor(MAGNET, plate.volts, false);
            plate.write(&mut free);
            free.run_ms(5000);
            close("vazio", rpm(&free), plate.rpm * plate.ratio);
        }
    }
    let coils = |b: &mut Bench| {
        set(b, "-M1", "henries", 1e-6);
        set(b, "-M1", "field_henries", 1e-6);
    };
    for tipo in [SEPARATE, SHUNT] {
        keeps_plate(tipo, DC_PLATE, false, coils);
    }
    keeps_plate(SERIES, SERIES_PLATE, false, coils);
}

#[test]
fn uma_placa_que_a_corrente_nao_paga_avisa_e_roda_na_mesma() {
    let plate = Plate {
        amps: 0.5,
        ..DC_PLATE
    };
    for tipo in [MAGNET, SERIES] {
        let mut b = with_bench(motor(tipo, 220.0, false), tipo, "brake");
        plate.write(&mut b);
        set(&mut b, "-B1", "torque", plate.torque());
        b.run_ms(3000);
        close("rotação", rpm(&b), 2000.0);
        assert!(amps(&b) > 1.4, "precisa de mais corrente do que a escrita");
        assert!(text(&b, "-M1").contains("placa impossível"));
    }
}

#[test]
fn rotor_travado_e_arranque() {
    // O rotor travado: só a resistência segura a corrente.
    let [k, ohms, _] = DC_PLATE.constant_flux();
    let mut b = with_bench(motor(MAGNET, 220.0, false), MAGNET, "speed");
    b.run_ms(500);
    close("corrente", amps(&b), 220.0 / ohms);
    close("binário", torque(&b, "-B1"), k * 220.0 / ohms);
    assert!(rpm(&b).abs() < 0.01);

    // O arranque livre: ω(t) = ω₀·(1 − e^(−t/τ)), com τ = J/(k²/R + b), sem indutância.
    let friction = DC_PLATE.constant_flux()[2] / DC_PLATE.speed();
    for inertia in [0.01, 0.02] {
        let mut b = motor(MAGNET, 220.0, false);
        set(&mut b, "-M1", "henries", 0.0);
        set(&mut b, "-M1", "inertia", inertia);
        let tau = inertia / (k * k / ohms + friction);
        everywhere(&b, 200, |name, b| {
            let expected = 2200.0 * (1.0 - (-0.2 / tau).exp());
            close(&format!("{name}: J = {inertia}"), rpm(b), expected);
        });
    }
}

#[test]
fn o_sentido_a_polaridade_e_o_binario_externo() {
    for tipo in [MAGNET, SERIES, SHUNT, UNIVERSAL] {
        let ac = tipo == UNIVERSAL;
        let mut b = motor(tipo, if ac { 230.0 } else { 220.0 }, ac);
        pick(&mut b, "-M1", "direction", "left");
        b.run_ms(3000);
        assert!(rpm(&b) < -100.0, "{tipo}: {}", rpm(&b));
        let state = |b: &Bench| b.pages[0].doc.sim.get(b.id_of("-M1").1);
        assert_eq!(state(&b).motor_dir, -1);
        assert!(state(&b).active);
    }
    // Ao trocar os fios, o de ímanes e o de campo separado (só a armadura) rodam ao contrário; o de
    // série e o de derivação não, porque o campo também troca.
    for (tipo, sign) in [(MAGNET, -1.0), (SERIES, 1.0), (SHUNT, 1.0)] {
        let mut b = Bench::new(1);
        b.native(tipo, "-M1", AT);
        b.native(BATTERY, "-G1", (60, 60));
        set(&mut b, "-G1", "volts", 220.0);
        lead(&mut b, ("-G1", "+"), ("-M1", "-"), 78);
        lead(&mut b, ("-G1", "-"), ("-M1", "+"), 81);
        b.run_ms(1000);
        assert_eq!(rpm(&b).signum(), sign, "{tipo}");
    }
    // O binário externo pesa tanto como o da bancada.
    for (tipo, plate) in [
        (MAGNET, DC_PLATE),
        (SEPARATE, DC_PLATE),
        (SHUNT, DC_PLATE),
        (SERIES, SERIES_PLATE),
        (UNIVERSAL, UNIVERSAL_PLATE),
        (UNIVERSAL_SEPARATE, UNIVERSAL_PLATE),
    ] {
        let mut b = motor(
            tipo,
            plate.volts,
            tipo == UNIVERSAL || tipo == UNIVERSAL_SEPARATE,
        );
        set(&mut b, "-M1", "external_torque", plate.torque());
        b.run_ms(4000);
        close(&format!("{tipo}"), rpm(&b), plate.rpm);
        // No máximo, 100 N·m, só o de série tem binário para continuar.
        set(&mut b, "-M1", "external_torque", 100.0);
        b.run_ms(1000);
        assert_eq!(rpm(&b).abs() < 0.01, tipo != SERIES, "{tipo}");
    }
}

#[test]
fn o_motor_pequeno_so_com_a_rotacao_em_vazio() {
    for free in [10.0, 75.0, 20_000.0] {
        let build = || {
            let mut b = with_bench(motor(MAGNET, 24.0, false), MAGNET, "brake");
            pick(&mut b, "-M1", "model", "no_load");
            set(&mut b, "-M1", "no_load_rpm", free);
            set(&mut b, "-M1", "henries", 0.0);
            b
        };
        let mut b = build();
        b.run_ms(1000);
        close("vazio", rpm(&b), free);
        // Travado faz 40 N·m, e pelo meio a rotação desce a direito com o binário.
        let mut b = build();
        pick(&mut b, "-B1", "control", "speed");
        b.run_ms(1000);
        close("travado", torque(&b, "-B1"), 40.0);
        let mut b = build();
        set(&mut b, "-M1", "external_torque", 20.0);
        b.run_ms(1000);
        // k·i = 20 + b·ω e U = R·i + k·ω.
        let w0 = free * TAU / 60.0;
        let k = 24.0 * 0.99 / w0;
        let ohms = k * 24.0 / 40.0;
        let drag = 0.4 / w0;
        let w = (24.0 - ohms * 20.0 / k) / (k + ohms * drag / k);
        close("a meio", rpm(&b), w * 60.0 / TAU);
    }
}

#[test]
fn o_campo_separado() {
    let [k, ohms, friction] = DC_PLATE.constant_flux();
    let drag = friction / DC_PLATE.speed();
    // Meio campo: metade do fluxo, e mais rotação em vazio.
    let mut b = motor(SEPARATE, 220.0, false);
    set(&mut b, "-M1", "field_volts", 440.0);
    b.run_ms(8000);
    let weak = k / 2.0;
    let w = 220.0 * weak / (weak * weak + ohms * drag);
    close("meio campo", rpm(&b), w * 60.0 / TAU);
    let field = b.pages[0].doc.sim.electric.branches[&b.id_of("-M1").1][1];
    close("corrente do campo", field.shown_amps(), 0.15);

    // Sem campo não roda, a armadura leva a corrente toda, e avisa.
    let mut b = Bench::new(1);
    b.native(SEPARATE, "-M1", AT);
    b.native(BATTERY, "-G1", (60, 60));
    set(&mut b, "-G1", "volts", 220.0);
    lead(&mut b, ("-G1", "+"), ("-M1", "A1"), 78);
    lead(&mut b, ("-G1", "-"), ("-M1", "A2"), 81);
    b.run_ms(1000);
    assert!(rpm(&b).abs() < 1.0);
    close("sem campo", amps(&b), 220.0 / ohms);
    assert!(text(&b, "-M1").contains("campo sem corrente"));

    // A placa de uma máquina série: com o campo na corrente dela, cumpre-a.
    keeps_rated_point(SEPARATE, SERIES_PLATE, false, |b| {
        pick(b, "-M1", "data", "series");
    });
}

#[test]
fn a_bancada_mede_trava_empurra_e_segura() {
    // Leva o motor acima da rotação em vazio: ele passa a gerador, e a corrente muda de sinal.
    let [k, ohms, friction] = DC_PLATE.constant_flux();
    let mut b = with_bench(motor(MAGNET, 220.0, false), MAGNET, "speed");
    set(&mut b, "-B1", "rpm", 2600.0);
    b.run_ms(1500);
    let w = 2600.0 * TAU / 60.0;
    let i = (220.0 - k * w) / ohms;
    close("rotação", rpm(&b), 2600.0);
    let armature = super::passivos::pole(&b, "-M1").amps.dc;
    close("corrente", armature, i);
    let net = k * i - friction * w / DC_PLATE.speed();
    close("binário", torque(&b, "-B1"), net);
    assert!(armature < 0.0 && net < 0.0);

    // O binário máximo não chega para travar: escorrega.
    set(&mut b, "-B1", "rpm", 0.0);
    set(&mut b, "-B1", "most_torque", DC_PLATE.torque());
    b.run_ms(3000);
    close("a escorregar", rpm(&b), 2000.0);

    // A empurrar no sentido do motor, com o binário do atrito, tira-lhe a carga toda.
    let mut b = with_bench(motor(MAGNET, 220.0, false), MAGNET, "drive");
    let ideal = 220.0 / k;
    set(&mut b, "-B1", "torque", friction * ideal / DC_PLATE.speed());
    b.run_ms(3000);
    close("sem perdas", rpm(&b), ideal * 60.0 / TAU);
    assert!(amps(&b) < 1e-3);

    // Sozinha, a empurrar, não passa de 30 000 1/min; e um travão nunca empurra.
    for (control, value, expected) in [("drive", 100.0, 30_000.0), ("brake", -100.0, 0.0)] {
        let mut b = Bench::new(1);
        b.native(TEST_BENCH, "-B1", (96, 60));
        pick(&mut b, "-B1", "control", control);
        set(&mut b, "-B1", "torque", value);
        set(&mut b, "-B1", "inertia", 0.1);
        b.run_ms(5000);
        near(control, read(&b, "-B1", speed_rpm), expected, 30.0);
    }
}

/// O binário e a potência que se leem numa bancada (D10): 1500 1/min e 10 N·m.
#[test]
fn a_potencia_e_o_rendimento_no_painel() {
    let plate = Plate {
        watts: 10.0 * 1500.0 * TAU / 60.0,
        rpm: 1500.0,
        volts: 400.0,
        amps: 5.0,
        ratio: 1.05,
    };
    let mut b = with_bench(motor(MAGNET, 400.0, false), MAGNET, "brake");
    plate.write(&mut b);
    set(&mut b, "-B1", "torque", 10.0);
    b.run_ms(3000);
    close("absorvida", read(&b, "-M1", absorbed_watts), 2000.0);
    let shown = text(&b, "-M1");
    for part in ["1500 1/min", "10 N·m", "400 V", "5 A", "2 kW", "η 78.5 %"] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    let bench = text(&b, "-B1");
    assert!(bench.contains("1.571 kW"), "{bench}");
}

/// Dois motores no mesmo eixo, por uma ligação mecânica.
pub(super) fn linked() -> Bench {
    let mut b = motor(MAGNET, 220.0, false);
    // O segundo motor, espelhado, tem o eixo à direita: a ligação vai de um ao outro.
    let (x, y) = shaft_of(MAGNET);
    b.native(LINK, "", (x - 12, y));
    let id = b.native(MAGNET, "-M2", (0, 0));
    let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    item.orientation = 4;
    let (dx, dy) = rustsimu_core::model::transform_offset(-6, 9, 4);
    (item.x1, item.y1) = (x - 12 - dx, y - dy);
    set(&mut b, "-M2", "inertia", 0.002);
    b
}

#[test]
fn a_ligacao_une_dois_eixos() {
    let b = linked();
    everywhere(&b, 1000, |name, b| {
        let other = read(b, "-M2", speed_rpm);
        close(name, other, rpm(b));
        assert!(rpm(b) > 1500.0, "{name}: {}", rpm(b));
        // O segundo não tem corrente: roda arrastado e só pesa com o atrito dele.
        let dragged = torque(b, "-M2");
        assert!(dragged < 0.0, "{name}: {dragged}");
    });
}

/// Duas bancadas a pedir velocidades diferentes ao mesmo eixo (D78).
pub(super) fn conflict() -> Bench {
    let mut b = Bench::new(1);
    b.native(TEST_BENCH, "-B1", (96, 60));
    b.native(LINK, "", (96, 60));
    let id = b.native(TEST_BENCH, "-B2", (108, 60));
    let turned = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    turned.orientation = 4;
    for (tag, speed) in [("-B1", 100.0), ("-B2", 120.0)] {
        pick(&mut b, tag, "control", "speed");
        set(&mut b, tag, "rpm", speed);
    }
    b
}

#[test]
fn duas_velocidades_no_mesmo_eixo_sao_um_conflito() {
    let mut b = conflict();
    let (_, id) = b.id_of("-B2");
    b.run_ms(500);
    assert!(text(&b, "-B1").contains("Velocidades diferentes no mesmo veio: -B2"));
    assert!(text(&b, "-B2").contains("Velocidades diferentes no mesmo veio: -B1"));
    // Sem a segunda, a primeira volta a mandar.
    b.doc(0).items.retain(|i| i.id != id);
    b.run_ms(500);
    close("recupera", read(&b, "-B1", speed_rpm), 100.0);
    assert!(!text(&b, "-B1").contains("Velocidades"));
}

/// Com o rotor travado, o termóstato do universal de campo separado abre e volta a fechar ao
/// arrefecer.
#[test]
fn o_termostato_abre_com_o_calor() {
    let mut b = with_bench(
        motor(UNIVERSAL_SEPARATE, 400.0, true),
        UNIVERSAL_SEPARATE,
        "speed",
    );
    b.tick_ms = 50;
    b.run_ms(200);
    let part = amps(&b) / 3.0;
    let hot = |b: &Bench| b.pages[0].doc.sim.get(b.id_of("-M1").1).fault;
    // O calor sobe para o quadrado da corrente, com 60 s de constante, e o contacto abre a 1,3.
    let expected = -60.0 * (1.0 - 1.3 / (part * part)).ln();
    let mut seconds = 0.2;
    while !hot(&b) && seconds < 100.0 {
        b.run(1);
        seconds += 0.05;
    }
    near("abre", seconds, expected, 0.02 * expected + 0.1);
    assert!(text(&b, "-M1").contains("termóstato aberto"));
    // Sem corrente, desce de 1,3 para 1,1 com a mesma constante.
    set(&mut b, "-L1", "rms", 0.0);
    let expected = 60.0 * (1.3_f64 / 1.1).ln();
    let mut seconds = 0.0;
    while hot(&b) && seconds < 100.0 {
        b.run(1);
        seconds += 0.05;
    }
    near("fecha", seconds, expected, 0.02 * expected + 0.1);
}

#[test]
fn cada_ajuste_tem_o_minimo_o_inicial_e_o_maximo() {
    // Em qualquer extremo, sozinho, a conta tem resposta e a folha não mostra números impossíveis.
    for (tipo, ac) in [
        (MAGNET, false),
        (SEPARATE, false),
        (UNIVERSAL, true),
        (UNIVERSAL_SEPARATE, true),
        (SERIES, false),
        (SHUNT, false),
    ] {
        let start = with_bench(
            motor(tipo, if ac { 230.0 } else { 220.0 }, ac),
            tipo,
            "brake",
        );
        for tag in ["-M1", "-B1"] {
            let (_, id) = start.id_of(tag);
            let item = start.pages[0]
                .doc
                .items
                .iter()
                .find(|i| i.id == id)
                .unwrap();
            for param in of(item).expect("tem ajustes").params {
                let ends: Vec<String> = match param.kind {
                    Kind::Number { min, max, .. } => vec![min.to_string(), max.to_string()],
                    Kind::Choice { options, .. } => {
                        options.iter().map(|o| o.0.to_string()).collect()
                    }
                    _ => continue,
                };
                for value in ends {
                    let mut b = start.reopened("toml");
                    b.change(tag, Change::Param(param.key, value.clone()));
                    b.run_ms(400);
                    let name = format!("{tipo} {tag} {} = {value}", param.key);
                    let (speed, amps) = (rpm(&b), amps(&b));
                    assert!(speed.is_finite() && speed.abs() < 1e7, "{name}: {speed}");
                    assert!(amps.is_finite(), "{name}: {amps}");
                }
            }
        }
    }
}
