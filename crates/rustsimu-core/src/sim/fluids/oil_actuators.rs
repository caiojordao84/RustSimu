//! Os atuadores de óleo da folha, no cálculo e de volta: cilindros, simuladores de carga, motor e
//! rotativo.

use fluidos::motor::{Medidas, MotorFluidos};
use fluidos::oleo::{AmortecimentoOleo, AtuadorOleo, PassagemOleo, PecaOleo, PistaoOleo};
use fluidos::rede::Trava;

use super::oil_supply::{check, relief, speed, OilPart};
use super::reading::turning;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params;
use crate::symbols::params::actuators as p;
use crate::symbols::params::air::STROKE;
use crate::symbols::params::flow::CRACKING_PRESSURE;
use crate::symbols::params::oil_actuators::{LOAD_IN, LOAD_OUT, RETURN_FRICTION, VISCOUS_FRICTION};
use crate::symbols::pneu::atuadores_oleo as v;
use crate::symbols::pneu::cilindro::{self, Acao, Amortecimento, Construcao, Haste};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::giratorios::ROTATIVO_DE_OLEO;
use crate::symbols::pneu::hidraulica as h;
use crate::text::i18n::AppLanguage;

/// Quanto deixa aberta a agulha de um amortecimento fixo.
const FIXED_CUSHION: f64 = 0.1;
/// O que se perde numa limitadora de um simulador (bar·min²/l²), e o que ela passa do ajuste até
/// abrir toda (kPa).
const RELIEF_RESISTANCE: f64 = 0.08;
const RELIEF_BAND_KPA: f64 = 100.0;
/// Abaixo disto o motor está parado (rpm).
const STILL_RPM: f64 = 0.5;

/// Se é uma destas.
pub(super) fn is_one(class: &str) -> bool {
    v::CLASSES.contains(&class)
        || matches!(class, h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES | h::MOTOR)
        || cilindro::de_oleo(class) && cilindro::e_cilindro(class)
}

/// Como é feito um cilindro: os dois mais antigos não têm escolhas.
fn built(item: &SchematicItem, class: &str) -> Option<Construcao> {
    let plain = |acao| {
        Some(Construcao {
            acao,
            haste: Haste::Uma,
            amortecimento: Amortecimento::Nenhum,
        })
    };
    match class {
        h::CILINDRO_DUPLO => plain(Acao::Dupla),
        h::CILINDRO_SIMPLES => plain(Acao::RecuoPorMola),
        _ => Construcao::da_peca(item, class),
    }
}

/// As peças do cálculo. A primeira é a que se move.
pub(super) fn parts(part: &OilPart) -> Vec<PecaOleo> {
    match part.class {
        h::MOTOR => motor(part),
        ROTATIVO_DE_OLEO => {
            let turns = AtuadorOleo::rotativo(
                part.n(p::DISPLACEMENT) * 1000.0,
                part.n(p::MAX_ANGLE),
                part.n(p::FRICTION),
                part.n(p::INERTIA),
                part.n(p::EXTERNAL_TORQUE),
            );
            vec![placed(part, &[Some("A"), Some("B")], turns)]
        }
        class if v::e_simulador(class) => simulator(part),
        class => match built(part.item, class) {
            Some(kind) => vec![cylinder(part, kind)],
            None => Vec::new(),
        },
    }
}

