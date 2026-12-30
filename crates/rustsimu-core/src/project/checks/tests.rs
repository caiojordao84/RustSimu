mod fluids;

use super::*;
use crate::model::SchematicDocument;
use crate::project::wires::pin_name;

const PT: AppLanguage = AppLanguage::Pt;
const FEED_3P: i32 = 3004;
const PLUS: i32 = 3008;
const MINUS: i32 = 3009;
const COIL: i32 = 9000;
const NO: i32 = 7000;
const LAMP: i32 = 9008;

/// Uma folha onde as peças se ligam borne a borne.
#[derive(Default)]
struct Drawing(SchematicDocument);

impl Drawing {
    fn put(&mut self, tipo: i32, at: (i32, i32), tag: &str) -> i32 {
        let id = self.0.items.len() as i32 + 1;
        let symbol = crate::symbols::find_symbol(tipo).unwrap();
        let mut item = symbol.instantiate(id, at.0, at.1, 0);
        item.tag = tag.into();
        self.0.items.push(item);
        id
    }

    fn fluid(&mut self, class: &str, at: (i32, i32), tag: &str) -> i32 {
        let id = self.put(COIL, at, tag);
        let item = self.item(id);
        item.tipo = 0;
        item.pins = Default::default();
        item.symbol_id = Some(class.into());
        id
    }

    fn item(&mut self, id: i32) -> &mut SchematicItem {
        self.0.items.iter_mut().find(|i| i.id == id).unwrap()
    }

    fn pin(&mut self, id: i32, name: &str) -> (i32, i32) {
        let item = self.item(id).clone();
        let points = crate::sim::graph::item_pin_points(&item);
        let mut names = (0..points.len()).map(|p| pin_name(&item, p));
        let found = names.position(|n| n == name);
        points[found.unwrap_or_else(|| panic!("{}: borne {name}", item.tag))]
    }

    fn wire(&mut self, a: (i32, i32), b: (i32, i32)) -> i32 {
        let id = self.0.items.len() as i32 + 1;
        let wire = SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1);
        self.0.items.push(wire);
        id
    }

    fn join(&mut self, a: (i32, &str), b: (i32, &str)) {
        let (a, b) = (self.pin(a.0, a.1), self.pin(b.0, b.1));
        self.wire(a, b);
    }

    /// Liga um borne a todos os outros com o mesmo nome, por uma referência.
    fn name(&mut self, id: i32, pin: &str, name: &str) {
        let at = self.pin(id, pin);
        let id = self.wire(at, at);
        let reference = self.item(id);
        reference.tipo = 4013;
        reference.tag = name.into();
    }

    fn found(&self) -> Vec<(Kind, i32, String)> {
        found(&[self])
    }
}

fn found(sheets: &[&Drawing]) -> Vec<(Kind, i32, String)> {
    let pages: Vec<ProjectPage> = (sheets.iter())
        .map(|d| ProjectPage::new(0, "Folha", d.0.clone()))
        .collect();
    let all = inspect(PT, &pages);
    all.into_iter()
        .map(|f| (f.kind, f.item, f.detail))
        .collect()
}

/// Um contacto a comandar uma bobina entre o + e o −.
fn command() -> (Drawing, [i32; 4]) {
    let mut d = Drawing::default();
    let plus = d.put(PLUS, (60, 20), "-X");
    let contact = d.put(NO, (60, 60), "-KM1");
    let coil = d.put(COIL, (60, 100), "-KM1");
    let minus = d.put(MINUS, (60, 140), "-X");
    d.join((plus, "+"), (contact, "13"));
    d.join((contact, "14"), (coil, "A1"));
    d.join((coil, "A2"), (minus, "-"));
    (d, [plus, contact, coil, minus])
}

#[test]
fn um_esquema_certo_nao_tem_avisos() {
    assert_eq!(command().0.found(), []);
    assert_eq!(found(&[]), []);
}

#[test]
fn bornes_por_ligar_e_pecas_soltas() {
    let (mut d, [_, _, coil, _]) = command();
    let lamp = d.put(LAMP, (120, 100), "-H1");
    let alone = d.put(LAMP, (160, 100), "-H2");
    d.join((coil, "A1"), (lamp, "X1"));
    assert_eq!(
        d.found(),
        [
            (Kind::OpenPins, lamp, "Por ligar: X2".into()),
            (Kind::Unlinked, alone, String::new()),
        ]
    );
}

