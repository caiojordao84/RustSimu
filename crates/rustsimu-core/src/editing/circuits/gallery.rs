//! Os blocos que vêm com o programa, desenhados aqui. O nome, o grupo e a descrição são textos do
//! catálogo de traduções: mostram-se com [`crate::text::i18n::AppLanguage::tr`].

use crate::symbols::params;
use std::sync::{Arc, LazyLock};

use super::{ends, joins, Card, Circuit, Point, Ready};
use crate::model::{SchematicDocument, SchematicItem, TUBO};

const PHASE: i32 = 4000;
const NEUTRAL: i32 = 4009;
const EARTH: i32 = 4010;

pub fn gallery() -> &'static [Ready] {
    static ALL: LazyLock<Vec<Ready>> = LazyLock::new(|| {
        let all = [
            direct_start(),
            reversing(),
            star_delta(),
            start_stop(),
            manual_cylinder(),
            automatic_cycle(),
            hydraulic_cylinder(),
        ];
        all.into_iter().map(Arc::new).collect()
    });
    &ALL
}

/// Uma folha de rascunho: as peças vêm da biblioteca e os nós põem-se no fim.
#[derive(Default)]
struct Sketch {
    doc: SchematicDocument,
}

impl Sketch {
    fn push(&mut self, mut item: SchematicItem) -> &mut SchematicItem {
        item.id = self.doc.next_id();
        self.doc.items.push(item);
        self.doc.items.last_mut().expect("acabada de juntar")
    }

    /// Uma peça elétrica com o borne 1 em `at`.
    fn part(&mut self, tipo: i32, tag: &str, at: Point) -> &mut SchematicItem {
        let symbol = crate::symbols::find_symbol(tipo).expect("peça da biblioteca");
        let mut item = symbol.instantiate(0, at.0, at.1, 0);
        item.tag = tag.to_string();
        self.push(item)
    }

    /// Um contacto com os bornes `pins`.
    fn contact(&mut self, tipo: i32, tag: &str, at: Point, pins: [&str; 2]) {
        let item = self.part(tipo, tag, at);
        for (pin, name) in item.pins.iter_mut().zip(pins) {
            *pin = name.to_string();
        }
    }

    /// Uma alimentação por baixo do circuito, virada para cima.
    fn below(&mut self, tipo: i32, tag: &str, at: Point) {
        self.part(tipo, tag, at).orientation = 2;
    }

    /// Uma peça de ar ou de óleo, ligada às bobinas ou aos fins de curso `links`.
    fn fluid(&mut self, class: &str, tag: &str, at: Point, links: [&str; 2]) -> &mut SchematicItem {
        let placed = crate::editing::place_by_id(&mut self.doc, class, at, 0);
        let (id, _) = placed.expect("peça da biblioteca");
        let item = self.doc.items.iter_mut().find(|i| i.id == id);
        let item = item.expect("acabada de colocar");
        item.tag = tag.to_string();
        if !links[0].is_empty() {
            item.set_fluid_links(links[0], links[1]);
        }
        item
    }

    /// Um condutor que passa pelos pontos `path`.
    fn wire(&mut self, tipo: i32, path: &[Point]) {
        for ends in path.windows(2) {
            let ((x1, y1), (x2, y2)) = (ends[0], ends[1]);
            self.push(SchematicItem::new_wire(0, tipo, x1, y1, x2, y2));
        }
    }

    /// As três fases, de cima a baixo, a partir da coluna `x`.
    fn phases(&mut self, x: i32, from: i32, to: i32) {
        for x in [x, x + 6, x + 12] {
            self.wire(PHASE, &[(x, from), (x, to)]);
        }
    }

    fn oil(&mut self, path: &[Point]) {
        for ends in path.windows(2) {
            let ((x1, y1), (x2, y2)) = (ends[0], ends[1]);
            let pipe = SchematicItem::new_wire(0, TUBO, x1, y1, x2, y2);
            self.push(pipe).subvariant = 1;
        }
    }

