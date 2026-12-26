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
    assert_eq!(
        pending[0].copy.display_name_in(Default::default()),
        "motor.json"
    );

    pending.remove(0).discard();
    let (_fourth, pending) = RecoverySession::start(&dir).unwrap();
    assert!(pending.is_empty(), "uma cópia descartada não volta");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn um_simbolo_por_salvar_so_volta_quando_a_janela_dele_fecha() {
    let dir = temp_dir("simbolo");
    let (mut first, left) = SymbolCopy::start(&dir).unwrap();
    assert_eq!(left, None);
    first.store(Some("um".into())).unwrap();
    let (second, left) = SymbolCopy::start(&dir).unwrap();
    assert_eq!(left, None, "a primeira janela ainda está aberta");
    drop(second);

    drop(first);
    let (mut third, left) = SymbolCopy::start(&dir).unwrap();
    assert_eq!(left.as_deref(), Some("um"));
    third.store(left).unwrap();
    third.store(None).unwrap();
    drop(third);
    assert_eq!(SymbolCopy::start(&dir).unwrap().1, None, "salvou-se");
    assert_eq!(
        fs::read_dir(&dir).unwrap().count(),
        0,
        "não fica nada na pasta"
    );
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
