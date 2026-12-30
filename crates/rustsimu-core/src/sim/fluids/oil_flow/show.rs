//! O que o bloqueio e a pressão do óleo mostram na folha, e o que se lê ao passar por eles.

use fluidos::motor::MotorFluidos;
use fluidos::oleo::{PassagemOleo, PecaOleo};

use super::commands::{shut_off_opening, springs};
use super::{p, NO_SPRING_KPA};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params;
use crate::symbols::pneu::bloqueio_oleo as b;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;
use crate::text::i18n::AppLanguage;

/// A abertura a partir da qual se vê uma passagem aberta, e a que ainda se vê fechada.
const SEEN: f64 = 0.001;
const NEARLY_SHUT: f64 = 0.02;
/// Menos do que isto é o óleo a comprimir-se, e não a passar (l/min).
const FLOWS_LPM: f64 = 0.001;

/// Uma peça destas depois de um passo.
struct Seen<'a> {
    m: &'a MotorFluidos,
    ways: &'a [PassagemOleo],
}

impl<'a> Seen<'a> {
    fn of(m: &'a MotorFluidos, id: u32) -> Option<Self> {
        m.pecas_oleo(id).find_map(|part| match part {
            PecaOleo::Passagens { passagens, .. } => Some(Self { m, ways: passagens }),
            _ => None,
        })
    }

    /// Quanto a passagem `k` está aberta, de 0 a 1.
    fn opening(&self, k: usize) -> f64 {
        let Some(way) = self.ways.get(k) else {
            return 0.0;
        };
        match &way.comando {
            Some(by) => (by.excesso_kpa(&|n| self.m.oleo_kpa(n)) / by.faixa_kpa).clamp(0.0, 1.0),
            None => f64::from(u8::from(self.flows(k))),
        }
    }

    fn flows(&self, k: usize) -> bool {
        self.ways.get(k).is_some_and(|way| {
            let passes = |c: &&fluidos::motor::Caudal| {
                (c.de, c.para) == (Some(way.de), Some(way.para)) && c.lpm > FLOWS_LPM
            };
            self.m.caudais.iter().any(|c| passes(&c))
        })
    }

    fn open(&self, k: usize) -> bool {
        self.opening(k) > SEEN
    }

    fn shut(&self, k: usize) -> bool {
        self.opening(k) < NEARLY_SHUT
    }

    fn state(&self, item: &SchematicItem, class: &str, s: &ItemSimState) -> u64 {
        let bits = |ways: &[usize]| {
            let raised = ways.iter().enumerate();
            raised.map(|(bit, &k)| u64::from(self.open(k)) << bit).sum()
        };
        match class {
            b::CORTE => b::estado_do_corte(
                shut_off_opening(item, s) == 0.0,
                params::has_fault(item, p::LEVER_TURNED),
            ),
            b::DUPLA | b::DUPLA_MOLA => bits(&[0, 1]),
            b::ANTICHOQUE => bits(&[0, 1, 2, 3]),
            b::COMANDO_MANUAL => {
                let now = (s.drive_setpoint_custom).then_some(s.drive_setpoint_tenths);
                let pressed = springs(item, class, now);
                let bit = |(k, &kpa): (usize, &f64)| u64::from(kpa > 0.0) << k;
                pressed.iter().enumerate().map(bit).sum()
            }
            b::ALTERNANCIA => u64::from(self.more_in_second() > 0.0),
            b::DUAS_PRESSOES => match self.more_in_second() {
                more if more < -NO_SPRING_KPA => 1,
                more if more > NO_SPRING_KPA => 2,
                _ => 0,
            },
            b::LIMITADORA_COM_RETENCAO
            | b::LIMITADORA_BALANCEADA
            | b::CONTRABALANCO
            | b::CONTRABALANCO_SEM_T => match () {
                () if self.flows(1) => 2,
                () => u64::from(self.open(0)),
            },
            b::LIMITADORA_DUPLA => match () {
                () if self.open(1) => 2,
                () => u64::from(self.open(0)),
            },
            b::REDUTORA_3_VIAS | b::REDUTORA_PILOTADA if self.open(1) => 2,
            b::REDUTORA_FIXA | b::REDUTORA | b::REDUTORA_3_VIAS | b::REDUTORA_PILOTADA => {
                u64::from(self.shut(0))
            }
            b::PRIORIDADE => u64::from(self.open(1)),
            // Começam abertas: mostram-se atuadas assim que começam a fechar.
            b::MONTANTE | b::MONTANTE_DETALHADO | b::FECHAMENTO | b::FECHAMENTO_FIXO => {
                u64::from(self.opening(0) < 1.0 - NEARLY_SHUT)
            }
            b::CARTUCHO_ABRE => b::estado_do_cartucho(self.open(0), p::has_limiter(item)),
            b::CARTUCHO_FECHA => {
                let limited = p::has_limiter(item);
                // Sem curso, a primeira é a que o limitador deixa sempre aberta.
                let moves = self.ways.first().is_some_and(|way| way.comando.is_some());
                b::estado_do_cartucho(moves && self.shut(0), limited)
            }
            _ => u64::from((0..self.ways.len()).any(|k| self.open(k))),
        }
    }

