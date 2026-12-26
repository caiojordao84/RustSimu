//! O ar e o óleo do projeto: ramais a que não chega nada, pressão que vai direta ao escape, tubos
//! com os dois meios e solenoides que nenhuma bobina comanda.
//!
//! As peças e as suas vias são as da simulação ([`rebuild_motor`]). Segue-se o ar com todas as
//! válvulas em todas as posições: só conta o que nunca pode chegar.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use fluidos::contrato::Valvula;
use fluidos::motor::{Dispositivo, MotorFluidos, Porta};
use fluidos::oleo::PecaOleo;

use super::sheet::{Joined, Part, Sheet};
use super::{Kind, Report};
use crate::model::SchematicItem;
use crate::sim::fluids::{expected_coil, rebuild_motor, solenoid_count, solenoid_on};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::{atuadores, hidraulica, valvulas_ar};
use crate::symbols::ApparatusRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Medium {
    Air,
    Oil,
    /// A aspiração de uma bomba, que vem do reservatório e não de uma bomba.
    Suction,
    Vacuum,
}

impl Medium {
    fn missing(self) -> &'static str {
        match self {
            Self::Air => "Não chega ar à via {}",
            Self::Oil | Self::Suction => "Não chega óleo à via {}",
            Self::Vacuum => "Não chega vácuo à via {}",
        }
    }
}

/// O borne de uma peça: a folha, a peça e o borne.
type Pin = (usize, usize, usize);

/// O que uma peça faz com o que lhe chega.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use {
    /// A alimentação de uma válvula, que se mostra antes do que ela alimenta.
    Supply,
    /// Uma câmara, um piloto ou uma entrada.
    Input,
    /// Um pressostato, que também pode estar no retorno.
    Sensor,
    /// Um lado de um cilindro ou de um motor, e a rede do outro: basta que chegue por um deles.
    Side(usize),
}

/// Uma via por onde uma peça tem de receber ar ou óleo.
struct Need {
    at: usize,
    pin: Pin,
    medium: Medium,
    role: Use,
}

/// O borne de um rolete ou de um apalpador (`12`): é onde a peça lhe toca, e não leva ar.
pub(super) fn is_roller(class: &str, port: &str) -> bool {
    (class.starts_with("PVWM") || class == "PSG1") && port.len() == 2
}

/// O circuito de todas as folhas. As ligações ficam em índices de [`Joined`], com as vias que o
/// desenho não mostra a seguir às redes das folhas.
struct Circuit<'a> {
    sheets: &'a [Sheet<'a>],
    nets: Joined,
    hidden: HashMap<(usize, u32), usize>,
    /// Por onde passa, de um lado para o outro e, se for o caso, também ao contrário.
    passes: Vec<(usize, usize, bool)>,
    needs: Vec<Need>,
    sources: Vec<(usize, Pin)>,
    vacuum: Vec<usize>,
    /// Escapes e reservatórios.
    drains: Vec<(usize, Pin)>,
    tanks: Vec<usize>,
    /// Saídas para onde uma válvula de ar manda o que recebe na via 1.
    outlets: Vec<(usize, Pin)>,
    /// Bornes de peças que não se sabe o que fazem.
    unknown: Vec<usize>,
    /// Os bornes com ar (`false`) ou com óleo.
    media: Vec<(usize, Pin, bool)>,
}

pub(super) fn inspect(sheets: &[Sheet], nets: Joined, loose: &[(usize, usize)], out: &mut Report) {
    solenoids(sheets, out);
    let mut circuit = Circuit::of(sheets, nets);
    if circuit.media.is_empty() {
        return;
    }
    circuit.mixed(out);
    circuit.vented(out);
    circuit.starved(loose, out);
}

