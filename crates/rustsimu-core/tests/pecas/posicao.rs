//! Os dois exemplos de posição em malha fechada (E61 a E70): um cartão pede a posição, um PID
//! compara-a com a do transmissor e uma válvula proporcional leva lá o cilindro, em ar e em óleo.
//!
//! Os ganhos foram fixados antes de correr as folhas, com uma conta à parte das mesmas equações
//! (Runge-Kutta a 25 µs), e os limites são os do critério E70.

use super::celula_oleo::dot;
use super::ensaio::{fluid, lay, set, write_proof, FORMATS};
use super::sensores::lay_wire;
use crate::comum::bancada::{example, near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::files::io::save_project;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::title_block::stamp;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::project::checks::inspect;
use rustsimu_core::symbols::params::actuators as a;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, PISTON_POSITION, STROKE, VOLUME};
use rustsimu_core::symbols::params::control as c;
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, PUMP_FLOW, RESISTANCE};
use rustsimu_core::symbols::params::proportional as p;
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRECHARGE};

const POTENTIAL: i32 = 3022;
const GROUND: i32 = 3024;
const SWITCH: i32 = 8008;
const RESISTOR: i32 = 1050;
const SCOPE: i32 = 1113;
const TRANSMITTER: i32 = 1133;
const PID: i32 = 1154;
const CARD: i32 = 1156;
const POSITION: i32 = 1158;

/// A massa que o cilindro segura e a que passa a segurar: mais 100 N.
const MASS: f64 = 10.0;
const HEAVIER: f64 = 20.2;
/// Quando chega o pedido e quando chega a carga (ms).
const SETTLE: u64 = 5000;
const AFTER: u64 = 4500;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fluid {
    Air,
    Oil,
}

use Fluid::{Air, Oil};

impl Fluid {
    /// Kp (V/V), Ki (1/s) e Kd (ms).
    fn gains(self) -> [f64; 3] {
        match self {
            Air => [8.0, 5.0, 600.0],
            Oil => [25.0, 20.0, 300.0],
        }
    }

    fn title(self) -> &'static str {
        match self {
            Air => "Posição pneumática com carga",
            Oil => "Posição hidráulica com carga",
        }
    }

    /// O exemplo do programa, a partir da pasta do núcleo.
    fn example(self) -> String {
        format!("../../Projetos/{}.toml", self.title())
    }

    fn ways(self) -> [&'static str; 2] {
        match self {
            Air => ["1", "2"],
            Oil => ["A", "B"],
        }
    }
}

fn choose(b: &mut Bench, tag: &str, key: &'static str, value: &str) {
    b.change(tag, Change::Param(key, value.into()));
}

