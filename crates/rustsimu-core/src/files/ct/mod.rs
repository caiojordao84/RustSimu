//! O `.ct` do FluidSIM, só para abrir: decifrar, descomprimir e passar às nossas peças.
//!
//! Port de `analise/scripts/decifra_ct.py` + `decomprime_lz.py`.
//! A tabela DEC (2 KiB) é embutida (gerada a partir de `ad_kb.dll`).

mod ajustes;
mod cilindros;
mod cursos;
mod desvios;
mod folha;
mod import;
mod listas;
pub(crate) mod lz77;
mod pecas;
mod valvulas;

use crate::text::failure::Failure;

pub use cilindros::cilindros_do_tipo;
pub use import::{dropped_objects, schematic_from_ct_bytes};
pub use pecas::tipos_da_classe;
pub use valvulas::vias_do_tipo;

/// Tabela DEC 8×256 (`DLLDecryptStr2`).
pub static DEC: &[u8; 2048] = include_bytes!("fluidsim_dec.bin");

/// Decifra uma linha Str2 (EOL já removido): `row = len % 8`.
pub fn dec_str2(linha: &[u8]) -> Vec<u8> {
    let row = linha.len() % 8;
    linha.iter().map(|&b| DEC[row * 256 + b as usize]).collect()
}

/// Resultado de abrir um `.ct` binário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtDecifrado {
    /// Linhas de cabeçalho já em texto (cp1252 → lossy UTF-8).
    pub cabecalho: Vec<String>,
    /// Corpo descomprimido (texto do esquema, mesmo formato de `*.ct.corpo.txt`).
    pub corpo: Vec<u8>,
}

#[derive(Debug)]
pub enum ErroCt {
    SemCompress,
    Lz(Failure),
}

impl From<ErroCt> for Failure {
    fn from(e: ErroCt) -> Self {
        match e {
            ErroCt::SemCompress => {
                crate::failure!("não é um arquivo .ct válido do FluidSIM: falta a linha COMPRESS")
            }
            ErroCt::Lz(e) => crate::failure!("falha ao descompactar o arquivo .ct: {}"; e),
        }
    }
}

/// Decifra bytes brutos de um arquivo `.ct`.
pub fn decifra_ct_bytes(bruto: &[u8]) -> Result<CtDecifrado, ErroCt> {
    let mut cabecalho = Vec::new();
    let mut pos = 0usize;
    let mut inicio_binario = None;
    while pos < bruto.len() {
        let e = bruto[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|i| pos + i)
            .unwrap_or(bruto.len());
        let mut ln = &bruto[pos..e];
        if ln.ends_with(b"\r") {
            ln = &ln[..ln.len() - 1];
        }
        let s2 = dec_str2(ln);
        if s2.starts_with(b"COMPRESS") {
            inicio_binario = Some(e + 1);
            break;
        }
        cabecalho.push(String::from_utf8_lossy(&s2).into_owned());
        pos = e + 1;
    }
    let inicio = inicio_binario.ok_or(ErroCt::SemCompress)?;
    let corpo = lz77::decodifica_bloco_compress(&bruto[inicio..]).map_err(ErroCt::Lz)?;
    Ok(CtDecifrado { cabecalho, corpo })
}

#[cfg(test)]
mod tests;
