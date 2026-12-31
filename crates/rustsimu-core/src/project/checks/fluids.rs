//! O ar e o óleo do projeto: ramais a que não chega nada, pressão que vai direta ao escape e
//! tubos com os dois meios.
//!
//! As peças e as suas vias são as da simulação ([`rebuild_motor`]). Segue-se o ar com todas as
//! válvulas em todas as posições: só conta o que nunca pode chegar.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use fluidos::contrato::Valvula;
use fluidos::motor::{Dispositivo, MotorFluidos, Porta};
use fluidos::oleo::{PassagemOleo, PecaOleo};
use fluidos::rede::{CarretelContinuo, Regra};

use super::sheet::{Joined, Part, Sheet};
use super::{Kind, Report};
use crate::model::SchematicItem;
use crate::sim::fluids::rebuild_motor;
use crate::symbols::params::{self, supply::PRECHARGE};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::{atuadores, blocos, hidraulica, medida_oleo, medidores, sensores};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Medium {
    Air,
    Oil,
    /// A aspiração de uma bomba, que vem do reservatório e não de uma bomba.
    Suction,
    Vacuum,
}

/// Se o óleo pode voltar para trás. A mola de uma limitadora só cede à pressão da entrada dela.
fn both_ways(way: &PassagemOleo) -> bool {
    let only_its_entry = way.comando.as_ref().is_some_and(|by| {
        let mut opens = by.pesos.iter().filter(|&&(_, weight)| weight > 0.0);
        opens.all(|&(node, _)| node == way.de) && by.limiar_kpa >= 0.0
    });
    way.regra == Regra::Livre && !only_its_entry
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
            for device in &motor.dispositivos {
                let id = device.id();
                let Some(&p) = by_id.get(&id) else { continue };
                known.insert(p);
                out.air(s, p, device);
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
        // Numa peça com mais do que uma válvula, a via 1 de cada uma é `1.1`, `1.2`…
        let number = |name: &str| name.split('.').next().unwrap_or(name).to_string();
        let supply = |name: &str| matches!(number(name).as_str(), "1" | "P");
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
            let way = way || number(name.trim()).len() == 1;
            if !way && !is_roller(&class, name.trim()) {
                self.need(s, p, node as u32, medium, Use::Input);
            }
        }
    }

    /// Um carretel que abre aos poucos: a primeira via é a que recebe pressão.
    fn spool(&mut self, s: usize, p: usize, ways: &[u32], spool: &CarretelContinuo, of: Medium) {
        for edge in &spool.arestas {
            self.pass(s, ways[edge.de], ways[edge.para], true);
        }
        self.need(s, p, ways[0], of, Use::Supply);
    }

    fn air(&mut self, s: usize, p: usize, device: &Dispositivo) {
        use Dispositivo as D;
        use Medium::Air;
        match device {
            // Regulada abaixo de zero, a fonte aspira.
            D::Fonte { no, .. } if self.item((s, p, 0)).pneu_pressure_mpa() < 0.0 => {
                let at = self.zone(s, *no);
                self.vacuum.push(at);
            }
            D::Fonte { no, .. } | D::Compressor { saida: no, .. } => self.source(s, p, *no, false),
            D::Tratamento { entrada, saida, .. } => {
                self.pass(s, *entrada, *saida, true);
                self.need(s, p, *entrada, Air, Use::Input);
            }
            // O dreno só leva o que o copo tem.
            D::Dreno { .. } => {}
            D::Distribuidor {
                entrada, saidas, ..
            } => {
                for saida in saidas {
                    self.pass(s, *entrada, *saida, true);
                }
                self.need(s, p, *entrada, Air, Use::Input);
            }
            D::Deposito { vias, interior, .. } => self.reservoir(s, p, vias, *interior),
            D::Regulador { entrada, saida, .. } => {
                self.pass(s, *entrada, *saida, false);
                self.need(s, p, *entrada, Air, Use::Input);
            }
            D::Compensador { a, b, pilotos, .. } => {
                self.pass(s, *a, *b, true);
                for input in [*a, pilotos[0], pilotos[1]] {
                    self.need(s, p, input, Air, Use::Input);
                }
            }
            D::Escape { no, .. } => self.drain(s, p, *no),
            D::BombaVacuo { no, .. } => {
                let at = self.zone(s, *no);
                self.vacuum.push(at);
            }
            D::Direcional {
                valvula, portas, ..
            }
            | D::Temporizador {
                valvula, portas, ..
            }
            | D::Contador {
                valvula, portas, ..
            }
            | D::Redundante {
                valvula, portas, ..
            } => self.valve(s, p, valvula, portas, Air),
            D::Comutada {
                valvula, portas, ..
            } => self.switched(s, p, valvula, portas),
            D::Proporcional { vias, carretel, .. } => self.spool(s, p, vias, carretel, Air),
            // Dá ar a uma saída de cada vez; as confirmações e os comandos podem não se usar.
            D::Sequenciador { sequencia, .. } => {
                self.need(s, p, sequencia.alimentacao, Air, Use::Supply);
                for [output, _] in &sequencia.passos {
                    self.pass(s, sequencia.alimentacao, *output, false);
                }
            }
            D::Ventosa { no, .. } => self.need(s, p, *no, Medium::Vacuum, Use::Input),
            D::Economizadora {
                gerador, ventosa, ..
            } => {
                self.pass(s, *gerador, *ventosa, true);
                self.need(s, p, *gerador, Medium::Vacuum, Use::Input);
            }
            D::Alternancia { a, b, saida, .. } | D::DuasPressoes { a, b, saida, .. } => {
                for input in [*a, *b] {
                    self.pass(s, input, *saida, false);
                    self.need(s, p, input, Air, Use::Input);
                }
            }
            // As vias de avanço e de recuo aos pares; a que sobra só recebe ar.
            D::Atuador { vias, .. } => {
                let (single, pairs) = vias.split_at(vias.len() % 2);
                for way in single.iter().flatten() {
                    self.need(s, p, *way, Air, Use::Input);
                }
                for pair in pairs.chunks(2) {
                    match *pair {
                        [Some(a), Some(b)] => self.sides(s, p, a, b, Air),
                        [a, b] => {
                            let only = a.or(b).into_iter();
                            only.for_each(|way| self.need(s, p, way, Air, Use::Input));
                        }
                        _ => {}
                    }
                }
            }
            D::EscapeRapido { entrada, saida, .. } => self.pass(s, *entrada, *saida, false),
            D::Retencao {
                entrada,
                saida,
                assento,
                ..
            } => {
                // O piloto que abre deixa o ar voltar.
                let back = assento.piloto.is_some_and(|pilot| pilot.abre);
                self.pass(s, *entrada, *saida, back);
                if let Some(pilot) = assento.piloto {
                    self.need(s, p, pilot.no, Air, Use::Input);
                }
            }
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
            D::Motor { a, b, escape, .. } => {
                self.sides(s, p, *a, *b, Air);
                if let Some(vent) = escape {
                    self.drain(s, p, *vent);
                }
            }
            D::SensorDeAnel {
                alimentacao, sinal, ..
            } => {
                self.pass(s, *alimentacao, *sinal, false);
                self.need(s, p, *alimentacao, Air, Use::Input);
            }
            D::Pressostato { no_ar, contra, .. } => self.pressure_switch(s, p, *no_ar, *contra),
        }
    }

    /// Uma válvula que a pressão da via 12 comuta, ou o vácuo.
    fn switched(&mut self, s: usize, p: usize, valve: &Valvula, ports: &[Porta]) {
        let by_vacuum = fluidsim_class_of(self.item((s, p, 0)))
            .is_some_and(|c| c == blocos::COMUTADA_POR_VACUO);
        let before = self.needs.len();
        self.valve(s, p, valve, ports, Medium::Air);
        for need in &mut self.needs[before..] {
            if by_vacuum && need.role == Use::Input {
                need.medium = Medium::Vacuum;
            }
        }
    }

    /// Um vacuostato lê o vácuo; de um conversor basta uma das vias.
    fn pressure_switch(&mut self, s: usize, p: usize, node: u32, against: Option<u32>) {
        use crate::symbols::params::flow;
        let vacuum = params::choice(self.item((s, p, 0)), flow::SWITCH_KIND) == Some(flow::VACUUM);
        let medium = if vacuum { Medium::Vacuum } else { Medium::Air };
        for node in std::iter::once(node).chain(against) {
            self.need(s, p, node, medium, Use::Sensor);
        }
    }

    /// Um reservatório que já começa com pressão também alimenta o circuito.
    fn reservoir(&mut self, s: usize, p: usize, ways: &[u32], inside: u32) {
        for &way in ways {
            self.pass(s, way, inside, true);
        }
        let precharge = params::number(self.item((s, p, 0)), PRECHARGE);
        match *ways {
            [only] if precharge.is_some_and(|mpa| mpa > 0.0) => self.source(s, p, only, false),
            [only] => self.need(s, p, only, Medium::Air, Use::Input),
            [a, b, ..] => self.sides(s, p, a, b, Medium::Air),
            [] => {}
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
            O::Direcional {
                valvula, portas, ..
            } => self.valve(s, p, valvula, portas, Oil),
            O::Proporcional { vias, carretel, .. } => self.spool(s, p, vias, carretel, Oil),
            O::Reguladora { a, b, .. } => self.pass(s, *a, *b, true),
            O::Passagens { passagens, .. } => {
                for way in passagens {
                    self.pass(s, way.de, way.para, both_ways(way));
                }
            }
            // Num simulador de carga, cada cilindro tem os dele.
            O::Atuador { vias, .. } => {
                for pair in vias.chunks(2) {
                    match *pair {
                        [Some(a), Some(b)] => self.sides(s, p, a, b, Oil),
                        [Some(a), None] | [None, Some(a)] => self.need(s, p, a, Oil, Use::Input),
                        _ => {}
                    }
                }
            }
            O::Pressostato { no, .. } => self.need(s, p, *no, Oil, Use::Sensor),
            O::Acumulador { .. } | O::Fuga { .. } => {}
            O::BombaDeAr {
                succao, pressao, ..
            } => {
                self.source(s, p, *pressao, true);
                self.need(s, p, *succao, Suction, Use::Input);
            }
            O::Permutador { entrada, saida, .. } => self.pass(s, *entrada, *saida, true),
            O::Rotativa {
                lados: [a, b],
                acoplada,
                ..
            } => {
                // Dois motores em série: o óleo passa de um para o outro.
                self.pass(s, *a, *b, true);
                if self.is_motor((s, p, 0)) {
                    self.sides(s, p, *a, *b, Oil);
                }
                if let Some(([from, to], _)) = acoplada {
                    self.pass(s, *from, *to, false);
                }
            }
        }
    }

    /// Uma peça que a simulação dos fluidos não tem na lista.
    /// Um motor de óleo na folha, e não uma peça que roda com o óleo que a atravessa.
    fn is_motor(&self, place: (usize, usize, usize)) -> bool {
        let class = fluidsim_class_of(self.item(place));
        class.is_some_and(|c| c == hidraulica::MOTOR)
    }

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
            // Só leem a pressão.
            Some(
                hidraulica::MANOMETRO
                | medidores::MANOMETRO
                | medidores::DIFERENCIAL
                | medidores::INDICADOR
                | medida_oleo::DIFERENCIAL
                | medida_oleo::INDICADOR,
            ) => {}
            Some(c) if sensores::e_sensor(c) && !sensores::e_de_vazao(c) => {}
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