    /// A pressão numa via por onde a peça passa óleo.
    fn kpa(&self, class: &str, port: &str) -> Option<f64> {
        let node = self.ways.iter().zip(ends(class)).find_map(|(way, names)| {
            let at = names.iter().position(|name| *name == port)?;
            Some([way.de, way.para][at])
        })?;
        Some(self.m.oleo_kpa(node))
    }

    /// Quanto a segunda entrada de uma válvula «OU» ou «E» tem a mais (kPa).
    fn more_in_second(&self) -> f64 {
        match self.ways {
            [one, two] => self.m.oleo_kpa(two.de) - self.m.oleo_kpa(one.de),
            _ => 0.0,
        }
    }
}

/// Se é uma destas, com uma ou mais passagens.
fn is_one(class: &str) -> bool {
    b::CLASSES.contains(&class) || matches!(class, h::RETENCAO | h::LIMITADORA)
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(in crate::sim::fluids) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    if !is_one(class) {
        return false;
    }
    let Some(seen) = Seen::of(m, item.id as u32) else {
        return true;
    };
    let state = seen.state(item, class, s);
    s.active = state != 0;
    s.timer_elapsed_ms = match class {
        // Os desenhos destas são só o repouso e o ativo.
        h::RETENCAO | h::LIMITADORA => state * 1000,
        _ => state,
    };
    if b::e_regulavel(class) {
        let half = usize::from(s.switch_pos.min(1));
        let now = shown_at(class, half)
            .iter()
            .filter_map(|name| seen.kpa(class, name));
        s.drive_level_tenths = (now.fold(0.0, f64::max) * 10.0).round() as i32;
    }
    true
}

/// De que via para que via vai cada passagem, pela ordem delas.
fn ends(class: &str) -> &'static [[&'static str; 2]] {
    match class {
        h::RETENCAO | b::RETENCAO_COM_MOLA => &[["1", "2"]],
        b::DUPLA | b::DUPLA_MOLA => &[["A1", "A2"], ["B1", "B2"]],
        b::ALTERNANCIA | b::DUAS_PRESSOES => &[["A1", "B"], ["A2", "B"]],
        b::ANTICHOQUE => &[["A1", "T"], ["B1", "T"]],
        b::PRIORIDADE => &[["P", "CF"], ["P", "EF"]],
        b::COMANDO_MANUAL => &[
            ["P", "X11"],
            ["X11", "T"],
            ["P", "X12"],
            ["X12", "T"],
            ["P", "X21"],
            ["X21", "T"],
            ["P", "X22"],
            ["X22", "T"],
        ],
        b::SEQUENCIA | b::SEQUENCIA_COM_DRENO => &[["P", "A"]],
        b::REDUTORA_FIXA | b::REDUTORA | b::REDUTORA_3_VIAS | b::REDUTORA_PILOTADA => &[["P", "A"]],
        b::CONTRABALANCO
        | b::CONTRABALANCO_SEM_T
        | b::CENTRO_ABERTO
        | b::CENTRO_ABERTO_DETALHADO => &[["P", "T"]],
        c if c.starts_with("HCO") || c.starts_with("HCM") || c.starts_with("HCJ") => &[["P", "A"]],
        b::LIMITADORA_DUPLA => &[["A", "B"]],
        c if c.starts_with("HL") => &[["P", "T"]],
        _ => &[["A", "B"]],
    }
}

/// As vias onde está a pressão que o cursor regula. Nas duplas, as da metade escolhida.
fn shown_at(class: &str, half: usize) -> &'static [&'static str] {
    match (class, half) {
        (b::ANTICHOQUE, 0) => &["A1"],
        (b::ANTICHOQUE, _) => &["B1"],
        (b::COMANDO_MANUAL, 0) => &["X11", "X12"],
        (b::COMANDO_MANUAL, _) => &["X21", "X22"],
        (b::LIMITADORA_DUPLA, _) => &["A", "B"],
        (b::REDUTORA | b::REDUTORA_3_VIAS | b::REDUTORA_PILOTADA, _) => &["A"],
        (b::FECHAMENTO | b::ABERTURA, _) => &["A"],
        _ => &["P"],
    }
}