#[test]
fn de_um_comutador_basta_uma_saida_e_um_polo_pode_ficar_de_reserva() {
    let (mut d, [plus, _, coil, _]) = command();
    let switch = d.put(8011, (120, 60), "-S1");
    d.join((plus, "+"), (switch, "11"));
    let open = "Por ligar: 12, 14".to_string();
    assert_eq!(d.found(), [(Kind::OpenPins, switch, open)]);
    d.join((switch, "14"), (coil, "A1"));
    assert_eq!(d.found(), []);

    // Um contactor de três polos com um só em uso.
    let poles = d.put(2001, (200, 60), "-KM1");
    d.join((plus, "+"), (poles, "1"));
    let half = "Por ligar: 2".to_string();
    assert_eq!(d.found(), [(Kind::OpenPins, poles, half)]);
    d.join((poles, "2"), (coil, "A1"));
    assert_eq!(d.found(), []);
}

#[test]
fn um_fio_por_acabar_e_diferente_de_uma_barra() {
    let (mut d, [plus, contact, ..]) = command();
    let from = d.pin(plus, "+");
    // A barra passa da derivação para o contacto.
    d.wire(from, (from.0 + 90, from.1));
    d.wire((from.0 + 60, from.1), (from.0 + 60, from.1 + 20));
    let stub = d.0.items.len() as i32;
    assert_eq!(d.found(), [(Kind::LooseWire, stub, String::new())]);
    d.0.items.pop();

    // Uma ponta que passa um pouco do borne continua ligada a ele.
    let (x, y) = d.pin(contact, "13");
    d.wire((x, y - 3), (x, y + 3));
    assert_eq!(d.found(), []);

    // Um fio sem nada em nenhuma ponta conta uma vez, mesmo com uma esquina.
    let first = d.wire((200, 200), (220, 200));
    d.wire((220, 200), (220, 230));
    let nothing = "Sem nada em nenhuma ponta".to_string();
    let loose = d.found();
    assert_eq!(loose.len(), 1);
    assert_eq!((loose[0].0, &loose[0].2), (Kind::LooseWire, &nothing));
    assert!([first, first + 1].contains(&loose[0].1));
}

#[test]
fn contactos_e_bobinas_encontram_se_pela_tag_em_todas_as_folhas() {
    let (mut d, [_, contact, coil, _]) = command();
    d.item(contact).tag = "-km2".into();
    let found_here = d.found();
    let missing = "Nenhuma bobina tem esta TAG".to_string();
    let idle = "Nenhum contato tem esta TAG".to_string();
    assert_eq!(
        found_here,
        [
            (Kind::OrphanContact, contact, missing),
            (Kind::IdleCoil, coil, idle.clone()),
        ]
    );
    // Noutra folha, sem ligar às maiúsculas.
    let (mut other, [_, _, other_coil, _]) = command();
    other.item(other_coil).tag = "-KM2".into();
    assert_eq!(found(&[&d, &other]), []);

    // O contacto do relé térmico procura o relé, e o disjuntor-motor também serve.
    let (mut d, [_, contact, coil, _]) = command();
    d.item(coil).tag = "-Y1".into();
    d.item(contact).tipo = 8017;
    d.item(contact).tag = "-F1".into();
    let missing = "Nenhum relé térmico tem esta TAG".to_string();
    assert_eq!(d.found(), [(Kind::OrphanContact, contact, missing)]);
    let q = d.put(6003, (200, 60), "-F1");
    assert_eq!(d.found(), [(Kind::Unlinked, q, String::new())]);
}

/// O curso de um atuador fecha contactos sem nenhuma bobina.
#[test]
fn um_fim_de_curso_de_um_atuador_tem_quem_o_acione() {
    use crate::symbols::config::{apply_native_actuator_config, parse_native_actuator_config};
    let (mut d, [_, contact, _, _]) = command();
    d.item(contact).tag = "-1S3".into();
    let missing = |d: &Drawing| d.found().iter().any(|f| f.0 == Kind::OrphanContact);
    assert!(missing(&d));
    let part = d.put(10506, (300, 90), "-1A1");
    assert!(missing(&d), "a garra não diz que contacto fecha");
    let mut config = parse_native_actuator_config(d.item(part));
    config.fc_mid_tag = "-1s3".into();
    apply_native_actuator_config(d.item(part), &config);
    assert!(!missing(&d));

    let (mut d, [_, contact, _, _]) = command();
    d.item(contact).tag = "-1S1".into();
    let cylinder = d.fluid("PAL2", (300, 90), "-1A1");
    assert!(missing(&d));
    d.item(cylinder).set_fluid_links("-1S1", "");
    assert!(!missing(&d));
}

