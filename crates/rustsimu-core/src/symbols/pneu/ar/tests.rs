use super::*;

#[test]
fn abertura_da_reguladora() {
    assert_eq!(abertura("30 %"), 30);
    assert_eq!(abertura("12,6%"), 13);
    assert_eq!(abertura("0"), 1);
    assert_eq!(abertura("250"), 100);
    assert_eq!(abertura(""), 50);
    assert_eq!(abertura("abc"), 50);
}