    fn done(mut self, name: &str, group: &str, description: &str) -> Circuit {
        let wires: Vec<&SchematicItem> = self.doc.items.iter().collect();
        let mut dots: Vec<Point> = (self.doc.items.iter().filter(|i| i.is_wire()))
            .flat_map(ends)
            .filter(|p| joins(&wires, *p))
            .collect();
        dots.sort_unstable();
        dots.dedup();
        for (x, y) in dots {
            self.push(SchematicItem::new_junction(0, x, y));
        }
        let card = Card {
            name: name.to_string(),
            group: group.to_string(),
            description: description.to_string(),
        };
        let items = std::mem::take(&mut self.doc.items);
        Circuit::made(card, &self.doc, items, Default::default())
    }

    /// Fase, fusível e contacto do relé térmico, na coluna `x`; acaba em `y = 63`.
    fn control_feed(&mut self, x: i32) {
        self.part(3000, "-X2", (x, 24));
        self.part(5000, "-F2", (x, 30));
        self.part(8017, "-F1", (x, 51));
        self.wire(PHASE, &[(x, 24), (x, 30)]);
        self.wire(PHASE, &[(x, 42), (x, 51)]);
    }
}

const MOTORS: &str = "Partida de motores";
const CONTROL: &str = "Comando";
const AIR: &str = "Pneumática";
const OIL: &str = "Hidráulica";

/// Alimentação, disjuntor-motor, e por baixo o relé térmico e o motor, na coluna 24.
fn motor_branch(s: &mut Sketch, motor: i32, thermal: i32, at: i32) {
    s.part(3005, "-X1", (24, 24));
    s.part(6003, "-Q1", (24, 36));
    s.part(6007, "-F1", (24, thermal));
    s.part(motor, "-M1", (24, at));
    s.phases(24, 24, 36);
    s.phases(24, thermal + 12, at);
    s.wire(EARTH, &[(42, 24), (42, at)]);
}

fn direct_start() -> Circuit {
    let mut s = Sketch::default();
    motor_branch(&mut s, 1000, 84, 111);
    s.part(2001, "-KM1", (24, 60));
    s.phases(24, 48, 60);
    s.phases(24, 72, 84);

    let (x, aside) = (84, 105);
    s.control_feed(x);
    s.contact(8001, "-S0", (x, 72), ["11", "12"]);
    s.contact(8000, "-S1", (x, 96), ["13", "14"]);
    s.contact(7000, "-KM1", (aside, 96), ["13", "14"]);
    s.part(9000, "-KM1", (x, 126));
    s.part(9008, "-H1", (aside, 126));
    s.wire(PHASE, &[(x, 63), (x, 72)]);
    s.wire(PHASE, &[(x, 84), (x, 96)]);
    s.wire(PHASE, &[(x, 90), (aside, 90), (aside, 96)]);
    s.wire(PHASE, &[(x, 108), (x, 126)]);
    s.wire(PHASE, &[(x, 117), (aside, 117)]);
    s.wire(PHASE, &[(aside, 108), (aside, 126)]);
    s.wire(NEUTRAL, &[(x, 138), (x, 153)]);
    s.wire(NEUTRAL, &[(aside, 138), (aside, 147), (x, 147)]);
    s.below(3001, "-X3", (x, 153));
    s.done(
        "Partida direta",
        MOTORS,
        "Motor trifásico com disjuntor-motor, contator e relé térmico. S1 liga, S0 desliga e H1 acende com o motor ligado.",
    )
}

