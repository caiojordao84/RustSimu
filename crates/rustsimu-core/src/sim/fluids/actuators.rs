//! Os atuadores de ar da folha, no cálculo e de volta: cilindros, motores, rotativos e músculos.

use fluidos::contrato::EstadoPistao;
use fluidos::motor::{
    Atuador, Cilindro, Dispositivo, Medidas, MotorDeAr, MotorFluidos, Musculo, Posicoes, Vazamentos,
};

use super::air::AirPart;
use super::motor::internal_node;
use super::treatment::kpa;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{self, actuators as p, air::STROKE};
use crate::symbols::pneu::cilindro::{self, Acao, Amortecimento, Construcao};
use crate::symbols::pneu::{giratorios, musculos};

const GRAVITY: f64 = 9.81;
/// Quanto deixa a agulha de um amortecimento fixo, em parte da velocidade de referência.
const FIXED_CUSHION: f64 = 0.1;

impl AirPart<'_> {
    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_actuator(&self, m: &mut MotorFluidos) -> bool {
        let device = if giratorios::e_motor(self.class) {
            self.motor()
        } else if self.class == cilindro::VARIAS_POSICOES {
            let ways = ["1", "2", "3"].map(|way| Some(self.port_or_own(way)));
            self.actuator(Atuador::Posicoes(self.positions()), &ways)
        } else if let Some(kind) = Construcao::da_peca(self.item, self.class) {
            let way = |way: &str, has: bool| has.then(|| self.port_or_own(way));
            let ways = [
                way("1", kind.acao != Acao::AvancoPorMola),
                way("2", kind.acao != Acao::RecuoPorMola),
            ];
            self.actuator(Atuador::Cilindro(self.cylinder(kind)), &ways)
        } else if giratorios::e_rotativo(self.class) {
            let ways = ["1", "2"].map(|way| Some(self.port_or_own(way)));
            self.actuator(Atuador::Cilindro(self.semi_rotary()), &ways)
        } else if musculos::e_musculo(self.class) {
            let ways = musculos::VIAS.iter();
            let ways = ways.take(1 + 2 * musculos::cilindros(self.class));
            let ways: Vec<_> = ways.map(|way| Some(self.port_or_own(way))).collect();
            self.actuator(Atuador::Musculo(self.muscle()), &ways)
        } else {
            return false;
        };
        for no in device.nos() {
            m.garante_no(no);
        }
        m.dispositivos.push(device);
        true
    }

    fn actuator(&self, atuador: Atuador, ways: &[Option<u32>]) -> Dispositivo {
        let id = self.id();
        let cushioned = match &atuador {
            Atuador::Cilindro(c) => c.amortecimento.is_some(),
            Atuador::Musculo(m) => m.cilindros > 0,
            Atuador::Posicoes(_) => false,
        };
        // O amortecimento fecha a passagem entre a via e a câmara.
        let inside = |(i, way): (usize, &Option<u32>)| {
            way.filter(|_| cushioned && !(i == 0 && ways.len() > 2))
                .map(|_| internal_node(id, &format!("C{i}")))
        };
        let pistao = self.previous.pistao(id).unwrap_or_else(|| EstadoPistao {
            pos_pm: cilindro::inicio_pm(self.item),
            ..EstadoPistao::recolhido()
        });
        Dispositivo::Atuador {
            id,
            vias: ways.to_vec(),
            camaras: ways.iter().enumerate().map(inside).collect(),
            atuador: Box::new(atuador),
            pistao,
        }
    }

    /// Os números que a peça declara; os outros ficam nos de origem.
    fn sizes(&self) -> Medidas {
        let start = Medidas::default();
        let or = |key, other: f64| params::number(self.item, key).unwrap_or(other);
        let fault = |fault, rate| match params::has_fault(self.item, fault) {
            true => self.setting(rate),
            false => 0.0,
        };
        Medidas {
            embolo_mm: or(p::BORE, start.embolo_mm),
            hastes_mm: [0.0, or(p::ROD_DIAMETER, start.hastes_mm[1])],
            curso_mm: or(STROKE, start.curso_mm),
            referencia_kpa: or(p::REFERENCE_PRESSURE, start.referencia_kpa / 100.0) * 100.0,
            velocidade_m_s: or(p::REFERENCE_SPEED, start.velocidade_m_s),
            atrito_n: or(p::FRICTION_FORCE, start.atrito_n),
            arranque_n: or(p::BREAKAWAY_FORCE, start.arranque_n),
            massa_kg: or(p::MASS, start.massa_kg),
            angulo_graus: or(p::MOUNTING_ANGLE, start.angulo_graus),
            atrito_a_mais: fault(p::EXCESS_FRICTION, p::EXTRA_FRICTION),
            embolos: start.embolos,
        }
    }

    pub(super) fn cylinder(&self, kind: Construcao) -> Cilindro {
        let mut sizes = self.sizes();
        let rod = sizes.hastes_mm[1];
        sizes.hastes_mm = [
            if kind.haste.passante() { rod } else { 0.0 },
            if kind.haste.carro() { 0.0 } else { rod },
        ];
        if kind.haste.gemeas() {
            sizes.embolos = 2.0;
        }
        let mut out = sizes.cilindro();
        let spring = || [p::SPRING_START, p::SPRING_END].map(|key| kpa(self.item, key));
        out = match kind.acao {
            Acao::Dupla => out,
            Acao::RecuoPorMola => out.recolhe_com_mola(spring()),
            Acao::AvancoPorMola => out.avanca_com_mola(spring()),
        };
        let opening = match kind.amortecimento {
            Amortecimento::Nenhum => None,
            Amortecimento::Fixo => Some(FIXED_CUSHION),
            Amortecimento::Regulavel => Some(self.setting(p::CUSHION_OPENING) / 100.0),
        };
        if let Some(opening) = opening {
            let sides = [Acao::AvancoPorMola, Acao::RecuoPorMola].map(|not| kind.acao != not);
            let speed = opening * sizes.velocidade_m_s;
            out = out.amortecido(self.setting(p::CUSHION_LENGTH), sides, speed);
        }
        let leak = |fault, rate| match params::has_fault(self.item, fault) {
            true => self.setting(rate),
            false => 0.0,
        };
        out.vazamentos = Vazamentos {
            interno: self.setting(p::LEAKAGE) + leak(p::INTERNAL_LEAK, p::INTERNAL_LEAK_RATE),
            via_a: leak(p::LEAK_1, p::LEAK_1_RATE),
            via_b: leak(p::LEAK_2, p::LEAK_2_RATE),
        };
        out
    }

    fn positions(&self) -> Posicoes {
        let mut cilindro = self.sizes().cilindro();
        cilindro.carga_n += self.setting(p::EXTERNAL_FORCE);
        Posicoes {
            cilindro,
            intermediaria_cm: self.setting(p::MIDDLE_POSITION) / 10.0,
        }
    }

    pub(super) fn semi_rotary(&self) -> Cilindro {
        let loaded = self.class == giratorios::ROTATIVO_COM_CARGA;
        let litres = match loaded {
            // 600 kPa × o que enche por radiano é o binário.
            true => self.setting(p::TORQUE_AT_6_BAR) / 600.0 * std::f64::consts::TAU,
            false => self.setting(p::DISPLACEMENT),
        };
        let out = Cilindro::rotativo(
            litres,
            self.setting(p::MAX_ANGLE),
            self.setting(p::FRICTION),
            self.setting(p::INERTIA),
            self.setting(p::EXTERNAL_TORQUE),
        );
        if !loaded {
            return out;
        }
        let arm = match params::choice(self.item, p::ARM) {
            Some("top") => 90.0,
            Some("right") => 180.0,
            Some("bottom") => 270.0,
            _ => 0.0,
        };
        let upright = params::choice(self.item, p::AXIS) == Some(p::VERTICAL);
        out.com_braco(
            self.setting(p::MASS),
            self.setting(p::ARM_LENGTH) / 1000.0,
            (!upright).then_some(arm),
        )
    }

    fn muscle(&self) -> Musculo {
        // Com 6 bar e esticado, as duas ligações fazem a mesma força.
        let (diametro_mm, forca_n) = match params::choice(self.item, p::MUSCLE_TYPE) {
            Some("press_20" | "screw_20") => (20.0, 1500.0),
            Some("press_40" | "screw_40") => (40.0, 6000.0),
            _ => (10.0, 472.0),
        };
        let mass = self.setting(p::MASS);
        let angle = self.setting(p::MOUNTING_ANGLE).to_radians();
        let weight = mass * GRAVITY;
        let friction = [p::STATIC_FRICTION, p::KINETIC_FRICTION]
            .map(|key| self.setting(key) * weight * angle.cos().abs());
        let mut sizes = self.sizes();
        // A massa e o ângulo são os da carga do músculo.
        (sizes.massa_kg, sizes.angulo_graus) = (0.0, 0.0);
        let mut beside = sizes.cilindro();
        let cylinders = musculos::cilindros(self.class);
        if cylinders > 0 {
            let speed = self.setting(p::CUSHION_OPENING) / 100.0 * sizes.velocidade_m_s;
            beside = beside.amortecido(self.setting(p::CUSHION_LENGTH), [true; 2], speed);
        }
        Musculo {
            diametro_mm,
            comprimento_mm: self.setting(p::LENGTH),
            forca_n,
            massa_kg: mass,
            carga_n: self.setting(p::EXTERNAL_FORCE) + weight * angle.sin(),
            atrito_n: friction,
            cilindros: cylinders,
            cilindro: beside,
        }
    }

    fn motor(&self) -> Dispositivo {
        let mid = self.class == giratorios::MOTOR_COM_ESCAPE;
        let mut motor = match mid {
            true => MotorDeAr::da_placa(
                kpa(self.item, p::NOMINAL_PRESSURE),
                self.setting(p::NOMINAL_SPEED),
                self.setting(p::NOMINAL_TORQUE),
                self.setting(p::IDLE_RATIO),
            ),
            false => MotorDeAr {
                litros_volta: self.setting(p::DISPLACEMENT),
                atrito: self.setting(p::FRICTION),
                inercia: 0.0,
                externo: 0.0,
                freia: false,
            },
        };
        motor.inercia = self.setting(p::INERTIA);
        motor.externo = self.setting(p::EXTERNAL_TORQUE);
        motor.freia = params::choice(self.item, p::TORQUE_KIND) == Some(p::BRAKES);
        Dispositivo::Motor {
            id: self.id(),
            a: self.port_or_own("1"),
            b: self.port_or_own("2"),
            escape: mid.then(|| self.port_or_own("3")),
            motor,
        }
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let id = item.id as u32;
    if giratorios::e_motor(class) {
        let rpm = m.motor_rpm(id).unwrap_or(0.0);
        s.active = rpm != 0.0;
        s.motor_dir = if s.active { rpm.signum() as i8 } else { 0 };
        return true;
    }
    if !cilindro::tem_curso(class) {
        return false;
    }
    let piston = m.pistao(id);
    s.active = piston.is_some_and(|p| p.pos() >= 0.5);
    // Reusa timer_elapsed_ms como pos_pm (0..=1000) para o canvas interpolar a haste.
    s.timer_elapsed_ms = piston.map_or(0, |p| u64::from(p.pos_pm));
    true
}

/// Se o contacto de impulsos de um motor de ar está fechado: na segunda metade de cada impulso.
/// Os contactos com a TAG do motor seguem-no.
pub(super) fn pulse_closed(item: &SchematicItem, sim: &SimState) -> bool {
    let Some(turns) = sim.fluids.voltas_dadas.get(&(item.id as u32)) else {
        return false;
    };
    let pulses = params::number(item, p::PULSES).unwrap_or(0.0).round();
    pulses > 0.0 && (turns * pulses).rem_euclid(1.0) >= 0.5
}
