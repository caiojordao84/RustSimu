//! Peças umas por cima das outras ou fora da folha.

use std::collections::BTreeSet;

use super::fluids;
use crate::model::SchematicItem;
use crate::project::wires;
use crate::symbols::params::choice;
use crate::symbols::params::proportional::{BY_INPUTS, CARD_MODE};
use crate::symbols::pneu::{
    alimentacao_oleo, atuadores_oleo, blocos, bloqueio, bloqueio_oleo, giratorios, medida_oleo,
    medidores, proporcionais, sensores, tratamento, vacuo,
};
use crate::symbols::{proportional, ApparatusRole};

/// Os bornes de uma peça que trabalham juntos.
pub(super) struct Layout {
    /// Os dois lados de um contacto ou de um polo: ou estão ambos ligados, ou nenhum.
    pub(super) pairs: Vec<(usize, usize)>,
    /// Comutadores: o comum e as duas saídas, de que basta uma.
    pub(super) changeovers: Vec<(usize, [usize; 2])>,
    /// Os que têm de estar ligados.
    pub(super) needed: Vec<usize>,
}

impl Layout {
    /// Os bornes que faltam ligar, sabendo quais estão ligados.
    pub(super) fn open(&self, linked: &[bool]) -> BTreeSet<usize> {
        let mut open: BTreeSet<usize> = self.needed.iter().copied().collect();
        open.retain(|&i| !linked[i]);
        for &(a, b) in &self.pairs {
            match (linked[a], linked[b]) {
                (true, false) => open.insert(b),
                (false, true) => open.insert(a),
                _ => false,
            };
        }
        for &(common, throws) in &self.changeovers {
            match (linked[common], throws.iter().any(|&t| linked[t])) {
                (true, false) => open.extend(throws),
                (false, true) => open.extend([common]),
                _ => {}
            }
        }
        open
    }
}

fn optional_in_control(tipo: i32, name: &str) -> bool {
    use crate::symbols::control::COMPARATOR;
    match name {
        "y" => tipo == COMPARATOR,
        "x1" | "x2" | "x3" | "A2" => true,
        _ => false,
    }
}

