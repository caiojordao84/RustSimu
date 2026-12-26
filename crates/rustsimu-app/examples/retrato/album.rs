//! Onde se guarda o retrato, e a comparação com outro.

use std::collections::BTreeMap;
use std::fmt::{Debug, Write};
use std::path::Path;
use std::sync::{LazyLock, Mutex};

/// A data de hoje, como o programa a escreve nas folhas novas.
static HOJE: LazyLock<String> = LazyLock::new(|| {
    rustsimu_app::sheet::editor::blank_page(Default::default(), 1)
        .doc
        .title_block
        .drawn_date
});

/// Quantas linhas diferentes se mostram de cada ficheiro.
const AMOSTRA: usize = 3;

#[derive(Default)]
pub struct Album {
    ficheiros: Mutex<BTreeMap<String, String>>,
}

impl Album {
    pub fn guarda(&self, folha: Folha) {
        let novo = self
            .ficheiros
            .lock()
            .unwrap()
            .insert(folha.nome.clone(), folha.texto);
        assert!(novo.is_none(), "dois ficheiros com o nome {}", folha.nome);
    }

    pub fn len(&self) -> usize {
        self.ficheiros.lock().unwrap().len()
    }

    pub fn grava(&self, pasta: &Path) -> std::io::Result<()> {
        for (nome, texto) in &*self.ficheiros.lock().unwrap() {
            escreve(&pasta.join(nome), texto)?;
        }
        Ok(())
    }

    /// O que está diferente do retrato em `antes`; os ficheiros novos vão para `agora`.
    pub fn compara(&self, antes: &Path, agora: &Path) -> std::io::Result<Vec<String>> {
        if agora.exists() {
            std::fs::remove_dir_all(agora)?;
        }
        let ficheiros = self.ficheiros.lock().unwrap();
        let mut mudou = Vec::new();
        for (nome, texto) in &*ficheiros {
            match std::fs::read_to_string(antes.join(nome)) {
                Ok(velho) if velho == *texto => continue,
                Ok(velho) => mudou.push(format!("{nome}{}", amostra(&velho, texto))),
                Err(_) => mudou.push(format!("{nome}: não existia")),
            }
            escreve(&agora.join(nome), texto)?;
        }
        let mut velhos = Vec::new();
        nomes(antes, antes, &mut velhos)?;
        velhos.retain(|nome| !ficheiros.contains_key(nome));
        mudou.extend(
            velhos
                .iter()
                .map(|nome| format!("{nome}: deixou de existir")),
        );
        Ok(mudou)
    }
}

fn escreve(caminho: &Path, texto: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(caminho.parent().expect("tem pasta"))?;
    std::fs::write(caminho, texto)
}

fn nomes(raiz: &Path, pasta: &Path, todos: &mut Vec<String>) -> std::io::Result<()> {
    for entrada in std::fs::read_dir(pasta)? {
        let caminho = entrada?.path();
        if caminho.is_dir() {
            nomes(raiz, &caminho, todos)?;
        } else if let Ok(nome) = caminho.strip_prefix(raiz) {
            todos.push(nome.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// As primeiras linhas que mudaram, para se perceber de que se trata sem abrir os ficheiros.
fn amostra(velho: &str, novo: &str) -> String {
    let mut texto = String::new();
    let (mut a, mut b) = (velho.lines(), novo.lines());
    let mut vistas = 0;
    for numero in 1.. {
        let (a, b) = (a.next(), b.next());
        if a.is_none() && b.is_none() || vistas == AMOSTRA {
            break;
        }
        if a != b {
            vistas += 1;
            let (a, b) = (a.unwrap_or("(nada)"), b.unwrap_or("(nada)"));
            // Numa linha comprida interessa o sítio onde deixa de ser igual.
            let iguais = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
            let perto = |l: &str| {
                l.chars()
                    .skip(iguais.saturating_sub(40))
                    .take(140)
                    .collect::<String>()
            };
            let _ = write!(texto, "\n    {numero}: {}\n     → {}", perto(a), perto(b));
        }
    }
    texto
}

/// FNV-1a: chega para ver se mudou, e não muda com a versão do Rust.
pub fn soma(bytes: &[u8]) -> u64 {
    (bytes.iter()).fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Um ficheiro do retrato, que se vai escrevendo.
pub struct Folha {
    nome: String,
    texto: String,
}

impl Folha {
    pub fn nova(nome: impl Into<String>) -> Self {
        Self {
            nome: nome.into(),
            texto: String::new(),
        }
    }

    /// Um ficheiro só com este texto.
    pub fn com(nome: impl Into<String>, texto: &str) -> Self {
        let mut folha = Self::nova(nome);
        folha.linha(texto);
        folha
    }

    pub fn linha(&mut self, texto: impl AsRef<str>) {
        self.texto.push_str(&sem_data(texto.as_ref()));
        self.texto.push('\n');
    }

    /// Um valor por extenso.
    pub fn valor(&mut self, titulo: &str, valor: &impl Debug) {
        self.linha(format!("{titulo}: {valor:?}"));
    }

    /// Só a soma de um conteúdo grande ou que não é texto.
    pub fn soma(&mut self, titulo: &str, conteudo: impl AsRef<[u8]>) {
        let conteudo = conteudo.as_ref();
        let limpo = std::str::from_utf8(conteudo).map(sem_data);
        let limpo = limpo.as_ref().map_or(conteudo, |t| t.as_bytes());
        self.linha(format!(
            "{titulo}: {:016x} ({} bytes)",
            soma(limpo),
            limpo.len()
        ));
    }

    /// A soma do que o programa devolveu, ou o erro.
    pub fn saida<E: Debug>(&mut self, titulo: &str, saida: Result<Vec<u8>, E>) {
        match saida {
            Ok(bytes) => self.soma(titulo, bytes),
            Err(erro) => self.valor(titulo, &erro),
        }
    }
}

pub fn sem_data(texto: &str) -> std::borrow::Cow<'_, str> {
    match texto.contains(HOJE.as_str()) {
        true => texto.replace(HOJE.as_str(), "HOJE").into(),
        false => texto.into(),
    }
}
