//! Onde estão os símbolos e os exemplos, e onde o programa pode gravar, em cada sistema.
//!
//! Garante que o aplicativo encontre `simbolos/` e `Projetos/` tanto em modo de
//! desenvolvimento (`cargo run`), quanto em pacotes portáteis (`.zip` / `.tar.gz`),
//! instaladores por usuário no Windows (`%LOCALAPPDATA%\Programs\RustSimu`) e
//! pacotes Linux instalados em diretórios de sistema (`/usr/share/rustsimu` ou AppImage)
//! e o pacote `.app` do macOS (`RustSimu.app/Contents/Resources`).

use crate::base::disk as fs;
use crate::base::disk::OnDisk as _;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::text::failure::Failure;

/// A pasta das bibliotecas de símbolos do programa ([`crate::symbols::canonical`]).
pub const SYMBOLS: &str = "simbolos";

/// Raiz do repositório quando se compila com o Cargo: este crate fica em
/// `crates/rustsimu-core`, dois níveis abaixo.
fn dev_repo_root() -> Option<PathBuf> {
    let manifest_dir = option_env!("CARGO_MANIFEST_DIR").filter(|d| !d.is_empty())?;
    Path::new(manifest_dir)
        .parent()?
        .parent()
        .map(Path::to_path_buf)
}

/// Retorna candidatos ordenados para a raiz de dados (`simbolos/`, `Projetos/`).
pub fn data_dir_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    // No navegador, o pacote que a página descarregou.
    #[cfg(target_arch = "wasm32")]
    candidates.push(PathBuf::from("/rustsimu"));

    // 1. Override explícito (ex.: AppRun em AppImage ou variável do usuário)
    if let Some(custom) = std::env::var_os("RUSTSIMU_DATA_DIR") {
        if !custom.is_empty() {
            candidates.push(PathBuf::from(custom));
        }
    }

    // 2 e 3. Diretório do executável e prefixo FHS relativo (<prefix>/share/rustsimu)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.to_path_buf());
            candidates.push(exe_dir.join("../share/rustsimu"));
            // Pacote .app do macOS: o executável está em Contents/MacOS e os dados em
            // Contents/Resources.
            candidates.push(exe_dir.join("../Resources"));
        }
    }

    // 4. Fallback explícito para AppImage caso o executável seja invocado por symlink
    if let Some(appdir) = std::env::var_os("APPDIR") {
        if !appdir.is_empty() {
            candidates.push(PathBuf::from(appdir).join("usr/share/rustsimu"));
        }
    }

    // 5. Diretório de trabalho atual (desenvolvimento e chamadas diretas)
    candidates.push(PathBuf::from("."));
    candidates.push(PathBuf::from("cade-simu-rs"));

    // 6. Raiz do repositório na compilação (Cargo / desenvolvimento)
    if let Some(root) = dev_repo_root() {
        candidates.push(root);
    }

    // 7. Diretórios padrão FHS no Unix (.deb / .rpm)
    #[cfg(unix)]
    {
        candidates.push(PathBuf::from("/usr/share/rustsimu"));
        candidates.push(PathBuf::from("/usr/local/share/rustsimu"));
    }

    candidates
}

/// Localiza a pasta [`SYMBOLS`], com a biblioteca dos nossos símbolos lá dentro.
pub fn find_symbols_dir() -> Option<PathBuf> {
    for base in data_dir_candidates() {
        let candidate = base.join(SYMBOLS);
        let ours = candidate.join(IEC);
        if ours.join(LIBRARY_FILE).on_disk() {
            return Some(candidate);
        }
    }
    None
}

/// Resolve o caminho completo de um recurso relativo (ex.: `simbolos/...`).
pub fn resolve_resource_path(rel_path: &str) -> Option<PathBuf> {
    let p = Path::new(rel_path);
    if p.is_absolute() && p.on_disk() {
        return Some(p.to_path_buf());
    }

    for base in data_dir_candidates() {
        let candidate = base.join(rel_path);
        if candidate.on_disk() {
            return Some(candidate);
        }
    }
    None
}

