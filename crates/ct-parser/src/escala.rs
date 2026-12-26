//! Da escala do FluidSIM para a nossa grelha.
//!
//! Unidade do FluidSIM: 1/10240 de grade (`pic::UN_POR_GRADE`).
//! Módulo do RustSimu: 48 px (`esquema::GRADE_PX` = `pic::PX_POR_GRADE`).
//!
//! Terminais: ops 10–15 do `PIC.BIN` (`FUN_004bec40`). Posição relativa à
//! âncora = `(ps[4], ps[5])`. Número do borne = `ps[3]` (0 → autoincremento).

use crate::pic::{Comando, Registro, PX_POR_GRADE, UN_POR_GRADE};

/// Fator unidades → px. Idêntico a `PX_POR_GRADE / UN_POR_GRADE`.
pub fn unidades_para_px(u: f64) -> f64 {
    u * PX_POR_GRADE / UN_POR_GRADE
}

/// Nome do pic a partir da classe (`PVWE4` → `PVWE4.PIC`).
pub fn nome_pic(classe: &str) -> String {
    format!("{classe}.PIC")
}

/// Terminal extraído de um opcode 10–15.
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalPic {
    /// Número do borne (1-based), já com autoincremento.
    pub numero: u32,
    /// Espécie do rótulo: opcode − 9 (op10→1 … op15→6).
    pub especie: u8,
    /// Coordenada relativa à âncora, em unidades FluidSIM.
    pub x_un: i32,
    pub y_un: i32,
}

impl TerminalPic {
    pub fn x_px(&self) -> f64 {
        unidades_para_px(f64::from(self.x_un))
    }

    pub fn y_px(&self) -> f64 {
        unidades_para_px(f64::from(self.y_un))
    }
}

/// Extrai terminais de um record do `PIC.BIN`.
pub fn terminais(rec: &Registro) -> Vec<TerminalPic> {
    let mut out = Vec::new();
    let mut auto = 1u32;
    for Comando { op, ps } in &rec.comandos {
        if !(10..=15).contains(op) {
            continue;
        }
        let numero = if ps[3] != 0 {
            ps[3] as u32
        } else {
            let n = auto;
            auto += 1;
            n
        };
        if ps[3] != 0 {
            auto = auto.max(numero + 1);
        }
        out.push(TerminalPic {
            numero,
            especie: op - 9,
            x_un: ps[4],
            y_un: ps[5],
        });
    }
    out
}

/// Busca um record pelo nome exato (`PVWM8.PIC`).
pub fn por_nome<'a>(catalogo: &'a [Registro], nome: &str) -> Option<&'a Registro> {
    catalogo.iter().find(|r| r.nome == nome)
}
