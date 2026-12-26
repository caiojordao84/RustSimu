use super::*;

#[test]
fn sem_extensao_sai_em_toml() {
    assert_eq!(with_extension("a/b".into()), PathBuf::from("a/b.toml"));
    assert_eq!(with_extension("a/b.JSON".into()), PathBuf::from("a/b.JSON"));
    assert_eq!(with_extension("a/b.qet".into()), PathBuf::from("a/b.qet"));
    assert_eq!(
        with_extension("a/v1.2".into()),
        PathBuf::from("a/v1.2.toml")
    );
}