/// Localiza a pasta `Projetos/` empacotada com o aplicativo ou no repositório.
pub fn find_bundled_projects_dir() -> PathBuf {
    for base in data_dir_candidates() {
        let candidate = base.join("Projetos");
        if candidate.is_folder() {
            return candidate;
        }
    }

    if let Some(root) = dev_repo_root() {
        if let Some(parent) = root.parent() {
            let parent_projects = parent.join("Projetos");
            if parent_projects.is_folder() {
                return parent_projects;
            }
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Indica rapidamente se um diretório pertence a um local de instalação protegido
/// ou somente leitura (sem tocar no sistema de arquivos).
pub fn is_system_readonly_path(dir: &Path) -> bool {
    if let Some(appdir) = std::env::var_os("APPDIR") {
        if !appdir.is_empty() && dir.starts_with(Path::new(&appdir)) {
            return true;
        }
    }

    let norm = dir
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();

    if norm == "/usr"
        || norm == "/opt"
        || norm.starts_with("/usr/")
        || norm.starts_with("/opt/")
        || norm.starts_with("/nix/")
        || norm.starts_with("/snap/")
        || norm.starts_with("/tmp/.mount_")
    {
        return true;
    }

    if norm.contains("/program files/")
        || norm.ends_with("/program files")
        || norm.contains("/program files (x86)/")
        || norm.ends_with("/program files (x86)")
        || norm.contains("/windows/")
        || norm.ends_with("/windows")
        || norm.contains("/appdata/local/programs/rustsimu")
    {
        return true;
    }

    false
}

/// Retorna a pasta de Documentos do usuário atual (ou melhor fallback gravável).
pub fn user_documents_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let profile_dir = PathBuf::from(profile);
            let docs = profile_dir.join("Documents");
            if docs.is_folder() {
                return docs;
            }
            if profile_dir.is_folder() {
                return profile_dir;
            }
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(xdg_docs) = std::env::var_os("XDG_DOCUMENTS_DIR") {
            if !xdg_docs.is_empty() {
                let p = PathBuf::from(xdg_docs);
                if p.is_folder() {
                    return p;
                }
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            let home_dir = PathBuf::from(home);
            for sub in ["Documents", "Documentos"] {
                let docs = home_dir.join(sub);
                if docs.is_folder() {
                    return docs;
                }
            }
            if home_dir.is_folder() {
                return home_dir;
            }
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Escolhe o diretório inicial padrão sem escrever em disco (seguro para startup e testes).
pub fn default_writable_dir(preferred: Option<&Path>) -> PathBuf {
    if let Some(p) = preferred {
        if p.is_folder() && !is_system_readonly_path(p) {
            return p.to_path_buf();
        }
    }
    user_documents_dir()
}

/// Grava um arquivo de forma atômica utilizando um arquivo temporário no mesmo diretório,
/// sincronização com o disco (fsync) e rename para prevenir corrupção em caso de falha de energia.
pub fn atomic_write(path: &Path, content: impl AsRef<[u8]>) -> Result<(), Failure> {
    let tmp_path = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("dat")
    ));
    let mut file = fs::File::create(&tmp_path).map_err(
        |e| crate::failure!("Falha ao criar o arquivo temporário '{}': {}", tmp_path.display(); e),
    )?;
    file.write_all(content.as_ref()).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!("Falha ao gravar o arquivo temporário '{}': {}", tmp_path.display(); e)
    })?;
    file.sync_all().map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!(
            "Falha ao concluir a gravação em disco do arquivo temporário '{}': {}",
            tmp_path.display();
            e
        )
    })?;
    drop(file);
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!(
            "Falha ao substituir '{}' pela versão gravada: {}",
            path.display();
            e
        )
    })
}

/// O ficheiro que descreve uma biblioteca, dentro da pasta dela.
pub const LIBRARY_FILE: &str = "biblioteca.toml";

/// A pasta das nossas peças elétricas.
pub const IEC: &str = "IEC";

#[cfg(test)]
mod tests;