/// O atuador nas vias dele, com o êmbolo onde estava ou, no princípio, onde a peça diz.
fn placed(part: &OilPart, ways: &[Option<&str>], actuator: AtuadorOleo) -> PecaOleo {
    let cushions = actuator.amortecimento.map_or([false; 2], |a| a.lados);
    // O amortecimento fecha a passagem entre a via e a câmara.
    let inside = |(i, way): (usize, &Option<&str>)| {
        let cushioned = cushions.get(i) == Some(&true);
        way.filter(|_| cushioned)
            .map(|_| part.inside(&format!("C{i}")))
    };
    let before = part.previous.pecas_oleo(part.id()).find_map(|p| match p {
        PecaOleo::Atuador { pistao, .. } => Some(*pistao),
        _ => None,
    });
    PecaOleo::Atuador {
        id: part.id(),
        vias: ways
            .iter()
            .map(|way| way.map(|name| part.no(name)))
            .collect(),
        camaras: ways.iter().enumerate().map(inside).collect(),
        atuador: Box::new(actuator),
        pistao: before.unwrap_or_else(|| PistaoOleo {
            posicao: f64::from(cilindro::inicio_pm(part.item)) / 1000.0,
            ..PistaoOleo::default()
        }),
    }
}

/// Os atritos, a massa e o peso, que são os mesmos em todos.
fn moving(part: &OilPart, actuator: AtuadorOleo) -> AtuadorOleo {
    let extra = match params::has_fault(part.item, p::EXCESS_FRICTION) {
        true => part.n(p::EXTRA_FRICTION),
        false => 0.0,
    };
    AtuadorOleo {
        // N·s/m em N·s/cm.
        viscoso: (part.n(VISCOUS_FRICTION) + extra) / 100.0,
        seco_n: part.n(p::FRICTION_FORCE),
        partida_n: part.n(p::BREAKAWAY_FORCE),
        massa_kg: part.n(p::MASS),
        ..actuator
    }
    .inclinado(part.n(p::MOUNTING_ANGLE))
}

fn cylinder(part: &OilPart, kind: Construcao) -> PecaOleo {
    let rod = part.n(p::ROD_DIAMETER);
    let sizes = Medidas {
        embolo_mm: part.n(p::BORE),
        hastes_mm: [
            if kind.haste.passante() { rod } else { 0.0 },
            if kind.haste.carro() { 0.0 } else { rod },
        ],
        curso_mm: part.n(STROKE),
        embolos: if kind.haste.gemeas() { 2.0 } else { 1.0 },
        ..Medidas::default()
    };
    let spring = [p::SPRING_START, p::SPRING_END].map(|key| part.kpa(key));
    // As áreas e a mola são as de um de ar com estas medidas.
    let like_air = match kind.acao {
        Acao::Dupla => sizes.cilindro(),
        Acao::RecuoPorMola => sizes.cilindro().recolhe_com_mola(spring),
        Acao::AvancoPorMola => sizes.cilindro().avanca_com_mola(spring),
    };
    let opening = match kind.amortecimento {
        Amortecimento::Nenhum => None,
        Amortecimento::Fixo => Some(FIXED_CUSHION),
        Amortecimento::Regulavel => Some(part.n(p::CUSHION_OPENING) / 100.0),
    };
    // Cada lado amortece com o óleo que empurra para fora: sem via, não há nenhum.
    let has = [Acao::AvancoPorMola, Acao::RecuoPorMola].map(|not| kind.acao != not);
    let leaks = match params::has_fault(part.item, p::INTERNAL_LEAK) {
        true => part.n(p::INTERNAL_LEAK_RATE),
        false => 0.0,
    };
    let only = |key, viscosa| Trava {
        seca: part.n(key),
        viscosa,
    };
    let actuator = AtuadorOleo {
        mola_n: like_air.mola_n,
        sentidos: [
            only(LOAD_OUT, 0.0),
            only(LOAD_IN, part.n(RETURN_FRICTION) / 100.0),
        ],
        fuga_lpm_bar: part.n(p::LEAKAGE) + leaks,
        amortecimento: opening
            .map(|abertura| AmortecimentoOleo {
                comprimento_cm: part.n(p::CUSHION_LENGTH) / 10.0,
                lados: has,
                abertura,
            })
            .filter(|cushion| cushion.comprimento_cm > 0.0),
        ..AtuadorOleo::cilindro(like_air.areas_cm2, like_air.curso_cm)
    };
    let ways = [has[0].then_some("A"), has[1].then_some("B")];
    placed(part, &ways, moving(part, actuator))
}

