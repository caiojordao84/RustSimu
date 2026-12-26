use super::*;
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rustsimu_paths_test_{}_{}",
        label,
        std::process::id()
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
fn rustsimu_data_dir_resolves_symbols_and_resources() {
    let _guard = ENV_LOCK.lock().expect("lock env");
    let prev = std::env::var_os("RUSTSIMU_DATA_DIR");

    let temp = make_temp_dir("datadir");
    let symbols_dir = temp.join(SYMBOLS);
    let nested_dir = symbols_dir.join(crate::base::paths::IEC);
    std::fs::create_dir_all(&nested_dir).expect("create nested symbols dir");
    std::fs::write(nested_dir.join(crate::base::paths::LIBRARY_FILE), "").expect("write library");
    std::fs::write(nested_dir.join("motor.svg"), "<svg/>").expect("write svg");

    std::env::set_var("RUSTSIMU_DATA_DIR", &temp);

    let found_symbols = find_symbols_dir();
    assert_eq!(found_symbols.as_deref(), Some(symbols_dir.as_path()));

    let resolved_svg = resolve_resource_path("simbolos/IEC/motor.svg");
    assert_eq!(
        resolved_svg.as_deref(),
        Some(nested_dir.join("motor.svg").as_path())
    );

    match prev {
        Some(val) => std::env::set_var("RUSTSIMU_DATA_DIR", val),
        None => std::env::remove_var("RUSTSIMU_DATA_DIR"),
    }
    let _ = std::fs::remove_dir_all(&temp);
}
