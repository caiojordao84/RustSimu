//! Preferências do utilizador que valem para todos os projetos (guardadas no diretório de estado).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Cores dos condutores (L1, L2, L3, N, PE, CC).
    pub wire_colors: crate::wires::WireColors,
}

fn path() -> std::path::PathBuf {
    crate::recovery::state_dir().join("preferencias.json")
}

impl Preferences {
    /// Lê as preferências; um ficheiro em falta ou estragado dá os valores de partida.
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let p = path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&p, text).map_err(|e| e.to_string())
    }
}