fn reversing() -> Circuit {
    let mut s = Sketch::default();
    motor_branch(&mut s, 1000, 114, 141);
    s.part(2001, "-KM1", (24, 72));
    s.part(2001, "-KM2", (66, 72));
    s.phases(24, 48, 72);
    s.phases(24, 84, 114);
    // Em baixo de KM2 trocam-se a primeira e a terceira fases.
    for (k, x) in [24, 30, 36].into_iter().enumerate() {
        let k = k as i32;
        s.wire(
            PHASE,
            &[(x, 54 + 3 * k), (x + 42, 54 + 3 * k), (x + 42, 72)],
        );
        let to = 60 - x;
        s.wire(
            PHASE,
            &[(x + 42, 84), (x + 42, 96 + 3 * k), (to, 96 + 3 * k)],
        );
    }

    let (x, back) = (120, 180);
    s.control_feed(x);
    s.contact(8001, "-S0", (x, 72), ["11", "12"]);
    s.wire(PHASE, &[(x, 63), (x, 72)]);
    s.wire(PHASE, &[(x, 84), (x, 96)]);
    s.wire(PHASE, &[(x, 90), (back + 21, 90), (back + 21, 96)]);
    s.wire(PHASE, &[(x + 21, 90), (x + 21, 96)]);
    s.wire(PHASE, &[(back, 90), (back, 96)]);
    for (x, button, own, other) in [(x, "-S1", "-KM1", "-KM2"), (back, "-S2", "-KM2", "-KM1")] {
        s.contact(8000, button, (x, 96), ["13", "14"]);
        s.contact(7000, own, (x + 21, 96), ["13", "14"]);
        s.contact(7001, other, (x, 126), ["21", "22"]);
        s.part(9000, own, (x, 150));
        s.wire(PHASE, &[(x, 108), (x, 126)]);
        s.wire(PHASE, &[(x + 21, 108), (x + 21, 117), (x, 117)]);
        s.wire(PHASE, &[(x, 138), (x, 150)]);
    }
    s.wire(NEUTRAL, &[(x, 162), (x, 177)]);
    s.wire(NEUTRAL, &[(back, 162), (back, 171), (x, 171)]);
    s.below(3001, "-X3", (x, 177));
    s.done(
        "Inversão de marcha",
        MOTORS,
        "Motor trifásico nos dois sentidos, com dois contatores que não entram ao mesmo tempo. S1 e S2 escolhem o sentido e S0 para.",
    )
}

fn star_delta() -> Circuit {
    let mut s = Sketch::default();
    motor_branch(&mut s, 1001, 102, 129);
    s.part(2001, "-KM1", (24, 78));
    s.part(2001, "-KM2", (66, 78));
    s.part(2001, "-KM3", (99, 129));
    s.phases(24, 48, 78);
    s.phases(24, 90, 102);
    for k in 0..3 {
        let x = 24 + 6 * k;
        // Triângulo: cada fase vai também ao fim do enrolamento anterior.
        s.wire(
            PHASE,
            &[(x, 57 + 3 * k), (x + 42, 57 + 3 * k), (x + 42, 78)],
        );
        let row = 171 - 3 * k;
        s.wire(PHASE, &[(x + 42, 90), (x + 42, row)]);
        s.wire(PHASE, &[(x, 153), (x, row), (x + 75, row), (x + 75, 141)]);
        // Estrela: os três fins unidos.
        s.wire(PHASE, &[(x + 75, 129), (x + 75, 120)]);
    }
    s.wire(PHASE, &[(99, 120), (111, 120)]);

    let (x, timer, star, delta) = (156, 198, 228, 258);
    s.control_feed(x);
    s.contact(8001, "-S0", (x, 72), ["11", "12"]);
    s.contact(8000, "-S1", (x, 96), ["13", "14"]);
    s.contact(7000, "-KM1", (x + 21, 96), ["13", "14"]);
    s.wire(PHASE, &[(x, 63), (x, 72)]);
    s.wire(PHASE, &[(x, 84), (x, 96)]);
    s.wire(PHASE, &[(x, 90), (x + 21, 90), (x + 21, 96)]);
    s.wire(PHASE, &[(x, 108), (x, 168)]);
    s.wire(PHASE, &[(x + 21, 108), (x + 21, 117)]);
    s.wire(PHASE, &[(x, 117), (delta, 117), (delta, 126)]);
    s.wire(PHASE, &[(timer, 117), (timer, 168)]);
    s.wire(PHASE, &[(star, 117), (star, 126)]);
    s.part(9000, "-KM1", (x, 168));
    let clock = s.part(9004, "-KT1", (timer, 168));
    crate::editing::properties::apply(clock, crate::editing::properties::Change::TimerSeconds(5.0));
    for (x, tipo, pins, lock, own) in [
        (star, 7005, ["55", "56"], "-KM2", "-KM3"),
        (delta, 7004, ["67", "68"], "-KM3", "-KM2"),
    ] {
        s.contact(tipo, "-KT1", (x, 126), pins);
        s.contact(7001, lock, (x, 147), ["21", "22"]);
        s.part(9000, own, (x, 168));
        s.wire(PHASE, &[(x, 138), (x, 147)]);
        s.wire(PHASE, &[(x, 159), (x, 168)]);
    }
    s.wire(NEUTRAL, &[(x, 180), (x, 195)]);
    s.wire(NEUTRAL, &[(x, 189), (delta, 189), (delta, 180)]);
    for x in [timer, star] {
        s.wire(NEUTRAL, &[(x, 180), (x, 189)]);
    }
    s.below(3001, "-X3", (x, 195));
    s.done(
        "Partida estrela-triângulo",
        MOTORS,
        "Motor de seis bornes que arranca em estrela e passa a triângulo ao fim do tempo de KT1. S1 liga e S0 desliga.",
    )
}