/// As vias cuja pressão se lê ao passar pela peça.
fn read_at(class: &str) -> &'static [&'static str] {
    match class {
        b::ANTICHOQUE => &["A1", "B1"],
        b::COMANDO_MANUAL => &b::SAIDAS_DO_COMANDO,
        b::DUPLA | b::DUPLA_MOLA => &["A2", "B2"],
        b::ALTERNANCIA | b::DUAS_PRESSOES => &["B"],
        b::PRIORIDADE => &["CF", "EF"],
        b::LIMITADORA_DUPLA | b::CORTE => &["A", "B"],
        b::PILOTADA_ABRE | b::PILOTADA_ABRE_MOLA | b::PILOTADA_COM_DRENO => &["B"],
        b::PILOTADA_FECHA | b::PILOTADA_FECHA_MOLA => &["B"],
        b::CARTUCHO_ABRE | b::CARTUCHO_FECHA => &["A", "B"],
        h::RETENCAO | b::RETENCAO_COM_MOLA => &["1", "2"],
        b::SEQUENCIA | b::SEQUENCIA_COM_DRENO => &["P", "A"],
        c if c.starts_with("HL") => &["P"],
        b::CONTRABALANCO | b::CONTRABALANCO_SEM_T => &["P"],
        b::CENTRO_ABERTO | b::CENTRO_ABERTO_DETALHADO => &["P"],
        _ => &["A"],
    }
}

/// O que se diz do estado; nada nas que têm mais do que um ao mesmo tempo.
fn word(class: &str, state: u64) -> Option<&'static str> {
    if matches!(
        class,
        b::DUPLA | b::DUPLA_MOLA | b::COMANDO_MANUAL | b::PRIORIDADE
    ) || matches!(class, b::ALTERNANCIA | b::DUAS_PRESSOES)
    {
        return None;
    }
    let relief = class.starts_with("HL");
    // As que em repouso estão abertas.
    let normally_open = class.starts_with("HRP2")
        || class.starts_with("HRP3")
        || matches!(
            class,
            b::MONTANTE | b::MONTANTE_DETALHADO | b::FECHAMENTO | b::FECHAMENTO_FIXO
        );
    Some(match (class, state) {
        (b::CORTE, n) if n % 2 == 1 => "Fechada",
        (b::CORTE, _) => "Aberta",
        (b::ANTICHOQUE, 0) => "Fechada",
        (b::ANTICHOQUE, n) if n < 4 => "Descarregando",
        (b::ANTICHOQUE, _) => "Repondo óleo",
        (b::CARTUCHO_ABRE, n) if n % 2 == 1 => "Aberta",
        (b::CARTUCHO_FECHA, n) if n % 2 == 0 => "Aberta",
        (b::CARTUCHO_ABRE | b::CARTUCHO_FECHA, _) => "Fechada",
        (_, 2) if class.starts_with("HRP3") => "Descarregando",
        (b::LIMITADORA_DUPLA, 1 | 2) => "Descarregando",
        (_, 2) => "Livre pela retenção",
        (_, 0) if normally_open => "Aberta",
        (_, 1) if class.starts_with("HRP") && normally_open => "Fechada",
        (_, _) if normally_open => "Regulando",
        (_, 0) => "Fechada",
        _ if relief => "Descarregando",
        _ => "Aberta",
    })
}

/// O que se lê ao passar o rato por uma destas peças: o estado, e a pressão das vias dela.
pub(in crate::sim::fluids) fn reading(
    lang: AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    let class = fluidsim_class_of(item)?;
    if !is_one(&class) {
        return None;
    }
    let seen = Seen::of(&sim.fluids, item.id as u32)?;
    let state = seen.state(item, &class, &sim.get(item.id));
    let word = word(&class, state).map(|word| lang.tr(word).to_string());
    let readings = read_at(&class).iter().filter_map(|name| {
        let bar = (seen.kpa(&class, name)? / 100.0).max(0.0);
        Some(format!("{name}: {bar:.0} bar"))
    });
    Some(
        word.into_iter()
            .chain(readings)
            .collect::<Vec<_>>()
            .join(" · "),
    )
}