impl<'a> Circuit<'a> {
    fn of(sheets: &'a [Sheet<'a>], nets: Joined) -> Self {
        let mut out = Self {
            sheets,
            nets,
            hidden: HashMap::new(),
            passes: Vec::new(),
            needs: Vec::new(),
            sources: Vec::new(),
            vacuum: Vec::new(),
            drains: Vec::new(),
            tanks: Vec::new(),
            outlets: Vec::new(),
            unknown: Vec::new(),
            media: Vec::new(),
        };
        for (s, sheet) in sheets.iter().enumerate() {
            let by_id: HashMap<u32, usize> = (sheet.parts.iter().enumerate())
                .map(|(p, part)| (sheet.items[part.index].id as u32, p))
                .collect();
            let motor = rebuild_motor(sheet.items, &sheet.list.graph, &MotorFluidos::novo());
            for &(a, b) in &motor.tubos {
                let (a, b) = (out.zone(s, a), out.zone(s, b));
                crate::project::wires::union(&mut out.nets.parent, a, b);
            }
            let mut known: HashSet<usize> = HashSet::new();
            // O escape rápido solta o ar pela mesma via por onde o entrega.
            let quick: HashSet<(u32, u32)> = (motor.dispositivos.iter())
                .filter_map(|d| match d {
                    Dispositivo::Retencao { id, saida, .. } => Some((*id, *saida)),
                    _ => None,
                })
                .collect();
            for device in &motor.dispositivos {
                let id = air_id(device);
                let Some(&p) = by_id.get(&id) else { continue };
                known.insert(p);
                out.air(s, p, device, &quick);
            }
            for device in &motor.oleo {
                let Some(&p) = by_id.get(&device.id()) else {
                    continue;
                };
                known.insert(p);
                out.oil(s, p, device);
            }
            for (p, part) in sheet.parts.iter().enumerate() {
                if !known.contains(&p) {
                    out.other_part(s, p, part);
                }
            }
        }
        out
    }

    /// A rede de um nó da simulação de uma folha; os que o desenho não mostra têm uma só deles.
    fn zone(&mut self, s: usize, node: u32) -> usize {
        let net = &self.sheets[s].list.net;
        match net.get(node as usize) {
            Some(&net) => self.nets.start[s] + net,
            None => *self.hidden.entry((s, node)).or_insert_with(|| {
                let next = self.nets.parent.len();
                self.nets.parent.push(next);
                next
            }),
        }
    }

    fn root(&mut self, at: usize) -> usize {
        crate::project::wires::find(&mut self.nets.parent, at)
    }

    /// O borne da peça que está neste nó.
    fn pin(&self, s: usize, p: usize, node: u32) -> Option<Pin> {
        let nodes = &self.sheets[s].parts[p].nodes;
        let pin = nodes.iter().position(|&n| n == node as usize)?;
        Some((s, p, pin))
    }

    fn item(&self, (s, p, _): Pin) -> &'a SchematicItem {
        &self.sheets[s].items[self.sheets[s].parts[p].index]
    }

    /// Uma via por ligar já tem o seu aviso.
    fn need(&mut self, s: usize, p: usize, node: u32, medium: Medium, role: Use) {
        let linked = &self.sheets[s].parts[p].linked;
        let Some(pin) = self.pin(s, p, node).filter(|pin| linked[pin.2]) else {
            return;
        };
        let at = self.zone(s, node);
        let oil = matches!(medium, Medium::Oil | Medium::Suction);
        self.media.push((at, pin, oil));
        self.needs.push(Need {
            at,
            pin,
            medium,
            role,
        });
    }

    /// As duas vias de um cilindro ou de um motor.
    fn sides(&mut self, s: usize, p: usize, a: u32, b: u32, medium: Medium) {
        let (at_a, at_b) = (self.zone(s, a), self.zone(s, b));
        self.need(s, p, a, medium, Use::Side(at_b));
        self.need(s, p, b, medium, Use::Side(at_a));
    }

    fn pass(&mut self, s: usize, from: u32, to: u32, both: bool) {
        let (from, to) = (self.zone(s, from), self.zone(s, to));
        self.passes.push((from, to, both));
    }

    fn drain(&mut self, s: usize, p: usize, node: u32) {
        // Um escape que não aparece no desenho não se liga a nada.
        if let Some(pin) = self.pin(s, p, node) {
            let at = self.zone(s, node);
            self.drains.push((at, pin));
        }
    }

    fn source(&mut self, s: usize, p: usize, node: u32, oil: bool) {
        if let Some(pin) = self.pin(s, p, node) {
            let at = self.zone(s, node);
            self.sources.push((at, pin));
            self.media.push((at, pin, oil));
        }
    }

    /// Uma válvula: liga as vias que alguma posição liga, e precisa da alimentação e dos pilotos.
    fn valve(&mut self, s: usize, p: usize, valve: &Valvula, ports: &[Porta], medium: Medium) {
        let node = |name: &str| ports.iter().find(|p| p.nome == name).map(|p| p.no);
        let supply = |name: &str| matches!(name, "1" | "P");
        for pair in valve.todos_os_pares() {
            let (Some(a), Some(b)) = (node(&pair.a), node(&pair.b)) else {
                continue;
            };
            self.pass(s, a, b, true);
            if medium == Medium::Air && supply(&pair.a) != supply(&pair.b) {
                let outlet = if supply(&pair.a) { b } else { a };
                if let Some(pin) = self.pin(s, p, outlet) {
                    let at = self.zone(s, outlet);
                    self.outlets.push((at, pin));
                }
            }
        }
        for port in ports.iter().filter(|p| supply(&p.nome)) {
            self.need(s, p, port.no, medium, Use::Supply);
        }
        // Os bornes que não são vias da válvula são os dos pilotos.
        let class = fluidsim_class_of(self.item((s, p, 0))).unwrap_or_default();
        let part = &self.sheets[s].parts[p];
        for (&node, name) in part.nodes.iter().zip(&part.names) {
            let way = ports.iter().any(|p| p.no as usize == node);
            if !way && !is_roller(&class, name.trim()) {
                self.need(s, p, node as u32, medium, Use::Input);
            }
        }
    }

    fn air(&mut self, s: usize, p: usize, device: &Dispositivo, quick: &HashSet<(u32, u32)>) {
        use Dispositivo as D;
        use Medium::Air;
        match device {
            D::Fonte { no, .. } => {
                self.source(s, p, *no, false);
                // Uma unidade de conservação recebe de um lado o que entrega do outro; numa
                // reguladora desenhada como fonte, a outra via é a saída.
                let regulates = fluidsim_class_of(self.item((s, p, 0))).as_deref() == Some("PRV");
                for node in self.sheets[s].parts[p].nodes.clone() {
                    match node as u32 {
                        node if node == *no => {}
                        node if regulates => self.need(s, p, node, Air, Use::Input),
                        node => self.pass(s, *no, node, false),
                    }
                }
            }
            D::Escape { id, no } => {
                if !quick.contains(&(*id, *no)) {
                    self.drain(s, p, *no);
                }
            }
            D::BombaVacuo { no, .. } => {
                let at = self.zone(s, *no);
                self.vacuum.push(at);
            }
            D::Direcional {
                valvula, portas, ..
            }
            | D::FimDeCurso {
                valvula, portas, ..
            }
            | D::Temporizador {
                valvula, portas, ..
            } => self.valve(s, p, valvula, portas, Air),
            D::Alternancia { a, b, saida, .. } | D::DuasPressoes { a, b, saida, .. } => {
                for input in [*a, *b] {
                    self.pass(s, input, *saida, false);
                    self.need(s, p, input, Air, Use::Input);
                }
            }
            D::CilindroDuplo {
                avanco, retorno, ..
            } => self.sides(s, p, *avanco, *retorno, Air),
            D::CilindroSimples { camara, .. } => self.need(s, p, *camara, Air, Use::Input),
            D::Retencao { entrada, saida, .. } => self.pass(s, *entrada, *saida, false),
            D::Estrangulamento { a, b, .. } => self.pass(s, *a, *b, true),
            D::Ejetor {
                alimentacao,
                succao,
                escape,
                ..
            } => {
                self.need(s, p, *alimentacao, Air, Use::Input);
                let at = self.zone(s, *succao);
                self.vacuum.push(at);
                self.drain(s, p, *escape);
            }
            D::MotorPneumatico { a, b, .. } => self.sides(s, p, *a, *b, Air),
            D::Pressostato { no_ar, .. } => self.need(s, p, *no_ar, Air, Use::Sensor),
        }
    }

    fn oil(&mut self, s: usize, p: usize, device: &PecaOleo) {
        use Medium::{Oil, Suction};
        use PecaOleo as O;
        match device {
            O::Reservatorio { no, .. } => {
                let at = self.zone(s, *no);
                self.tanks.push(at);
                self.drain(s, p, *no);
            }
            O::Bomba {
                succao, pressao, ..
            } => {
                self.source(s, p, *pressao, true);
                self.need(s, p, *succao, Suction, Use::Input);
            }
            // Também serve de válvula de sequência, com um circuito ligado à saída.
            O::Limitadora { p: from, t, .. } => self.pass(s, *from, *t, false),
            O::Direcional {
                valvula, portas, ..
            } => self.valve(s, p, valvula, portas, Oil),
            O::Retencao { entrada, saida, .. } => self.pass(s, *entrada, *saida, false),
            O::Reguladora { a, b, .. } => self.pass(s, *a, *b, true),
            O::CilindroDuplo { a, b, .. } => self.sides(s, p, *a, *b, Oil),
            O::CilindroSimples { a, .. } => self.need(s, p, *a, Oil, Use::Input),
            // Dois motores em série: o óleo passa de um para o outro.
            O::Motor { a, b, .. } => {
                self.pass(s, *a, *b, true);
                self.sides(s, p, *a, *b, Oil);
            }
            O::Pressostato { no, .. } => self.need(s, p, *no, Oil, Use::Sensor),
            O::Acumulador { .. } => {}
        }
    }

    /// Uma peça que a simulação dos fluidos não tem na lista.
    fn other_part(&mut self, s: usize, p: usize, part: &Part) {
        let item = self.item((s, p, 0));
        let class = fluidsim_class_of(item);
        if let Some(first) = atuadores::bornes_eletricos(item.tipo) {
            let ports: Vec<u32> = part.nodes[first..].iter().map(|&n| n as u32).collect();
            self.need(s, p, ports[0], Medium::Air, Use::Supply);
            for &vent in &ports[1..] {
                self.drain(s, p, vent);
            }
            return;
        }
        match class.as_deref() {
            Some(valvulas_ar::VENTOSA) => {
                self.need(s, p, part.nodes[0] as u32, Medium::Vacuum, Use::Input);
            }
            // Só leem a pressão.
            Some("152841" | hidraulica::MANOMETRO) => {}
            // Um filtro ou um permutador: as duas vias já ficaram unidas.
            Some(crate::symbols::pneu::qet_hidraulico::PASSAGEM) => {}
            _ => {
                for &node in &part.nodes {
                    let at = self.zone(s, node as u32);
                    self.unknown.push(at);
                }
            }
        }
    }

    /// A TAG (ou o nome) da peça e a via.
    fn name(&self, out: &Report, pin: Pin) -> String {
        let (s, p, index) = pin;
        let item = self.item(pin);
        let port = self.sheets[s].parts[p].names[index].trim();
        match item.tag.trim() {
            "" => format!("{} {port}", out.lang.part_name(item)),
            tag => format!("{tag} {port}"),
        }
    }

    fn report(&self, out: &mut Report, kind: Kind, pin: Pin, detail: String) {
        let part = &self.sheets[pin.0].parts[pin.1];
        out.add(kind, pin.0, &self.sheets[pin.0].items[part.index], detail);
    }

    /// Ar e óleo no mesmo tubo.
    fn mixed(&mut self, out: &mut Report) {
        let mut tubes: BTreeMap<usize, [Option<Pin>; 2]> = BTreeMap::new();
        for (at, pin, oil) in std::mem::take(&mut self.media) {
            let root = self.root(at);
            tubes.entry(root).or_default()[usize::from(oil)].get_or_insert(pin);
        }
        for ends in tubes.into_values() {
            if let [Some(air), Some(oil)] = ends {
                let names = [self.name(out, air), self.name(out, oil)].join(", ");
                let detail = out.lang.format("No mesmo tubo: {}", &[&names]);
                self.report(out, Kind::Mixed, air, detail);
            }
        }
    }

    /// Uma fonte, uma bomba ou a saída de uma válvula de ar ligada só por tubos a um escape. No
    /// óleo é normal uma válvula mandar a bomba para o reservatório.
    fn vented(&mut self, out: &mut Report) {
        let mut drains: BTreeMap<usize, Pin> = BTreeMap::new();
        for (at, pin) in self.drains.clone() {
            drains.entry(self.root(at)).or_insert(pin);
        }
        let mut told: BTreeSet<usize> = BTreeSet::new();
        for (at, pin) in [&self.sources[..], &self.outlets].concat() {
            let root = self.root(at);
            let Some(&drain) = drains.get(&root).filter(|_| told.insert(root)) else {
                continue;
            };
            let names = [self.name(out, pin), self.name(out, drain)].join(", ");
            let detail = out.lang.format("No mesmo tubo: {}", &[&names]);
            self.report(out, Kind::Vented, pin, detail);
        }
    }

    /// Ramais a que não chega ar, óleo nem vácuo com nenhuma posição das válvulas. Sai um aviso
    /// por ramal: um tubo em falta deixa muitas peças sem nada, e o erro é só um.
    fn starved(&mut self, loose: &[(usize, usize)], out: &mut Report) {
        let all = |at: Vec<usize>, nets: &mut Joined| -> BTreeSet<usize> {
            (at.into_iter())
                .map(|a| crate::project::wires::find(&mut nets.parent, a))
                .collect()
        };
        let nets = &mut self.nets;
        let sources = all(self.sources.iter().map(|s| s.0).collect(), nets);
        let drains = all(self.drains.iter().map(|d| d.0).collect(), nets);
        let tanks = all(std::mem::take(&mut self.tanks), nets);
        let vacuum = all(std::mem::take(&mut self.vacuum), nets);
        let mut unsure = std::mem::take(&mut self.unknown);
        for (s, sheet) in self.sheets.iter().enumerate() {
            let net = |node: usize| nets.start[s] + sheet.list.net[node];
            unsure.extend(loose.iter().filter(|l| l.0 == s).map(|l| net(l.1)));
            for part in sheet.parts.iter().filter(|p| p.linked.contains(&true)) {
                let open = part.layout.open(&part.linked);
                unsure.extend(open.into_iter().map(|pin| net(part.nodes[pin])));
            }
        }
        let unsure = all(unsure, nets);
        let mut passes = std::mem::take(&mut self.passes);
        for (a, b, _) in &mut passes {
            *a = self.root(*a);
            *b = self.root(*b);
        }

        let aspired = reach(tanks, &passes, &BTreeSet::new());
        let mut reached = reach(sources, &passes, &drains);
        // O vácuo puxa o ar ao contrário.
        let back: Vec<_> = passes.iter().map(|&(a, b, both)| (b, a, both)).collect();
        reached.extend(reach(vacuum, &back, &drains));

        // Os ramais: as redes a que não chega nada, ligadas pelas peças que têm entre si.
        let mut branch: Vec<usize> = (0..self.nets.parent.len()).collect();
        let dead = |at: &usize| !reached.contains(at) && !drains.contains(at);
        for (a, b, _) in passes.iter().filter(|(a, b, _)| dead(a) && dead(b)) {
            crate::project::wires::union(&mut branch, *a, *b);
        }
        // Um cilindro a que não chega nada por nenhum dos lados é um erro só.
        for need in &self.needs {
            if let Use::Side(other) = need.role {
                let [a, b] =
                    [need.at, other].map(|n| crate::project::wires::find(&mut self.nets.parent, n));
                if dead(&a) && dead(&b) {
                    crate::project::wires::union(&mut branch, a, b);
                }
            }
        }
        let mut branches: BTreeMap<usize, Branch> = BTreeMap::new();
        for (k, need) in self.needs.iter().enumerate() {
            let at = crate::project::wires::find(&mut self.nets.parent, need.at);
            let suction = need.medium == Medium::Suction && aspired.contains(&at);
            if reached.contains(&at) || suction {
                continue;
            }
            let root = crate::project::wires::find(&mut branch, at);
            let found = branches.entry(root).or_default();
            found.needs.push(k);
            found.drained |= drains.contains(&at);
            if let Use::Side(other) = need.role {
                let other = crate::project::wires::find(&mut self.nets.parent, other);
                found.moves |= reached.contains(&other);
            }
        }
        for at in unsure {
            let root = crate::project::wires::find(&mut branch, at);
            branches.entry(root).or_default().unsure = true;
        }
        for (a, b, both) in passes {
            for (from, to, out) in [(a, b, true), (b, a, both)] {
                if !dead(&from) {
                    continue;
                }
                let root = crate::project::wires::find(&mut branch, from);
                let found = branches.entry(root).or_default();
                found.drained |= out && drains.contains(&to);
                found.blocked |= reached.contains(&to);
                // Uma válvula no retorno pode ter a via 1 do lado do reservatório.
                if found.moves && drains.contains(&to) {
                    branches.entry(to).or_default().moves = true;
                }
            }
        }
        for found in branches.into_values().filter(Branch::is_cut) {
            let needs: Vec<&Need> = found.needs.iter().map(|&k| &self.needs[k]).collect();
            // Um pressostato no retorno.
            if found.drained && needs.iter().all(|n| n.role == Use::Sensor) {
                continue;
            }
            let first = needs.iter().min_by_key(|n| {
                let item = self.item(n.pin);
                let rank = match n.role {
                    Use::Supply => 0,
                    Use::Input | Use::Side(_) => 1,
                    Use::Sensor => 2,
                };
                (rank, n.pin.0, item.y1, item.x1, n.pin)
            });
            let Some(first) = first else { continue };
            let port = self.sheets[first.pin.0].parts[first.pin.1].names[first.pin.2].trim();
            let mut detail = out.lang.format(first.medium.missing(), &[&port]);
            let parts: BTreeSet<_> = needs.iter().map(|n| (n.pin.0, n.pin.1)).collect();
            if parts.len() > 1 {
                let count = out.lang.format("{} peças", &[&parts.len()]);
                detail = format!("{detail} · {count}");
            }
            self.report(out, Kind::Unfed, first.pin, detail);
        }
    }
}