fn start_stop() -> Circuit {
    let mut s = Sketch::default();
    let (x, aside) = (36, 57);
    s.part(3008, "+24V", (x, 24));
    s.contact(8001, "-S0", (x, 36), ["11", "12"]);
    s.contact(8000, "-S1", (x, 60), ["13", "14"]);
    s.contact(7000, "-KM1", (aside, 60), ["13", "14"]);
    s.part(9000, "-KM1", (x, 90));
    s.part(9008, "-H1", (aside, 90));
    s.wire(PHASE, &[(x, 24), (x, 36)]);
    s.wire(PHASE, &[(x, 48), (x, 60)]);
    s.wire(PHASE, &[(x, 54), (aside, 54), (aside, 60)]);
    s.wire(PHASE, &[(x, 72), (x, 90)]);
    s.wire(PHASE, &[(x, 81), (aside, 81)]);
    s.wire(PHASE, &[(aside, 72), (aside, 90)]);
    s.wire(PHASE, &[(x, 102), (x, 117)]);
    s.wire(PHASE, &[(aside, 102), (aside, 111), (x, 111)]);
    s.below(3009, "0V", (x, 117));
    s.done(
        "Liga e desliga com selo",
        CONTROL,
        "Comando em 24 V: S1 liga KM1, que se mantém ligado pelo contato dele, e S0 desliga. H1 acende com KM1.",
    )
}

/// Cilindro e válvula por baixo dele, com as saídas da válvula em `left` e `right`.
fn cylinder_over_valve(s: &mut Sketch, left: Point, right: Point) {
    s.wire(TUBO, &[(36, 36), (36, 57), (left.0, 57), left]);
    s.wire(TUBO, &[(51, 36), (51, 57), (right.0, 57), right]);
}

fn manual_cylinder() -> Circuit {
    let mut s = Sketch::default();
    s.fluid("PAL2", "1A1", (36, 36), ["", ""]);
    s.fluid("PVWM8", "1V1", (42, 69), ["", ""]);
    s.fluid("PPE1", "0Z1", (42, 96), ["", ""]);
    cylinder_over_valve(&mut s, (39, 69), (45, 69));
    s.wire(TUBO, &[(42, 78), (42, 96)]);
    s.done(
        "Cilindro com válvula manual",
        AIR,
        "Cilindro de duplo efeito comandado à mão por uma válvula 5/2.",
    )
}

