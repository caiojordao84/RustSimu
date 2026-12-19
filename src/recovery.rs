//! Registro de falhas e cópias de recuperação de projetos não salvos.
//!
//! Cada janela do RustSimu grava periodicamente a sua cópia em `<estado>/recuperacao/` e mantém
//! bloqueado um arquivo `.lock` ao lado. Uma cópia cujo `.lock` está livre pertence a uma sessão
//! que terminou sem salvar e é oferecida ao usuário na abertura seguinte.

use crate::failure::Failure;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::ProjectDocument;

/// Intervalo entre cópias de recuperação.
pub const AUTOSAVE_PERIOD: Duration = Duration::from_secs(15);

/// Tamanho a partir do qual o registro de falhas é rotacionado.
const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// Conteúdo de uma cópia de recuperação.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryCopy {
    pub saved_at_unix: u64,
    /// Arquivo que estava em edição, se o projeto já tinha sido salvo.
    pub original_path: Option<PathBuf>,
    pub project: ProjectDocument,
}

impl RecoveryCopy {
    pub fn display_name(&self) -> String {
        self.display_name_in(Default::default())
    }

    pub(crate) fn display_name_in(&self, lang: crate::i18n::AppLanguage) -> String {
        self.original_path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| lang.tr("Projeto ainda não salvo").to_string())
    }

    /// Tempo decorrido desde a cópia, em texto.
    pub fn age_label(&self) -> String {
        self.age_label_in(Default::default())
    }

    pub(crate) fn age_label_in(&self, lang: crate::i18n::AppLanguage) -> String {
        let minutes = now_unix().saturating_sub(self.saved_at_unix) / 60;
        match minutes {
            0 => lang.tr("há menos de 1 minuto").to_string(),
            1..=59 => lang.format("há {} min", &[&minutes]),
            60..=1439 => lang.format("há {} h", &[&(minutes / 60)]),
            1440..=2879 => lang.format("há {} dia", &[&1]),
            _ => lang.format("há {} dias", &[&(minutes / 1440)]),
        }
    }
}

/// Cópia deixada por uma sessão que terminou sem salvar.
#[derive(Debug)]
pub struct PendingRecovery {
    pub path: PathBuf,
    pub copy: RecoveryCopy,
    /// Mantém a cópia reservada para esta janela enquanto o usuário decide.
    _lock: File,
}

impl PendingRecovery {
    pub fn discard(self) {
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_file(self.path.with_extension("lock"));
    }
}

/// Cópia de recuperação da janela atual.
#[derive(Debug)]
pub struct RecoverySession {
    path: PathBuf,
    last_project: Option<String>,
    _lock: File,
}

impl RecoverySession {
    /// Inicia a sessão em `dir` e devolve as cópias abandonadas, da mais recente para a mais antiga.
    pub fn start(dir: &Path) -> Result<(Self, Vec<PendingRecovery>), Failure> {
        fs::create_dir_all(dir)
            .map_err(|e| crate::failure!("Falha ao criar a pasta '{}': {}", dir.display(); e))?;
        let pending = collect_abandoned(dir);

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let path = dir.join(format!("{}-{nanos}.json", std::process::id()));
        let lock = lock_for(&path).ok_or_else(|| {
            crate::failure!(
                "Falha ao reservar a cópia de recuperação '{}'",
                path.display()
            )
        })?;
        Ok((
            Self {
                path,
                last_project: None,
                _lock: lock,
            },
            pending,
        ))
    }

    /// Grava a cópia se o projeto mudou desde a última gravação.
    pub fn store(
        &mut self,
        project: ProjectDocument,
        original_path: Option<PathBuf>,
    ) -> Result<(), Failure> {
        let current = serde_json::to_string(&project)?;
        if self.last_project.as_ref() == Some(&current) {
            return Ok(());
        }
        let copy = RecoveryCopy {
            saved_at_unix: now_unix(),
            original_path,
            project,
        };
        let bytes = serde_json::to_vec(&copy)?;
        crate::io::atomic_write(&self.path, bytes)?;
        self.last_project = Some(current);
        Ok(())
    }

    /// Indica se já existe uma cópia em disco.
    pub fn has_copy(&self) -> bool {
        self.last_project.is_some()
    }

