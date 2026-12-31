//! O que um sensor mede: as grandezas, as unidades, as três pressões e o caudal de ar referido a
//! outras condições.

/// Constante do ar (J/(kg·K)).
pub const GAS_CONSTANT: f64 = 287.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pressure,
    VolumeFlow,
    MassFlow,
    Length,
    Speed,
    Acceleration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Pascal,
    Bar,
    Megapascal,
    CubicMetrePerSecond,
    LitrePerMinute,
    KilogramPerSecond,
    Metre,
    Millimetre,
    MetrePerSecond,
    MillimetrePerSecond,
    MetrePerSecondSquared,
}

impl Unit {
    pub fn kind(self) -> Kind {
        match self {
            Self::Pascal | Self::Bar | Self::Megapascal => Kind::Pressure,
            Self::CubicMetrePerSecond | Self::LitrePerMinute => Kind::VolumeFlow,
            Self::KilogramPerSecond => Kind::MassFlow,
            Self::Metre | Self::Millimetre => Kind::Length,
            Self::MetrePerSecond | Self::MillimetrePerSecond => Kind::Speed,
            Self::MetrePerSecondSquared => Kind::Acceleration,
        }
    }

    /// Quanto vale uma unidade no SI.
    fn si(self) -> f64 {
        match self {
            Self::Bar => 1e5,
            Self::Megapascal => 1e6,
            Self::LitrePerMinute => 1.0 / 60_000.0,
            Self::Millimetre | Self::MillimetrePerSecond => 1e-3,
            Self::Pascal
            | Self::CubicMetrePerSecond
            | Self::KilogramPerSecond
            | Self::Metre
            | Self::MetrePerSecond
            | Self::MetrePerSecondSquared => 1.0,
        }
    }

    /// O mesmo valor noutra unidade. Entre grandezas diferentes não há conversão.
    pub fn convert(self, value: f64, to: Self) -> Option<f64> {
        (self.kind() == to.kind()).then(|| value * self.si() / to.si())
    }
}

/// Em relação a quê se mede uma pressão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressure {
    /// Ao vácuo.
    Absolute,
    /// Ao ambiente: abaixo dele é negativa.
    Gauge,
    /// À segunda tomada do sensor.
    Differential,
}

impl Pressure {
    /// O que o sensor mede, a partir de pressões absolutas na mesma unidade: a da primeira tomada,
    /// a da segunda e a do ambiente. Uma pressão absoluta negativa não existe, e não dá leitura.
    pub fn read(self, port: f64, other: f64, ambient: f64) -> Option<f64> {
        let reference = match self {
            Self::Absolute => 0.0,
            Self::Gauge => ambient,
            Self::Differential => other,
        };
        let real = |p: f64| p.is_finite() && p >= 0.0;
        (real(port) && real(reference)).then_some(port - reference)
    }
}

/// O estado do ar numa conduta, ou o de referência: pressão absoluta (Pa) e temperatura (K).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    pub pascal: f64,
    pub kelvin: f64,
}

impl Air {
    /// kg/m³, como gás ideal.
    pub fn density(self) -> f64 {
        self.pascal / (GAS_CONSTANT * self.kelvin)
    }

    /// Um caudal de volume neste estado, medido nas condições de `reference`. A massa é a mesma.
    pub fn flow_at(self, flow: f64, reference: Self) -> f64 {
        flow * self.density() / reference.density()
    }
}