/// O cilindro na vertical, com a haste para cima, e a válvula que o comanda.
fn power(b: &mut Bench, fluid_of: Fluid, crossed: bool) {
    let (class, valve) = match fluid_of {
        Air => ("PAL2P", "PVPR"),
        Oil => ("HCILP", "HPR43S"),
    };
    b.put(&LibraryPart::Fluid(class.into()), "1A1", (54, 99), 3);
    fluid(b, valve, "1V1", (78, 135));
    let mut from = if fluid_of == Air {
        ["4", "2"]
    } else {
        ["A", "B"]
    };
    if crossed {
        from.reverse();
    }
    for (from, to) in from.into_iter().zip(fluid_of.ways()) {
        let (from, to) = (b.port("1V1", from), b.port("1A1", to));
        lay(b, &[from, (from.0, to.1), to]);
    }
    let common = [
        (a::BORE, 40.0),
        (a::ROD_DIAMETER, 18.0),
        (STROKE, 200.0),
        (PISTON_POSITION, 50.0),
        (a::MASS, MASS),
        (a::MOUNTING_ANGLE, 90.0),
    ];
    let own: &[(&'static str, f64)] = match fluid_of {
        Air => &[(a::FRICTION_FORCE, 400.0), (a::BREAKAWAY_FORCE, 1.0)],
        Oil => &[
            ("viscous_friction", 400.0),
            (a::FRICTION_FORCE, 0.0),
            (a::BREAKAWAY_FORCE, 0.0),
        ],
    };
    for &(key, value) in common.iter().chain(own) {
        set(b, "1A1", key, value);
    }
}

/// Um tubo que sai a meio de outro.
fn branch(b: &mut Bench, from: (i32, i32), to: (i32, i32)) {
    lay(b, &[from, to]);
    dot(b, from);
}

fn air_supply(b: &mut Bench) {
    let one = b.port("1V1", "1");
    fluid(b, "PPE1", "0Z1", (one.0, one.1 + 18));
    set(b, "0Z1", MAX_FLOW, 5000.0);
    lay(b, &[one, (one.0, one.1 + 18)]);
    set(b, "1V1", NOMINAL_FLOW, 130.0);
    // O ar das ligações, já cheio: o cilindro começa seguro.
    for (tag, port, dx, y, bar) in [("0Z2", "4", -12, 123, 5.6), ("0Z3", "2", 12, 123, 6.5)] {
        let x = b.port("1V1", port).0;
        fluid(b, "ADEP1", tag, (x + dx, y));
        branch(b, (x, y), (x + dx, y));
        set(b, tag, VOLUME, 0.1);
        set(b, tag, PRECHARGE, bar / 10.0);
    }
}

fn oil_supply(b: &mut Bench) {
    let (p, t) = (b.port("1V1", "P"), b.port("1V1", "T"));
    fluid(b, "HUNIS", "0Z1", (p.0, p.1 + 27));
    lay(b, &[p, (p.0, p.1 + 27)]);
    set(b, "0Z1", PUMP_FLOW, 15.0);
    set(b, "0Z1", MAX_PRESSURE, 5.0);
    fluid(b, "HTANQ", "0Z2", (t.0 + 9, t.1 + 12));
    lay(
        b,
        &[t, (t.0, t.1 + 9), (t.0 + 9, t.1 + 9), (t.0 + 9, t.1 + 12)],
    );
    // 12 l/min com 25 bar em cada passagem.
    set(b, "1V1", RESISTANCE, 0.174);
}

const PLUS: i32 = 42;
const ZERO: i32 = 96;

/// O pedido, o controlador e o amplificador, entre os 24 V e a massa.
fn control(b: &mut Bench, gains: [f64; 3], fluid_of: Fluid) {
    b.native(SWITCH, "-S1", (141, 48));
    b.native(CARD, "-A1", (168, 57));
    b.native(PID, "-A2", (222, 57));
    b.native(POSITION, "1Y1", (276, 57));
    b.native(POTENTIAL, "-P1", (120, 36));
    set(b, "-P1", "volts", 24.0);
    b.native(GROUND, "-M1", (129, 102));
    let plus: Vec<_> = [120, 141, 168, 222, 276].map(|x| (x, PLUS)).into();
    let zero: Vec<_> = [129, 147, 168, 174, 222, 276].map(|x| (x, ZERO)).into();
    lay_wire(b, &plus);
    lay_wire(b, &zero);
    lay_wire(b, &[(120, 36), (120, PLUS)]);
    lay_wire(b, &[(129, ZERO), (129, 102)]);
    lay_wire(b, &[(141, PLUS), (141, 48)]);
    for x in [168, 222, 276] {
        lay_wire(b, &[(x, PLUS), (x, 57)]);
        lay_wire(b, &[(x, 75), (x, ZERO)]);
    }
    for at in [(120, PLUS), (141, PLUS), (168, PLUS), (222, PLUS)] {
        dot(b, at);
    }
    for at in [(147, ZERO), (168, ZERO), (174, ZERO), (222, ZERO)] {
        dot(b, at);
    }
    lay_wire(b, &[(141, 60), (141, 63), (153, 63)]);
    // As entradas que não se usam ficam a zero.
    lay_wire(b, &[(153, 66), (147, 66), (147, 69), (147, ZERO)]);
    lay_wire(b, &[(153, 69), (147, 69)]);
    dot(b, (147, 69));
    lay_wire(b, &[(183, 66), (192, 66), (192, 63), (207, 63)]);
    lay_wire(b, &[(237, 66), (264, 66)]);
    choose(b, "-A1", p::CARD_MODE, p::BY_INPUTS);
    // 1 a 5 V são 0 a 200 mm: 50 mm e, com o interruptor ligado, 100 mm.
    set(b, "-A1", p::VALUES[0], 2.0);
    set(b, "-A1", p::VALUES[1], 3.0);
    for (key, value) in c::PID.into_iter().zip(gains) {
        set(b, "-A2", key, value);
    }
    if fluid_of == Air {
        choose(b, "-A2", c::MODE, c::TO_POSITIVE);
        set(b, "-A2", c::OFFSET, 5.0);
    }
}

/// O transmissor do cilindro, os 250 Ω que fazem da corrente uma tensão e o osciloscópio.
fn measure(b: &mut Bench) {
    // Tem a TAG do cilindro, e por isso liga-se pelos pontos.
    b.native(TRANSMITTER, "1A1", (168, 126));
    lay_wire(b, &[(120, PLUS), (120, 117), (168, 117), (168, 126)]);
    lay_wire(b, &[(174, ZERO), (174, 126)]);
    b.native(RESISTOR, "-R1", (198, 141));
    b.set_value("-R1", "250 Ω");
    lay_wire(b, &[(180, 135), (198, 135), (198, 141)]);
    lay_wire(b, &[(198, 135), (198, 111), (198, 69), (207, 69)]);
    b.native(GROUND, "-M2", (198, 159));
    lay_wire(b, &[(198, 153), (198, 159)]);
    b.native(SCOPE, "-P2", (240, 132));
    lay_wire(b, &[(192, 66), (192, 123), (240, 123), (240, 132)]);
    lay_wire(b, &[(198, 111), (252, 111), (252, 132)]);
    b.native(GROUND, "-M3", (240, 156));
    lay_wire(b, &[(240, 144), (240, 150), (240, 156)]);
    lay_wire(b, &[(252, 144), (252, 150), (240, 150)]);
    for at in [(192, 66), (198, 111), (198, 135), (240, 150)] {
        dot(b, at);
    }
}

fn build(fluid_of: Fluid, gains: [f64; 3]) -> Bench {
    sheet(fluid_of, gains, false)
}

/// Com `crossed`, os dois tubos do cilindro estão trocados.
fn sheet(fluid_of: Fluid, gains: [f64; 3], crossed: bool) -> Bench {
    let mut b = Bench::new(1);
    power(&mut b, fluid_of, crossed);
    match fluid_of {
        Air => air_supply(&mut b),
        Oil => oil_supply(&mut b),
    }
    control(&mut b, gains, fluid_of);
    measure(&mut b);
    // Os picos são curtos: com passos maiores, a medida saltava por cima deles.
    b.tick_ms = 10;
    let page = &mut b.pages[0];
    page.name = fluid_of.title().into();
    page.doc.title_block.title = fluid_of.title().into();
    page.doc.title_block.file_ref = String::new();
    page.doc.title_block.subtitle = "50 e 100 mm em malha fechada".into();
    b
}

/// Onde está o cilindro (mm).
fn place(b: &Bench) -> f64 {
    let (_, id) = b.id_of("1A1");
    let piston = b.pages[0].doc.sim.fluids.pistao(id as u32).unwrap();
    200.0 * (f64::from(piston.pos_pm) / 1e3 + f64::from(piston.resto_ppm) / 1e6)
}

/// Como respondeu a um pedido: o que passou dele (mm), quando ficou a menos de 1 mm (s), o maior
/// desvio (mm) e o do último meio segundo.
#[derive(Debug, Clone, Copy)]
struct Response {
    over: f64,
    settled: f64,
    most: f64,
    last: f64,
}

fn watch(b: &mut Bench, asked: f64, ms: u64) -> Response {
    let steps = ms / b.tick_ms;
    let mut r = Response {
        over: 0.0,
        settled: 0.0,
        most: 0.0,
        last: 0.0,
    };
    for k in 1..=steps {
        b.run(1);
        let (now, error) = (k * b.tick_ms, place(b) - asked);
        r.over = r.over.max(error);
        r.most = r.most.max(error.abs());
        if error.abs() > 1.0 {
            r.settled = now as f64 / 1000.0;
        }
        if now + 500 > ms {
            r.last = r.last.max(error.abs());
        }
    }
    r
}

/// O degrau de 50 para 100 mm e, com ele lá, mais 100 N.
fn both(b: &mut Bench) -> [Response; 2] {
    b.run_ms(SETTLE);
    near("em repouso", place(b), 50.0, 0.5);
    b.switch("-S1", true);
    let step = watch(b, 100.0, AFTER);
    set(b, "1A1", a::MASS, HEAVIER);
    [step, watch(b, 100.0, AFTER)]
}

/// O que a conta à parte dá: o excesso (mm) e quando fica a menos de 1 mm (s), e com a carga o
/// maior desvio (mm) e a recuperação (s). Primeiro com os ganhos da folha e depois sem integral.
fn expected(fluid_of: Fluid) -> [[f64; 4]; 2] {
    match fluid_of {
        Air => [[2.25, 1.82, 10.9, 0.73], [0.03, 0.41, 11.0, 0.55]],
        Oil => [[1.38, 1.22, 0.05, 0.0], [0.0, 0.48, 0.01, 0.0]],
    }
}

/// O que a folha pode afastar-se da conta: ela mede e manda de 5 em 5 ms.
const MARGINS: [f64; 4] = [0.5, 0.15, 1.0, 0.1];

fn as_expected(what: &str, [step, load]: [Response; 2], expected: [f64; 4]) {
    let found = [step.over, step.settled, load.most, load.settled];
    let names = ["excesso", "acomodação", "desvio", "recuperação"];
    for k in 0..4 {
        near(
            &format!("{what}: {}", names[k]),
            found[k],
            expected[k],
            MARGINS[k],
        );
    }
    // Os limites do critério E70.
    assert!(step.over <= 5.0 && step.settled <= 2.5, "{what}: {step:?}");
    assert!(load.most <= 20.0 && load.settled <= 2.0, "{what}: {load:?}");
    assert!(step.last <= 0.5 && load.last <= 0.5, "{what}: erro final");
}

/// O degrau e a carga cumprem os limites e a conta.
#[test]
fn as_duas_posicoes_com_carga() {
    for fluid_of in [Air, Oil] {
        let mut b = build(fluid_of, fluid_of.gains());
        as_expected(
            &format!("{fluid_of:?}"),
            both(&mut b),
            expected(fluid_of)[0],
        );
    }
}

/// O caminho é o mesmo com a simulação devagar ou depressa, medido nos mesmos instantes.
#[test]
fn as_duas_posicoes_a_qualquer_velocidade() {
    let path = |fluid_of: Fluid, tick: u64| -> Vec<f64> {
        let mut b = build(fluid_of, fluid_of.gains());
        b.tick_ms = tick;
        b.run_ms(1000);
        b.switch("-S1", true);
        let places = (0..15).map(|_| {
            b.run_ms(200);
            place(&b)
        });
        places.collect()
    };
    for fluid_of in [Air, Oil] {
        let slow = path(fluid_of, 10);
        for tick in [20, 40, 100] {
            for (k, (a, b)) in slow.iter().zip(path(fluid_of, tick)).enumerate() {
                near(
                    &format!("{fluid_of:?} a {tick} ms, medida {k}"),
                    b,
                    *a,
                    0.05,
                );
            }
        }
    }
}

/// Sem integral a válvula de centro fechado também acaba no sítio: parada, não deixa passar nada.
/// Não há aqui o erro que o modelo reduzido da bancada mostra.
#[test]
fn as_duas_posicoes_sem_integral() {
    for fluid_of in [Air, Oil] {
        let [kp, _, kd] = fluid_of.gains();
        let mut b = build(fluid_of, [kp, 0.0, kd]);
        let what = format!("{fluid_of:?} sem integral");
        as_expected(&what, both(&mut b), expected(fluid_of)[1]);
    }
}

/// Nada muda depois de guardar e reabrir, e a verificação do projeto não encontra nada.
#[test]
fn as_duas_posicoes_depois_de_reabertas() {
    std::thread::scope(|s| {
        for fluid_of in [Air, Oil] {
            let b = build(fluid_of, fluid_of.gains());
            let found = inspect(Default::default(), &b.pages);
            assert_eq!(found.len(), 0, "{fluid_of:?}: {found:?}");
            for format in FORMATS {
                let mut b = b.reopened(format);
                s.spawn(move || {
                    let what = format!("{fluid_of:?} em {format}");
                    as_expected(&what, both(&mut b), expected(fluid_of)[0]);
                });
            }
        }
    });
}

/// Os exemplos do programa: respondem como a conta, e com o dobro da massa desde o início também
/// vão aos dois sítios.
#[test]
fn os_exemplos_de_posicao() {
    for fluid_of in [Air, Oil] {
        let start = example(&fluid_of.example());
        let found = inspect(Default::default(), &start.pages);
        assert_eq!(found.len(), 0, "{fluid_of:?}: {found:?}");
        let mut b = start.reopened("toml");
        b.tick_ms = 10;
        let what = format!("exemplo de {fluid_of:?}");
        as_expected(&what, both(&mut b), expected(fluid_of)[0]);

        let mut heavy = start.reopened("toml");
        set(&mut heavy, "1A1", a::MASS, 2.0 * MASS);
        heavy.run_ms(SETTLE);
        near("com 20 kg, em baixo", place(&heavy), 50.0, 0.5);
        heavy.switch("-S1", true);
        heavy.run_ms(SETTLE);
        near("com 20 kg, em cima", place(&heavy), 100.0, 0.5);
    }
}

/// Com os tubos trocados o erro cresce até o cilindro bater: o programa não corrige o sinal.
#[test]
fn com_os_tubos_trocados_foge() {
    for fluid_of in [Air, Oil] {
        let mut b = sheet(fluid_of, fluid_of.gains(), true);
        b.run_ms(4000);
        let mm = place(&b);
        let at_the_end = mm < 0.1 || mm > 199.9;
        assert!(at_the_end, "{fluid_of:?}: ficou em {mm} mm");
        b.switch("-S1", true);
        b.run_ms(4000);
        near("não sai do batente", place(&b), mm, 0.1);
    }
}

/// Um pedido de 250 mm leva-o ao fim do curso; um de 100 mm a seguir tira-o logo de lá.
#[test]
fn um_pedido_fora_do_curso() {
    for fluid_of in [Air, Oil] {
        let mut b = build(fluid_of, fluid_of.gains());
        set(&mut b, "-A1", p::VALUES[1], 6.0);
        b.run_ms(SETTLE);
        b.switch("-S1", true);
        b.run_ms(4000);
        near("no batente", place(&b), 200.0, 0.01);
        set(&mut b, "-A1", p::VALUES[1], 3.0);
        b.run_ms(200);
        assert!(place(&b) < 195.0, "{fluid_of:?}: {} mm", place(&b));
        let back = watch(&mut b, 100.0, AFTER);
        assert!(back.last <= 0.5, "{fluid_of:?}: {back:?}");
    }
}

/// Quatro malhas de ar e quatro de óleo, uma em cada folha, com TAGs diferentes.
fn eight_loops() -> Bench {
    let sheet = |n: usize| {
        let fluid_of = if n <= 4 { Air } else { Oil };
        let mut b = build(fluid_of, fluid_of.gains());
        // Vão e voltam sozinhos, cada um a seu tempo.
        choose(&mut b, "-A1", p::CARD_MODE, "time");
        set(&mut b, "-A1", p::USED, 2.0);
        set(&mut b, "-A1", p::DWELL, 1.0 + n as f64 / 10.0);
        let doc = b.doc(0);
        for item in doc.items.iter_mut().filter(|i| !i.tag.is_empty()) {
            item.tag = match item.tag.strip_prefix('1') {
                Some(rest) => format!("{n}{rest}"),
                None => format!("{}{n}", item.tag),
            };
            if item.tag == format!("{n}V1") {
                item.set_fluid_links(&format!("{n}Y1"), "");
            }
        }
        let mut page = b.pages.remove(0);
        page.id = n;
        page.name = format!("Malha {n}");
        page
    };
    let mut b = Bench::of((1..=8).map(sheet).collect());
    stamp(&mut b.pages, None);
    b
}

/// Oito malhas juntas não se estorvam: cada uma anda como andaria sozinha.
#[test]
fn oito_malhas_no_mesmo_projeto() {
    let path = |mut b: Bench| -> Vec<Vec<f64>> {
        b.tick_ms = 40;
        let mut places = Vec::new();
        for _ in 0..20 {
            b.run_ms(200);
            let of_sheet = |page: &ProjectPage| {
                let is_cylinder = |i: &&SchematicItem| i.tag.ends_with("A1") && i.tipo != 1133;
                let id = page
                    .doc
                    .items
                    .iter()
                    .find(|i| is_cylinder(i) && !i.tag.starts_with('-'));
                let piston = page.doc.sim.fluids.pistao(id.unwrap().id as u32).unwrap();
                f64::from(piston.pos_pm) + f64::from(piston.resto_ppm) / 1e3
            };
            places.push(b.pages.iter().map(of_sheet).collect());
        }
        places
    };
    let together = path(eight_loops());
    for n in [0, 3, 4, 7] {
        let alone = path(Bench::of(vec![eight_loops().pages.remove(n)]));
        for (k, (all, one)) in together.iter().zip(&alone).enumerate() {
            assert_eq!(all[n], one[0], "malha {}, medida {k}", n + 1);
        }
    }
}

#[test]
#[ignore = "só a pedido: grava os exemplos"]
fn escreve_os_exemplos_de_posicao() {
    for fluid_of in [Air, Oil] {
        let mut b = build(fluid_of, fluid_of.gains());
        stamp(&mut b.pages, None);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(fluid_of.example());
        save_project(&path, &b.pages, 0).unwrap();
    }
}

#[test]
#[ignore = "só a pedido: grava as folhas em .provas"]
fn escreve_as_folhas_de_posicao() {
    for fluid_of in [Air, Oil] {
        let mut b = build(fluid_of, fluid_of.gains());
        stamp(&mut b.pages, None);
        write_proof(fluid_of.title(), &b.pages);
    }
    write_proof("oito malhas", &eight_loops().pages);
}
