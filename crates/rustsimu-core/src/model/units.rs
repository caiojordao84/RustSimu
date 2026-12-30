//! Pressão e caudal, nas unidades em que se escrevem.

use serde::{Deserialize, Serialize};

/// Quantos psi tem um MPa.
const PSI_PER_MPA: f32 = 145.037_74;

/// Unidade de pressão operacional para fonte de ar comprimido (padrão FluidSIM: `MPa`, `bar`, `PSI`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PneuPressureUnit {
    #[default]
    MPa,
    Bar,
    Psi,
}

impl PneuPressureUnit {
    pub const ALL: [PneuPressureUnit; 3] = [
        PneuPressureUnit::MPa,
        PneuPressureUnit::Bar,
        PneuPressureUnit::Psi,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::MPa => "MPa",
            Self::Bar => "bar",
            Self::Psi => "PSI",
        }
    }

    pub fn as_code(self) -> &'static str {
        self.code()
    }

    pub fn format_value(self, val: f32) -> String {
        match self {
            Self::MPa => format!("{val:.2}"),
            Self::Bar | Self::Psi => format!("{val:.1}"),
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim() {
            "bar" | "BAR" => Self::Bar,
            "PSI" | "psi" => Self::Psi,
            _ => Self::MPa,
        }
    }

    pub fn max_value(self) -> f32 {
        match self {
            Self::MPa => 2.0,
            Self::Bar => 20.0,
            Self::Psi => 290.1,
        }
    }

    /// O vácuo mais fundo que se pode pedir a uma fonte.
    pub fn min_value(self) -> f32 {
        self.from_mpa(-0.1)
    }

    pub fn default_value(self) -> f32 {
        match self {
            Self::MPa => 0.6,
            Self::Bar => 6.0,
            Self::Psi => 87.0,
        }
    }

    pub fn step(self) -> f32 {
        match self {
            Self::MPa => 0.1,
            Self::Bar => 1.0,
            Self::Psi => 10.0,
        }
    }

    pub fn to_mpa(self, val: f32) -> f32 {
        let mpa = match self {
            Self::MPa => val,
            Self::Bar => val / 10.0,
            Self::Psi => val / PSI_PER_MPA,
        };
        mpa.clamp(-0.1, 2.0)
    }

    pub fn from_mpa(self, mpa: f32) -> f32 {
        let mpa = mpa.clamp(-0.1, 2.0);
        match self {
            Self::MPa => mpa,
            Self::Bar => mpa * 10.0,
            Self::Psi => mpa * PSI_PER_MPA,
        }
    }
}

/// Unidade de vazão máxima (flow rate) para fonte de ar comprimido (`l/min`, `US gal/min`, `UK gal/min`, `g/s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PneuFlowUnit {
    #[default]
    LMin,
    UsGalMin,
    UkGalMin,
    GramSec,
}

impl PneuFlowUnit {
    pub const ALL: [PneuFlowUnit; 4] = [
        PneuFlowUnit::LMin,
        PneuFlowUnit::UsGalMin,
        PneuFlowUnit::UkGalMin,
        PneuFlowUnit::GramSec,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::LMin => "l/min",
            Self::UsGalMin => "US gal/min",
            Self::UkGalMin => "UK gal/min",
            Self::GramSec => "g/s",
        }
    }

    pub fn as_code(self) -> &'static str {
        self.code()
    }

    pub fn format_value(self, val: f32) -> String {
        match self {
            Self::LMin => format!("{val:.0}"),
            Self::UsGalMin | Self::UkGalMin | Self::GramSec => format!("{val:.1}"),
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim() {
            "US gal/min" => Self::UsGalMin,
            "UK gal/min" => Self::UkGalMin,
            "g/s" => Self::GramSec,
            _ => Self::LMin,
        }
    }

    pub fn max_value(self) -> f32 {
        match self {
            Self::LMin => 5000.0,
            Self::UsGalMin => 1321.0,
            Self::UkGalMin => 1100.0,
            Self::GramSec => 108.0,
        }
    }

    pub fn default_value(self) -> f32 {
        match self {
            Self::LMin => 1000.0,
            Self::UsGalMin => 264.2,
            Self::UkGalMin => 220.0,
            Self::GramSec => 21.6,
        }
    }

    pub fn step(self) -> f32 {
        match self {
            Self::LMin => 100.0,
            Self::UsGalMin => 25.0,
            Self::UkGalMin => 20.0,
            Self::GramSec => 2.0,
        }
    }

    pub fn to_lpm(self, val: f32) -> f32 {
        let lpm = match self {
            Self::LMin => val,
            Self::UsGalMin => val * (5000.0 / 1321.0),
            Self::UkGalMin => val * (5000.0 / 1100.0),
            Self::GramSec => val * (5000.0 / 108.0),
        };
        lpm.clamp(0.0, 5000.0)
    }

    pub fn from_lpm(self, lpm: f32) -> f32 {
        let lpm = lpm.clamp(0.0, 5000.0);
        match self {
            Self::LMin => lpm,
            Self::UsGalMin => lpm * (1321.0 / 5000.0),
            Self::UkGalMin => lpm * (1100.0 / 5000.0),
            Self::GramSec => lpm * (108.0 / 5000.0),
        }
    }

    pub fn from_lmin(self, lmin: f32) -> f32 {
        self.from_lpm(lmin)
    }
}