fn simulator(part: &OilPart) -> Vec<PecaOleo> {
    let sizes = Medidas {
        embolo_mm: part.n(p::BORE),
        hastes_mm: [0.0, part.n(p::ROD_DIAMETER)],
        curso_mm: part.n(STROKE),
        ..Medidas::default()
    }
    .cilindro();
    let actuator = AtuadorOleo::frente_a_frente(sizes.areas_cm2, sizes.curso_cm);
    let ways = ["A1", "B1", "A2", "B2"].map(Some);
    let mut out = vec![placed(part, &ways, moving(part, actuator))];
    if part.class == v::SIMULADOR_COM_LIMITADORAS {
        // O óleo de um lado da haste vai para o outro: vence a limitadora e entra pela retenção.
        let between = part.inside("M");
        let opens = part.kpa(CRACKING_PRESSURE);
        let ways: Vec<PassagemOleo> = ["B1", "B2"]
            .iter()
            .flat_map(|side| {
                let side = part.no(side);
                [
                    relief(side, between, opens, RELIEF_BAND_KPA, RELIEF_RESISTANCE),
                    check(between, side),
                ]
            })
            .collect();
        out.push(part.ways(ways));
    }
    out
}

fn motor(part: &OilPart) -> Vec<PecaOleo> {
    let torque = part.n(p::EXTERNAL_TORQUE);
    let brakes = params::choice(part.item, p::TORQUE_KIND) == Some(p::BRAKES);
    vec![
        PecaOleo::Rotativa {
            id: part.id(),
            lados: [part.no("A"), part.no("B")],
            cilindrada_cm3: part.n(p::DISPLACEMENT) * 1000.0,
            atrito: part.n(p::FRICTION),
            inercia: part.n(p::INERTIA),
            externo: if brakes { 0.0 } else { torque },
            freio: if brakes { torque.abs() } else { 0.0 },
            acoplada: None,
            velocidade: part.speed_before(),
        },
        part.leak("A", "B", p::LEAKAGE),
    ]
}

/// A velocidade de uma peça que roda com o óleo (rpm).
pub(super) fn rpm(m: &MotorFluidos, id: u32) -> f64 {
    speed(m, id) * 60.0 / std::f64::consts::TAU
}

/// Para onde roda: 1, -1 ou parado.
fn direction(rpm: f64) -> i8 {
    match rpm.abs() < STILL_RPM {
        true => 0,
        false => rpm.signum() as i8,
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas. As que têm só um curso mostram-se
/// como as de ar.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let id = item.id as u32;
    match class {
        h::MOTOR => {
            s.motor_dir = direction(rpm(m, id));
            s.active = s.motor_dir != 0;
        }
        v::SIMULADOR_COM_LIMITADORAS => {
            let piston = m.pistao(id);
            let open = |k: usize| {
                let ways = m.pecas_oleo(id).find_map(|part| match part {
                    PecaOleo::Passagens { passagens, .. } => passagens.get(k),
                    _ => None,
                });
                let by = ways.and_then(|way| way.comando.as_ref());
                by.is_some_and(|by| by.excesso_kpa(&|n| m.oleo_kpa(n)) > 0.0)
            };
            s.active = piston.is_some_and(|p| p.pos() >= 0.5);
            let at = piston.map_or(0, |p| u64::from(p.pos_pm));
            s.timer_elapsed_ms = v::estado_do_simulador(at, [open(0), open(2)]);
        }
        _ => return false,
    }
    true
}

/// O que se lê ao passar o rato por um motor.
pub(super) fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    if fluidsim_class_of(item)? != h::MOTOR {
        return None;
    }
    let rpm = rpm(&sim.fluids, item.id as u32);
    Some(turning(lang, format!("{:.0}", rpm.abs()), direction(rpm)))
}