pub(super) fn layout(item: &SchematicItem, role: ApparatusRole, names: &[String]) -> Layout {
    let mut out = Layout {
        pairs: Vec::new(),
        changeovers: Vec::new(),
        needed: Vec::new(),
    };
    let native = crate::symbols::find_symbol_ref(item.tipo).is_some();
    let class = crate::symbols::pneu::classe::fluidsim_class_of(item);
    if role == ApparatusRole::Terminal || matches!(item.tipo, 3000..=3011 | 3015 | 3020) {
        return out;
    }
    if let Some(class) = class.filter(|_| !native) {
        // Os bornes elétricos podem estar noutra folha, pela TAG.
        let electric: Vec<usize> = (crate::symbols::pneu::svg_editaveis::bornes_editaveis(item)
            .iter())
        .map(|b| b.0)
        .collect();
        out.pairs
            .extend(electric.as_chunks().0.iter().map(|&[a, b]| (a, b)));
        let valves = crate::symbols::pneu::valvulas_fixas::corpos(&class);
        let vent = |n: &str| valves.iter().any(|v| v.escape(n));
        let spare = |n: &str| {
            tratamento::via_opcional(&class, n)
                || bloqueio::via_opcional(&class, n)
                || vacuo::via_opcional(&class, n)
                || blocos::via_opcional(&class, n)
                || medidores::via_opcional(&class, n)
                || alimentacao_oleo::via_opcional(&class, n)
                || bloqueio_oleo::via_opcional(&class, n)
                || atuadores_oleo::via_opcional(&class, n)
                || medida_oleo::via_opcional(&class, n)
                || sensores::via_opcional(&class, n)
                || proporcionais::via_opcional(&class, n)
        };
        let port = |n: &str| !vent(n) && !spare(n) && !fluids::is_roller(&class, n);
        let ports = (0..names.len()).filter(|i| !electric.contains(i) && port(&names[*i]));
        // Um motor de ar com um só sentido deixa a outra via a descarregar.
        if !giratorios::e_motor(&class) {
            out.needed.extend(ports);
        }
        // Sem o sinal, uma reguladora proporcional fica fechada.
        if class == proporcionais::REGULADORA_DE_AR {
            let signal = names.iter().position(|n| n.trim() == proporcionais::SINAL);
            out.needed.extend(signal);
        }
        return out;
    }
    if !native {
        // De um símbolo da biblioteca só se sabe que, com dois bornes, precisa dos dois.
        if names.len() == 2 {
            out.pairs.push((0, 1));
        }
        return out;
    }
    if let Some(first) = crate::symbols::first_fluid_port(item.tipo).filter(|f| *f % 2 == 0) {
        // Atuador com eletroválvula: os solenoides, e a alimentação de ar (3 e 5 são escapes).
        out.pairs.extend((0..first).step_by(2).map(|i| (i, i + 1)));
        out.needed.push(first);
        return out;
    }
    if item.symbol_id_or_slug() == Some(crate::symbols::pneu::instrumentos::GERADOR) {
        // A referência pode ficar por desenhar.
        out.needed.push(0);
        return out;
    }
    if item.tipo == 3036 {
        // Sem nada ligado à referência, ela é o 0 V.
        out.needed.push(0);
        return out;
    }
    if matches!(item.tipo, 3013 | 3014 | 3018) {
        // Uma fonte pode estar desenhada só pela saída, sem dizer de onde vem.
        out.needed
            .extend((0..names.len()).filter(|&i| matches!(names[i].trim(), "+" | "-")));
        return out;
    }
    let mut free: BTreeSet<usize> = (0..names.len()).collect();
    let number = |i: usize| names[i].trim().parse::<u16>().ok().map(u32::from);
    let find = |n: u32| (0..names.len()).find(|&i| number(i) == Some(n));
    for common in 0..names.len() {
        let numbered = number(common).and_then(|n| {
            // 11-12-14, 15-16-18 e 95-96-98; com o 13 são dois contactos separados.
            let alone = find(n + 2).is_none();
            (n % 2 == 1 && alone).then_some([find(n + 1)?, find(n + 3)?])
        });
        let named = || {
            let at = |n: &str| names.iter().position(|x| x.trim().eq_ignore_ascii_case(n));
            (names[common].trim() == "COM").then_some([at("NO")?, at("NC")?])
        };
        if let Some(throws) = numbered.or_else(named) {
            out.changeovers.push((common, throws));
            for i in [common, throws[0], throws[1]] {
                free.remove(&i);
            }
        }
    }
    for (a, b) in wires::pass_through_pairs(names) {
        if free.contains(&a) && free.contains(&b) {
            out.pairs.push((a, b));
            free.remove(&a);
            free.remove(&b);
        }
    }
    // As entradas e saídas de um comando usam-se conforme o que é preciso, e a reposição de um
    // contador também. A terra só é obrigatória num motor.
    let spare = matches!(item.tipo, 1056 | 1061..=1063);
    let optional = |n: &str| match n.trim() {
        "PE" => role != ApparatusRole::Motor,
        "R1" | "R2" => item.tipo == 9016,
        // O contacto do termóstato de um motor.
        "1TB1" | "1TB2" => true,
        // Um aparelho de medida usa-se pelos bornes que fazem falta.
        "N" => item.tipo == 1116,
        // De um sensor usam-se as saídas que fazem falta; a alimentação é precisa sempre.
        n if (1124..=1133).contains(&item.tipo) => !matches!(n, "+" | "-"),
        n if item.tipo == 1134 => n.starts_with('Q'),
        // Uma entrada por ligar conta como zero. O comparador pode só atuar contactos, e um bloco com
        // um só lado da alimentação usa esse.
        // As entradas de um cartão só fazem falta se forem elas a escolher o valor.
        "I1" | "I2" | "I3" if item.tipo == proportional::CARD => {
            choice(item, CARD_MODE) != Some(BY_INPUTS)
        }
        n if crate::symbols::control::is_one(item.tipo) => optional_in_control(item.tipo, n),
        _ if matches!(item.tipo, 1084 | 1113 | 1121) => true,
        // Um detetor ligado a dois fios não usa a saída.
        "Q" => crate::symbols::config::is_detector_two_wire(item),
        _ => false,
    };
    if !spare {
        out.needed = free.into_iter().filter(|i| !optional(&names[*i])).collect();
    }
    out
}
