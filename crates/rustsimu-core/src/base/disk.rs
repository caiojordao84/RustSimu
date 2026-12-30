//! O disco: o do sistema no computador e nos aparelhos; no navegador, que não tem pastas, um disco
//! em memória com as mesmas funções.

use std::path::Path;

// Nos testes também, para o experimentar sem um navegador.
#[cfg(any(target_arch = "wasm32", test))]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod memory;
#[cfg(target_arch = "wasm32")]
pub use memory::*;
#[cfg(not(target_arch = "wasm32"))]
pub use std::fs::{
    canonicalize, copy, create_dir_all, metadata, read, read_dir, read_to_string, remove_dir,
    remove_dir_all, remove_file, rename, write, File,
};

/// O que o disco tem num caminho.
pub trait OnDisk {
    fn on_disk(&self) -> bool;
    fn is_folder(&self) -> bool;
    fn is_document(&self) -> bool;
}

impl OnDisk for Path {
    fn on_disk(&self) -> bool {
        metadata(self).is_ok()
    }

    fn is_folder(&self) -> bool {
        metadata(self).is_ok_and(|m| m.is_dir())
    }

    fn is_document(&self) -> bool {
        metadata(self).is_ok_and(|m| m.is_file())
    }
}
