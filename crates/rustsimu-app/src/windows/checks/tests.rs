use super::*;
use rustsimu_core::project::checks::Kind;

fn finding(kind: Kind, item: i32) -> Finding {
    Finding {
        kind,
        page: 1,
        item,
        at: (0, 0),
        title: "-KM1".into(),
        detail: String::new(),
        place: "2.C4".into(),
    }
}

#[test]
fn cada_linha_leva_ao_seu_aviso_e_um_tipo_nao_esconde_os_outros() {
    let lang = AppLanguage::Pt;
    let mut found = vec![finding(Kind::LooseWire, 7)];
    found.extend((0..80).map(|i| finding(Kind::Unlinked, i)));
    found.push(finding(Kind::NoTag, 99));
    let (rows, targets) = list(lang, &found, Some(1));
    assert_eq!(rows.len(), targets.len());
    // Três títulos, os avisos e "E mais 30".
    assert_eq!(rows.len(), 3 + 1 + MAX_OF_KIND + 1 + 1);
    assert_eq!(targets.last(), Some(&Some(81)));
    assert_eq!(targets[1], Some(0));
    assert!(rows[0].error && !rows[2].error);
    assert_eq!(rows[2].count, "80");
    assert!(rows[3].last);
    assert_eq!(rows.iter().filter(|r| r.last).count(), 1);
    assert_eq!(rows[1].place, "Folha 2 (2.C4)");
    assert_eq!(summary(lang, 1, 0, 1), "1 a corrigir · 1 folha verificada");
    assert_eq!(summary(lang, 0, 0, 3), "3 folhas verificadas");
}