fn automatic_cycle() -> Circuit {
    let mut s = Sketch::default();
    s.fluid("PAL2", "1A1", (36, 36), ["1S1", "1S2"]);
    s.fluid("PVWE3", "1V1", (42, 69), ["1Y1", "1Y2"]);
    s.fluid("PPE1", "0Z1", (45, 96), ["", ""]);
    cylinder_over_valve(&mut s, (42, 69), (48, 69));
    s.wire(TUBO, &[(45, 78), (45, 96)]);

    let (x, both, back) = (108, 132, 168);
    s.part(3008, "+24V", (x, 24));
    s.contact(8000, "-S1", (x, 42), ["13", "14"]);
    s.contact(8008, "-S2", (both, 42), ["13", "14"]);
    s.contact(8012, "1S1", (x, 72), ["13", "14"]);
    s.contact(8012, "1S2", (back, 72), ["13", "14"]);
    s.part(9003, "1Y1", (x, 102));
    s.part(9003, "1Y2", (back, 102));
    s.wire(PHASE, &[(x, 24), (x, 42)]);
    s.wire(PHASE, &[(x, 33), (back, 33), (back, 72)]);
    s.wire(PHASE, &[(both, 33), (both, 42)]);
    s.wire(PHASE, &[(x, 54), (x, 72)]);
    s.wire(PHASE, &[(both, 54), (both, 63), (x, 63)]);
    s.wire(PHASE, &[(x, 84), (x, 102)]);
    s.wire(PHASE, &[(back, 84), (back, 102)]);
    s.wire(PHASE, &[(x, 114), (x, 132)]);
    s.wire(PHASE, &[(back, 114), (back, 123), (x, 123)]);
    s.below(3009, "0V", (x, 132));
    s.done(
        "Ciclo automático de um cilindro",
        AIR,
        "O cilindro avança e recua sozinho, comandado pelos fins de curso 1S1 e 1S2. S1 faz um ciclo e S2 repete-o enquanto estiver ligada.",
    )
}

fn hydraulic_cylinder() -> Circuit {
    let mut s = Sketch::default();
    let cylinder = s.fluid("HCILD", "1A1", (36, 36), ["", ""]);
    params::set(cylinder, params::actuators::BORE, "40");
    params::set(cylinder, params::actuators::ROD_DIAMETER, "25");
    s.fluid("HV43C", "1V1", (36, 69), ["1Y1", "1Y2"]);
    let pump = s.fluid("HBOMB", "0P1", (36, 126), ["", ""]);
    // 10 l/min.
    params::set(pump, params::actuators::DISPLACEMENT, "7.6");
    s.fluid("HLIMP", "0V1", (78, 117), ["", ""]);
    s.fluid("HMANO", "0Z2", (102, 108), ["", ""]);
    // O mesmo reservatório, desenhado em cada retorno.
    for at in [(36, 150), (54, 93), (78, 150)] {
        s.fluid("HTANQ", "0Z1", at, ["", ""]);
    }
    s.oil(&[(36, 36), (36, 69)]);
    s.oil(&[(51, 36), (51, 57), (39, 57), (39, 69)]);
    s.oil(&[(39, 78), (39, 87), (54, 87), (54, 93)]);
    s.oil(&[(36, 78), (36, 126)]);
    s.oil(&[(36, 108), (102, 108)]);
    s.oil(&[(78, 108), (78, 117)]);
    s.oil(&[(78, 126), (78, 150)]);
    s.oil(&[(36, 135), (36, 150)]);

    let (x, back) = (150, 192);
    s.part(3008, "+24V", (x, 24));
    s.wire(PHASE, &[(x, 24), (x, 42)]);
    s.wire(PHASE, &[(x, 33), (back, 33), (back, 42)]);
    for (x, own, other, coil) in [(x, "-S1", "-S2", "1Y1"), (back, "-S2", "-S1", "1Y2")] {
        s.contact(8000, own, (x, 42), ["13", "14"]);
        s.contact(8001, other, (x, 66), ["21", "22"]);
        s.part(9003, coil, (x, 96));
        s.wire(PHASE, &[(x, 54), (x, 66)]);
        s.wire(PHASE, &[(x, 78), (x, 96)]);
    }
    s.wire(PHASE, &[(x, 108), (x, 126)]);
    s.wire(PHASE, &[(back, 108), (back, 117), (x, 117)]);
    s.below(3009, "0V", (x, 126));
    s.done(
        "Cilindro hidráulico com válvula 4/3",
        OIL,
        "Central com bomba, limitadora de pressão e manômetro, e um cilindro de duplo efeito. S1 avança e S2 recua enquanto se carrega.",
    )
}