/// O que se sabe de um ramal a que não chega nada.
#[derive(Default)]
struct Branch {
    needs: Vec<usize>,
    /// Há aqui um borne por ligar ou um tubo solto, que já têm aviso, ou uma peça de que não se
    /// sabe o que faz.
    unsure: bool,
    /// É o outro lado de um cilindro ou de um motor alimentado.
    moves: bool,
    /// Descarrega num escape ou num reservatório.
    drained: bool,
    /// Só não recebe por uma retenção estar ao contrário.
    blocked: bool,
}

impl Branch {
    /// O retorno de um cilindro alimentado pelo outro lado não precisa de receber nada.
    fn is_cut(&self) -> bool {
        let returns = self.moves && (self.drained || !self.blocked);
        !self.unsure && !returns
    }
}

/// As redes a que se chega a partir de `start`, sem passar pelas de `stop`.
fn reach(
    start: BTreeSet<usize>,
    passes: &[(usize, usize, bool)],
    stop: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let mut seen = start;
    loop {
        let before = seen.len();
        for &(a, b, both) in passes {
            if seen.contains(&a) && !stop.contains(&b) {
                seen.insert(b);
            }
            if both && seen.contains(&b) && !stop.contains(&a) {
                seen.insert(a);
            }
        }
        if seen.len() == before {
            return seen;
        }
    }
}