#[test]
fn curtos_na_alimentacao_e_nas_pecas() {
    let (mut d, [plus, contact, coil, minus]) = command();
    d.join((contact, "13"), (contact, "14"));
    let both = "No mesmo fio: 13, 14".to_string();
    assert_eq!(d.found(), [(Kind::Bridged, contact, both)]);
    d.0.items.pop();
    d.join((coil, "A1"), (coil, "A2"));
    let both = "No mesmo fio: A1, A2".to_string();
    assert_eq!(d.found(), [(Kind::Bridged, coil, both)]);
    d.0.items.pop();

    // Por fora, para não passar por cima dos outros bornes.
    let (from, to) = (d.pin(plus, "+"), d.pin(minus, "-"));
    d.wire(from, (20, 80));
    d.wire((20, 80), to);
    let short = (Kind::Short, minus, "No mesmo fio: +, −".to_string());
    assert_eq!(d.found(), [short]);
    d.0.items.truncate(d.0.items.len() - 2);
    // O negativo ligado à terra é normal; uma fase não.
    let earth = d.put(3002, (120, 140), "-X");
    d.join((minus, "-"), (earth, "PE"));
    assert_eq!(d.found(), []);
    let feed = d.put(FEED_3P, (200, 20), "-X");
    d.join((feed, "L2"), (earth, "PE"));
    let short = d.found();
    assert_eq!(short.len(), 1);
    assert_eq!(short[0].0, Kind::Short);
}

#[test]
fn um_circuito_sem_as_duas_linhas_da_um_so_aviso() {
    let mut d = Drawing::default();
    let contact = d.put(NO, (60, 60), "-KM1");
    let coil = d.put(COIL, (60, 100), "-KM1");
    let lamp = d.put(LAMP, (120, 100), "-H1");
    d.join((contact, "13"), (contact, "13"));
    d.join((contact, "14"), (coil, "A1"));
    d.join((coil, "A1"), (lamp, "X1"));
    d.join((coil, "A2"), (lamp, "X2"));
    let spare = d.put(NO, (120, 60), "-KM1");
    d.join((contact, "13"), (spare, "13"));
    d.join((spare, "14"), (lamp, "X1"));
    let none = "Não chega nenhuma linha · 2 peças".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, coil, none)]);
    let minus = d.put(MINUS, (60, 140), "-X");
    d.join((coil, "A2"), (minus, "-"));
    let half = "Só chega: − · 2 peças".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, coil, half)]);
    // Passa pelos contactos como se estivessem fechados.
    let plus = d.put(PLUS, (120, 20), "-X");
    d.join((plus, "+"), (spare, "13"));
    assert_eq!(d.found(), []);
    // O mesmo lado da alimentação nas duas pontas também não liga nada.
    let other = d.put(LAMP, (180, 100), "-H2");
    d.join((lamp, "X2"), (other, "X2"));
    let (a, b) = (d.pin(other, "X1"), d.pin(minus, "-"));
    d.wire(a, (220, a.1));
    d.wire((220, a.1), (220, b.1 + 30));
    d.wire((220, b.1 + 30), b);
    let found = d.found();
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[1], (Kind::Unfed, other, "Só chega: −".into()));
    assert_eq!(found[0].0, Kind::Bridged);
}

#[test]
fn a_um_motor_falta_uma_fase_ou_a_terra() {
    let mut d = Drawing::default();
    let feed = d.put(3005, (60, 20), "-X");
    for line in ["L1", "L2", "L3", "PE"] {
        d.name(feed, line, line);
    }
    let motors = [
        d.put(1000, (60, 100), "-M1"),
        d.put(1000, (160, 100), "-M2"),
    ];
    for motor in motors {
        for (pin, line) in [("U1", "L1"), ("V1", "L2"), ("W1", "l9"), ("PE", "PE")] {
            d.name(motor, pin, line);
        }
    }
    let alone = |id: i32| (Kind::LoneReference, id, String::new());
    // A L3 da alimentação ficou sem ninguém.
    let text = "Nenhuma linha chega ao borne W1 · 2 peças".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, motors[0], text), alone(4)]);
    for item in &mut d.0.items {
        if item.tag == "l9" {
            item.tag = "L3".into();
        }
    }
    assert_eq!(d.found(), []);

    // O ponto da estrela não tem linha, e está certo.
    let star = d.put(1001, (260, 100), "-M3");
    let ends = [("U1", "L1"), ("V1", "L2"), ("W1", "L3"), ("PE", "PE")];
    let point = [("U2", "Y"), ("V2", "Y"), ("W2", "Y")];
    for (pin, line) in ends.into_iter().chain(point) {
        d.name(star, pin, line);
    }
    assert_eq!(d.found(), []);
}

