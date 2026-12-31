//! Tabelas de procura rápida, para o que a simulação consulta milhares de vezes por passo.
//!
//! As do Rust gastam o tempo a defender-se de quem escolha as chaves de propósito para as atrasar. Aqui as
//! chaves são as peças e as TAGs do próprio projeto, e na página do navegador essa defesa pesava mais do que
//! a conta. A ordem em que se percorrem não quer dizer nada, como nas do Rust.

use std::hash::{BuildHasherDefault, Hasher};

pub type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Quick>>;
pub type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<Quick>>;

/// Roda, junta e multiplica, uma palavra de cada vez. No fim passa os bits altos para baixo, que são os que
/// a tabela usa para escolher o lugar.
#[derive(Debug, Default, Clone, Copy)]
pub struct Quick(u64);

/// Um número ímpar com os bits bem espalhados: 2⁶⁴ a dividir pelo número de ouro.
const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;

impl Quick {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(SPREAD);
    }
}

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        if !rest.is_empty() {
            let mut word = [0; 8];
            word[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, n: u8) {
        self.add(n.into());
    }

    fn write_u32(&mut self, n: u32) {
        self.add(n.into());
    }

    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

#[cfg(test)]
mod tests;