fn air_id(device: &Dispositivo) -> u32 {
    use Dispositivo as D;
    match device {
        D::Fonte { id, .. }
        | D::Escape { id, .. }
        | D::BombaVacuo { id, .. }
        | D::Direcional { id, .. }
        | D::FimDeCurso { id, .. }
        | D::Temporizador { id, .. }
        | D::Alternancia { id, .. }
        | D::DuasPressoes { id, .. }
        | D::CilindroDuplo { id, .. }
        | D::CilindroSimples { id, .. }
        | D::Retencao { id, .. }
        | D::Estrangulamento { id, .. }
        | D::Ejetor { id, .. }
        | D::MotorPneumatico { id, .. }
        | D::Pressostato { id, .. } => *id,
    }
}

/// Válvulas com um solenoide que nenhum circuito elétrico comanda, em nenhuma folha.
fn solenoids(sheets: &[Sheet], out: &mut Report) {
    let coils: HashSet<String> = (sheets.iter())
        .flat_map(|sheet| {
            sheet
                .parts
                .iter()
                .map(|part| (part, &sheet.items[part.index]))
        })
        .filter(|(part, item)| {
            let role = part.role;
            let drives = role != ApparatusRole::Terminal && !role.is_subordinate_contact();
            drives
                && !crate::project::wires::is_supply(item.tipo)
                && fluidsim_class_of(item).is_none()
        })
        .map(|(_, item)| item.tag.trim().to_uppercase())
        .filter(|tag| !tag.is_empty())
        .collect();
    for (s, sheet) in sheets.iter().enumerate() {
        for part in sheet.parts.iter().filter(|p| p.linked.contains(&true)) {
            let item = &sheet.items[part.index];
            let detail = if atuadores::bornes_eletricos(item.tipo).is_some() {
                let open = built_in(item, part, &coils);
                (!open.is_empty()).then_some(("Por ligar: {}", open))
            } else {
                let Some(class) = fluidsim_class_of(item) else {
                    continue;
                };
                let idle: Vec<String> = (0..solenoid_count(&class))
                    .filter(|&side| !solenoid_on(item, &class, side, &coils))
                    // Com uma só bobina, a válvula de impulsos muda de lado a cada vez que ela liga.
                    .filter(|&side| {
                        class != "PVWE3" || side == 0 || !item.fluid_links()[side].is_empty()
                    })
                    .map(|side| expected_coil(item, &class, side))
                    .collect();
                (!idle.is_empty()).then_some(("Nenhuma bobina com a TAG {}", idle))
            };
            let Some((text, names)) = detail else {
                continue;
            };
            let detail = match names.iter().any(String::is_empty) {
                true => out.lang.tr("Sem bobina escolhida").to_string(),
                false => out.lang.format(text, &[&names.join(", ")]),
            };
            out.add(Kind::IdleSolenoid, s, item, detail);
        }
    }
}

/// Os bornes dos solenoides de um atuador com eletroválvula que não têm fios nem bobina.
fn built_in(item: &SchematicItem, part: &Part, coils: &HashSet<String>) -> Vec<String> {
    use crate::symbols::config::NativeValveType as V;
    let count = atuadores::bornes_eletricos(item.tipo).unwrap_or(0) / 2;
    let config = crate::symbols::config::parse_native_actuator_config(item);
    let springs = matches!(config.valve_type, V::Direct | V::Valve32 | V::Valve52Mono);
    let used = if springs { count.min(1) } else { count };
    let tags = [&config.coil_advance_tag, &config.coil_retract_tag];
    (0..used)
        .filter(|&side| !part.linked[2 * side] && !part.linked[2 * side + 1])
        .filter(|&side| !coils.contains(&tags[side].to_uppercase()))
        .flat_map(|side| part.names[2 * side..2 * side + 2].iter())
        .map(|name| name.trim().to_string())
        .collect()
}