    /// Apaga a cópia: não há alterações por salvar.
    pub fn clear(&mut self) {
        if self.last_project.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl Drop for RecoverySession {
    fn drop(&mut self) {
        // Sem cópia pendente, o `.lock` não tem mais utilidade.
        if self.last_project.is_none() {
            let _ = fs::remove_file(self.path.with_extension("lock"));
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// Reserva a cópia `path`. `None` se outra janela ainda a estiver usando.
fn lock_for(path: &Path) -> Option<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .ok()?;
    file.try_lock().ok()?;
    Some(file)
}

fn collect_abandoned(dir: &Path) -> Vec<PendingRecovery> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for path in entries.flatten().map(|e| e.path()) {
        match path.extension().and_then(|e| e.to_str()) {
            Some("json") => {}
            Some("lock") if !path.with_extension("json").exists() => {
                if lock_for(&path).is_some() {
                    let _ = fs::remove_file(&path);
                }
                continue;
            }
            _ => continue,
        }
        let Some(lock) = lock_for(&path) else {
            continue;
        };
        let parsed = fs::read(&path)
            .map_err(Failure::from)
            .and_then(|b| Ok(serde_json::from_slice::<RecoveryCopy>(&b)?));
        match parsed {
            Ok(copy) if !copy.project.pages.is_empty() => found.push(PendingRecovery {
                path,
                copy,
                _lock: lock,
            }),
            other => {
                let reason = other
                    .err()
                    .map_or_else(|| "projeto sem folhas".into(), |e| e.to_string());
                append_log_to(
                    &dir.with_file_name("erros.log"),
                    &format!("Cópia ilegível {}: {reason}", path.display()),
                );
                // Fica em disco para análise, sem voltar a ser oferecida.
                let _ = fs::rename(&path, path.with_extension("invalido"));
            }
        }
    }
    found.sort_by_key(|p| std::cmp::Reverse(p.copy.saved_at_unix));
    found
}

/// Diretório de estado do aplicativo (registro de falhas e cópias de recuperação).
pub fn state_dir() -> PathBuf {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("RUSTSIMU_STATE_DIR") {
        return dir;
    }
    #[cfg(windows)]
    let base = var("LOCALAPPDATA").map(|d| d.join("RustSimu"));
    #[cfg(target_os = "macos")]
    let base = var("HOME").map(|d| d.join("Library/Application Support/RustSimu"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = var("XDG_STATE_HOME")
        .or_else(|| var("HOME").map(|d| d.join(".local/state")))
        .map(|d| d.join("rustsimu"));
    base.unwrap_or_else(|| std::env::temp_dir().join("rustsimu"))
}

pub fn recovery_dir() -> PathBuf {
    state_dir().join("recuperacao")
}

pub fn log_path() -> PathBuf {
    state_dir().join("erros.log")
}

/// Acrescenta uma entrada ao registro de falhas. Nunca falha nem entra em pânico.
pub fn append_log(message: &str) {
    append_log_to(&log_path(), message);
}

fn append_log_to(path: &Path, message: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if fs::metadata(path).is_ok_and(|m| m.len() > MAX_LOG_BYTES) {
        let _ = fs::rename(path, path.with_extension("log.antigo"));
    }
    if let Ok(mut file) = File::options().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "[unix {}] RustSimu {} ({})\n{message}\n",
            now_unix(),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
        );
    }
}

/// Faz com que qualquer pânico fique registrado, incluindo a pilha de chamadas.
pub fn install_panic_log() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let trace = std::backtrace::Backtrace::force_capture();
        append_log(&format!("{info}\n{trace}"));
        default_hook(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SchematicDocument;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rustsimu_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn project() -> ProjectDocument {
        ProjectDocument::from_single_document("Folha 1", SchematicDocument::default())
    }

    #[test]
    fn copia_so_e_oferecida_depois_de_a_sessao_terminar() {
        let dir = temp_dir("recuperacao");
        let (mut first, pending) = RecoverySession::start(&dir).unwrap();
        assert!(pending.is_empty());
        first
            .store(project(), Some(PathBuf::from("/x/motor.json")))
            .unwrap();

        let (_second, pending) = RecoverySession::start(&dir).unwrap();
        assert!(pending.is_empty(), "a primeira janela ainda está aberta");

        drop(first);
        let (_third, mut pending) = RecoverySession::start(&dir).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].copy.display_name(), "motor.json");

        pending.remove(0).discard();
        let (_fourth, pending) = RecoverySession::start(&dir).unwrap();
        assert!(pending.is_empty(), "uma cópia descartada não volta");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn salvar_apaga_a_copia() {
        let dir = temp_dir("limpeza");
        let (mut session, _) = RecoverySession::start(&dir).unwrap();
        session.store(project(), None).unwrap();
        session.clear();
        drop(session);
        assert!(RecoverySession::start(&dir).unwrap().1.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copia_corrompida_e_posta_de_lado() {
        let root = temp_dir("corrompida");
        let dir = root.join("recuperacao");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("1-1.json"), b"{ quebrado").unwrap();
        let found = collect_abandoned(&dir);
        assert!(found.is_empty());
        assert!(dir.join("1-1.invalido").exists());
        assert!(root.join("erros.log").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn registro_de_falhas_acumula_entradas() {
        let dir = temp_dir("log");
        let log = dir.join("erros.log");
        append_log_to(&log, "primeira");
        append_log_to(&log, "segunda");
        let text = fs::read_to_string(&log).unwrap();
        assert!(text.contains("primeira") && text.contains("segunda"));
        let _ = fs::remove_dir_all(&dir);
    }
}
