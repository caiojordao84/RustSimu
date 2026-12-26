use super::*;

fn renamed(own: &[&str], used: &[&str]) -> Vec<String> {
    let own: Vec<String> = own.iter().map(|t| t.to_string()).collect();
    let names: HashSet<String> = used.iter().map(|t| tag_key(t)).collect();
    let clash = names.clone();
    let map = free_tags(&own, Taken { names, clash }, None);
    own.iter().map(|t| map[&tag_key(t)].clone()).collect()
}

#[test]
fn as_tags_livres_ficam_e_as_repetidas_andam_juntas() {
    let same = ["-S0", "-S1", "-KM1"];
    assert_eq!(renamed(&same, &["-M1"]), same);
    assert_eq!(
        renamed(&["-S0", "-S1", "-KM1"], &["S0", "S1"]),
        ["-S2", "-S3", "-KM1"]
    );
    assert_eq!(renamed(&["KM1", "KM2"], &["-KM2", "-KM1"]), ["KM3", "KM4"]);
    // O zero à esquerda, o que vem depois do número e o local à frente ficam.
    assert_eq!(renamed(&["-K01A"], &["-K01A"]), ["-K02A"]);
    assert_eq!(renamed(&["=A1+Q1-KM1"], &["=A1+Q1-KM1"]), ["=A1+Q1-KM2"]);
    assert_eq!(renamed(&["-X1:1", "-X1:2"], &["-X1:2"]), ["-X2:1", "-X2:2"]);
    assert_eq!(
        renamed(&["MOTOR", "MOTOR1", "MOTOR2"], &["MOTOR"]),
        ["MOTOR3", "MOTOR1", "MOTOR2"]
    );
}

#[test]
fn o_circuito_de_ar_muda_inteiro() {
    let own = ["1A1", "1V1", "1S1", "1S2", "-1Y1"];
    // Basta uma repetida para mudarem todas, e para um circuito que ninguém usa.
    assert_eq!(
        renamed(&own, &["1A1", "2Z3"]),
        ["3A1", "3V1", "3S1", "3S2", "-3Y1"]
    );
    assert_eq!(renamed(&own, &["1A2"]), own);
    assert_eq!(renamed(&["1.0", "1.1"], &["1.0"]), ["2.0", "2.1"]);
    // A alimentação tem o número dela.
    assert_eq!(
        renamed(&["0Z1", "0P1", "1A1"], &["0Z1", "1A1"]),
        ["0Z2", "0P1", "2A1"]
    );
}
