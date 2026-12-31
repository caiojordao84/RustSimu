use super::*;
use crate::symbols::svg_symbol::parse_svg_content;
use std::collections::HashSet;

fn desenho(classe: &str, n: u64) -> String {
    estado(classe, n).expect(classe).1()
}

/// O desenho sem as linhas do nome dele.
fn corpo(svg: &str) -> String {
    svg.lines().skip(3).collect()
}

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for n in 0..16 {
            let desenho = desenho(classe, n);
            let bornes = crate::symbols::pneu::svg_editaveis::bornes(&desenho, &[]);
            assert_eq!(bornes, repouso, "{classe} {n}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
    let nomes: Vec<&str> = PECAS.iter().map(|p| p.0).collect();
    assert_eq!(nomes, CLASSES);
}

/// Cada estado vê-se: nenhum se desenha como outro.
#[test]
fn cada_estado_tem_o_seu_desenho() {
    let quantos = |classe: &str| match classe {
        COMANDO_MANUAL => vec![0, 1, 2, 4, 8, 5, 6, 9, 10],
        ANTICHOQUE => (0..16).collect(),
        DUPLA | DUPLA_MOLA | CORTE | CARTUCHO_ABRE | CARTUCHO_FECHA => (0..4).collect(),
        c => (0..estados(c).unwrap().len() as u64).collect::<Vec<_>>(),
    };
    for classe in CLASSES {
        let estados = quantos(classe);
        let vistos: HashSet<String> = (estados.iter())
            .map(|n| corpo(&desenho(classe, *n)))
            .collect();
        assert_eq!(vistos.len(), estados.len(), "{classe}");
    }
}

/// As duas retenções, os dois ramais e as duas alavancas mexem-se cada um por si.
#[test]
fn as_partes_juntam_se_no_mesmo_desenho() {
    let tudo = desenho(ANTICHOQUE, 0b1001);
    // A seta da limitadora de A alinhada, e a esfera da retenção de B fora do assento.
    assert!(tudo.contains(r#"<line x1="56" y1="67""#), "{tudo}");
    assert!(tudo.contains(r#"<circle cx="173.657""#), "{tudo}");
    assert!(tudo.contains(r#"<line x1="128" y1="67""#), "{tudo}");
    assert_eq!(desenho(DUPLA, 3).matches(r#"cy="31.515" r="6""#).count(), 2);
}

/// Com a alavanca montada a 90°, ela diz o contrário do corpo.
#[test]
fn a_alavanca_trocada_nao_muda_o_corpo() {
    let grupo = |svg: &str, nome: &str| {
        let i = svg.find(&format!("<g id=\"{nome}\">")).unwrap();
        let grupo = &svg[i..i + svg[i..].find("</g>").unwrap()];
        grupo.lines().map(str::to_owned).collect::<Vec<_>>()
    };
    for fechada in [false, true] {
        let certa = desenho(CORTE, estado_do_corte(fechada, false));
        let trocada = desenho(CORTE, estado_do_corte(fechada, true));
        let outra = desenho(CORTE, estado_do_corte(!fechada, false));
        assert_eq!(grupo(&certa, "Body"), grupo(&trocada, "Body"));
        assert_eq!(grupo(&outra, "Lever"), grupo(&trocada, "Lever"));
    }
}

/// O limitador de um cartucho vê-se também em repouso.
#[test]
fn o_limitador_de_curso_desenha_se_em_repouso_e_atuado() {
    for classe in [CARTUCHO_ABRE, CARTUCHO_FECHA] {
        for atuado in [false, true] {
            for limitador in [false, true] {
                let svg = desenho(classe, estado_do_cartucho(atuado, limitador));
                assert_eq!(svg.contains(LIMITADOR), limitador, "{classe} {atuado}");
            }
        }
    }
}

/// Duas peças da mesma família nunca se desenham iguais.
#[test]
fn cada_peca_tem_o_seu_desenho() {
    let todos: HashSet<String> = (CLASSES.iter())
        .map(|classe| corpo(&svg(classe, 0.0).unwrap().0))
        .collect();
    assert_eq!(todos.len(), CLASSES.len());
}

/// O mesmo desenho com os fins de linha do Windows: o grupo entra na mesma, e no mesmo sítio.
#[test]
fn o_grupo_entra_com_qualquer_fim_de_linha() {
    let estados = estados(CARTUCHO_ABRE).unwrap();
    let unix = |k: usize| estados[k].replace("\r\n", "\n");
    let windows = |k: usize| unix(k).replace('\n', "\r\n");
    let certo = com_o_grupo(&unix(0), &unix(2), LIMITADOR);
    assert!(certo.contains(LIMITADOR));
    let outro = com_o_grupo(&windows(0), &windows(2), LIMITADOR);
    assert_eq!(outro.replace("\r\n", "\n"), certo);
}
