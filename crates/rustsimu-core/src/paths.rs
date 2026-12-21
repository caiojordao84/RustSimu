//! Resolução de diretórios de recursos, bibliotecas e pastas graváveis multiplataforma.
//!
//! Garante que o aplicativo encontre `symbols_qet/` e `Projetos/` tanto em modo de
//! desenvolvimento (`cargo run`), quanto em pacotes portáteis (`.zip` / `.tar.gz`),
//! instaladores por usuário no Windows (`%LOCALAPPDATA%\Programs\RustSimu`) e
//! pacotes Linux instalados em diretórios de sistema (`/usr/share/rustsimu` ou AppImage)
//! e o pacote `.app` do macOS (`RustSimu.app/Contents/Resources`).

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static WRITE_PROBE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Raiz do repositório `cade-simu-rs` quando se compila com o Cargo: este crate fica em
/// `crates/rustsimu-core`, dois níveis abaixo.
fn dev_repo_root() -> Option<PathBuf> {
    let manifest_dir = option_env!("CARGO_MANIFEST_DIR").filter(|d| !d.is_empty())?;
    Path::new(manifest_dir)
        .parent()?
        .parent()
        .map(Path::to_path_buf)
}

/// Retorna candidatos ordenados para a raiz de dados (`symbols_qet/`, `Projetos/`).
pub fn data_dir_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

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

/// Localiza o diretório `symbols_qet` contendo `catalog.json`.
pub fn find_symbols_dir() -> Option<PathBuf> {
    for base in data_dir_candidates() {
        let candidate = base.join("symbols_qet");
        if candidate.join("catalog.json").exists() {
            return Some(candidate);
        }
    }
    None
}

/// Resolve o caminho completo de um recurso relativo (ex.: `symbols_qet/...`).
pub fn resolve_resource_path(rel_path: &str) -> Option<PathBuf> {
    let p = Path::new(rel_path);
    if p.is_absolute() && p.exists() {
        return Some(p.to_path_buf());
    }

    for base in data_dir_candidates() {
        let candidate = base.join(rel_path);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// Localiza a pasta `Projetos/` empacotada com o aplicativo ou no repositório.
pub fn find_bundled_projects_dir() -> PathBuf {
    for base in data_dir_candidates() {
        let candidate = base.join("Projetos");
        if candidate.is_dir() {
            return candidate;
        }
    }

    if let Some(root) = dev_repo_root() {
        if let Some(parent) = root.parent() {
            let parent_projects = parent.join("Projetos");
            if parent_projects.is_dir() {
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

/// Testa se um diretório existe e aceita criação de arquivos pelo usuário atual.
pub fn is_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() || is_system_readonly_path(dir) {
        return false;
    }

    let seq = WRITE_PROBE_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let probe = dir.join(format!(".rustsimu_write_probe_{pid}_{seq}"));

    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Retorna a pasta de Documentos do usuário atual (ou melhor fallback gravável).
pub fn user_documents_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let profile_dir = PathBuf::from(profile);
            let docs = profile_dir.join("Documents");
            if docs.is_dir() {
                return docs;
            }
            if profile_dir.is_dir() {
                return profile_dir;
            }
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(xdg_docs) = std::env::var_os("XDG_DOCUMENTS_DIR") {
            if !xdg_docs.is_empty() {
                let p = PathBuf::from(xdg_docs);
                if p.is_dir() {
                    return p;
                }
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            let home_dir = PathBuf::from(home);
            for sub in ["Documents", "Documentos"] {
                let docs = home_dir.join(sub);
                if docs.is_dir() {
                    return docs;
                }
            }
            if home_dir.is_dir() {
                return home_dir;
            }
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Escolhe o diretório inicial padrão sem escrever em disco (seguro para startup e testes).
pub fn default_writable_dir(preferred: Option<&Path>) -> PathBuf {
    if let Some(p) = preferred {
        if p.is_dir() && !is_system_readonly_path(p) {
            return p.to_path_buf();
        }
    }
    user_documents_dir()
}

/// Garante um diretório gravável para diálogos de salvamento/exportação.
pub fn writable_dir_or_fallback(preferred: &Path) -> PathBuf {
    if is_dir_writable(preferred) {
        preferred.to_path_buf()
    } else {
        user_documents_dir()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn make_temp_dir(label: &str) -> PathBuf {
        let seq = WRITE_PROBE_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustsimu_paths_test_{}_{}_{}",
            label,
            std::process::id(),
            seq
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn system_readonly_paths_are_detected() {
        assert!(is_system_readonly_path(Path::new(
            "/usr/share/rustsimu/Projetos"
        )));
        assert!(is_system_readonly_path(Path::new(
            "/tmp/.mount_RustSi123/usr/share/rustsimu/Projetos"
        )));
        assert!(is_system_readonly_path(Path::new(
            r"C:\Program Files\RustSimu\Projetos"
        )));
        assert!(is_system_readonly_path(Path::new(
            r"C:\Users\Aluno\AppData\Local\Programs\RustSimu\Projetos"
        )));
        assert!(!is_system_readonly_path(Path::new("/tmp/meus_projetos")));
    }

    #[test]
    fn dir_writable_and_fallback_behavior() {
        let temp = make_temp_dir("writable");
        assert!(is_dir_writable(&temp));
        assert_eq!(writable_dir_or_fallback(&temp), temp);

        let nonexistent = temp.join("does_not_exist");
        assert!(!is_dir_writable(&nonexistent));

        let readonly_sys = Path::new("/usr/share/rustsimu/Projetos");
        assert_eq!(writable_dir_or_fallback(readonly_sys), user_documents_dir());

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn rustsimu_data_dir_resolves_symbols_and_resources() {
        let _guard = ENV_LOCK.lock().expect("lock env");
        let prev = std::env::var_os("RUSTSIMU_DATA_DIR");

        let temp = make_temp_dir("datadir");
        let symbols_dir = temp.join("symbols_qet");
        let nested_dir = symbols_dir.join("electric");
        std::fs::create_dir_all(&nested_dir).expect("create nested symbols dir");
        std::fs::write(symbols_dir.join("catalog.json"), "{}").expect("write catalog");
        std::fs::write(nested_dir.join("001-00001-0.svg"), "<svg/>").expect("write svg");

        std::env::set_var("RUSTSIMU_DATA_DIR", &temp);

        let found_symbols = find_symbols_dir();
        assert_eq!(found_symbols.as_deref(), Some(symbols_dir.as_path()));

        let resolved_svg = resolve_resource_path("symbols_qet/electric/001-00001-0.svg");
        assert_eq!(
            resolved_svg.as_deref(),
            Some(nested_dir.join("001-00001-0.svg").as_path())
        );

        match prev {
            Some(val) => std::env::set_var("RUSTSIMU_DATA_DIR", val),
            None => std::env::remove_var("RUSTSIMU_DATA_DIR"),
        }
        let _ = std::fs::remove_dir_all(&temp);
    }
}