#[test]
fn um_curto_ve_se_atraves_de_uma_referencia() {
    let side = |tipo: i32, pin: &str| {
        let mut d = Drawing::default();
        let feed = d.put(tipo, (60, 20), "-X");
        let at = d.pin(feed, pin);
        d.wire(at, (at.0, at.1 + 40));
        let id = d.wire((0, 0), (0, 0));
        let reference = d.item(id);
        reference.tipo = 4013;
        reference.tag = "a1".into();
        (reference.x1, reference.y1) = (at.0, at.1 + 40);
        (d, id)
    };
    let (a, reference) = side(3000, "L");
    let alone = (Kind::LoneReference, reference, String::new());
    assert_eq!(a.found(), [alone]);
    let (b, _) = side(3000, "L");
    assert_eq!(found(&[&a, &b]), []);
    let (n, _) = side(3001, "N");
    let short = found(&[&a, &n]);
    assert_eq!(short.len(), 1);
    assert_eq!(short[0].2, "No mesmo fio: L1, N");
    let (mut unnamed, id) = side(3000, "L");
    unnamed.item(id).tag.clear();
    let nameless = (Kind::LoneReference, id, "Sem nome".to_string());
    assert_eq!(unnamed.found(), [nameless]);
}

#[test]
fn numeros_de_borne_pecas_sobrepostas_e_sem_tag() {
    let (mut d, [_, contact, coil, _]) = command();
    // Dois bornes encostados à linha da bobina, na mesma régua.
    let a1 = d.pin(coil, "A1");
    let mut terminals = [0; 2];
    for (k, id) in terminals.iter_mut().enumerate() {
        *id = d.put(4011, (120 + 40 * k as i32, 90), "-X1");
        d.item(*id).pins[0] = "7".into();
        d.item(*id).pins[1] = "7".into();
        let at = d.pin(*id, "7");
        d.wire(a1, at);
    }
    let twice = "Borne 7: 2 vezes".to_string();
    assert_eq!(d.found(), [(Kind::RepeatedTerminal, terminals[1], twice)]);
    d.item(terminals[1]).tag = "-X2".into();
    assert_eq!(d.found(), []);

    // A TAG repetida não dá aviso; a mesma peça duas vezes no mesmo sítio, sim.
    let second = d.put(COIL, (200, 100), "-KM1");
    d.join((coil, "A1"), (second, "A1"));
    d.join((coil, "A2"), (second, "A2"));
    assert_eq!(d.found(), []);
    let mut copy = d.item(contact).clone();
    copy.id = 900;
    d.0.items.push(copy);
    assert_eq!(d.found(), [(Kind::Stacked, 900, String::new())]);
    d.0.items.pop();
    d.item(second).tag = " ".into();
    assert_eq!(d.found(), [(Kind::NoTag, second, String::new())]);
}

/// A folha elétrica com a bobina de cada solenoide.
fn coils(tags: &[&str]) -> Drawing {
    let mut d = Drawing::default();
    let plus = d.put(PLUS, (20, 20), "-X");
    let minus = d.put(MINUS, (20, 140), "-X");
    for (k, tag) in tags.iter().enumerate() {
        let coil = d.put(9003, (60 + 40 * k as i32, 80), tag);
        d.join((plus, "+"), (coil, "A1"));
        d.join((coil, "A2"), (minus, "-"));
    }
    d
}

#[test]
fn os_erros_vem_primeiro_e_todos_os_tipos_tem_traducao() {
    let kinds = [
        Kind::Short,
        Kind::Vented,
        Kind::Mixed,
        Kind::Bridged,
        Kind::Unfed,
        Kind::LooseWire,
        Kind::OrphanContact,
        Kind::LoneReference,
        Kind::OpenPins,
        Kind::Unlinked,
        Kind::RepeatedTerminal,
        Kind::Stacked,
        Kind::NoTag,
        Kind::IdleCoil,
        Kind::IdleSolenoid,
    ];
    assert!(kinds.is_sorted());
    assert!(kinds.is_sorted_by_key(|k| !k.is_error()));
    for kind in kinds {
        assert_ne!(AppLanguage::En.tr(kind.label()), kind.label(), "{kind:?}");
    }
}
