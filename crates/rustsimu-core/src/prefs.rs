//! Preferências do utilizador que valem para todos os projetos (guardadas no diretório de estado).

use crate::failure::Failure;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub language: crate::i18n::AppLanguage,
    /// Cores dos condutores (L1, L2, L3, N, PE, CC).
    pub wire_colors: crate::wires::WireColors,
    /// Fios todos com a tinta do desenho, sem as cores dos condutores.
    pub plain_wires: bool,
}

fn path() -> std::path::PathBuf {
    crate::recovery::state_dir().join("preferencias.json")
}

impl Preferences {
    /// Lê as preferências; um ficheiro em falta ou estragado dá os valores de partida,
    /// na língua do sistema.
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| Self {
                language: crate::i18n::AppLanguage::from_system(),
                ..Self::default()
            })
    }

    pub fn save(&self) -> Result<(), Failure> {
        let p = path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self)?;
        Ok(std::fs::write(&p, text)?)
    }
}
