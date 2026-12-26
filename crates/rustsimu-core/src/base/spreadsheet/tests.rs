use super::*;

fn texts(rows: &[Vec<Value>]) -> Vec<Vec<String>> {
    let row = |r: &Vec<Value>| r.iter().map(|v| v.text().into_owned()).collect();
    rows.iter().map(row).collect()
}

fn one(bytes: &[u8]) -> Vec<Vec<String>> {
    let sheets = read(bytes).unwrap();
    assert_eq!(sheets.len(), 1);
    texts(&sheets[0].rows)
}

#[test]
fn csv_com_qualquer_separador_e_codificacao() {
    let expected = vec![
        vec!["Referência", "Descrição", "Preço"],
        vec!["LC1D09P7", "Contactor 9 A; 230 V", "24,50 €"],
        vec!["TUBO", "1/2\" x 3 m", "1.234,00 €"],
    ];
    for d in [";", ",", "\t", "|"] {
        let quoted = |rows: &[Vec<&str>]| {
            let field = |f: &&str| format!("\"{}\"", f.replace('"', "\"\""));
            let line = |r: &Vec<&str>| r.iter().map(field).collect::<Vec<_>>().join(d);
            rows.iter().map(line).collect::<Vec<_>>().join("\r\n")
        };
        let text = quoted(&expected);
        assert_eq!(one(text.as_bytes()), expected, "{d}");
        assert_eq!(one(format!("\u{feff}{text}\n\n").as_bytes()), expected);
        assert_eq!(one(&crate::base::cp1252::encode_cp1252(&text)), expected);
        let wide = format!("\u{feff}{text}");
        let wide: Vec<u8> = wide.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(one(&wide), expected);
    }
    // Sem aspas, com vírgulas nos preços e linhas de tamanhos diferentes.
    let plain = "Tabela 2026\n\nRef;Nome;PVP\nA1;Tubo 1/2\" x 3;12,5\nA2;;3,75\n";
    let rows = one(plain.as_bytes());
    assert_eq!(rows[0], ["Tabela 2026"]);
    assert_eq!(rows[2], ["A1", "Tubo 1/2\" x 3", "12,5"]);
    assert_eq!(rows[3], ["A2", "", "3,75"]);
    assert_eq!(one(b"sep=|\r\na|b;c;d\r\n"), [["a", "b;c;d"]]);
}

#[test]
fn o_que_nao_e_tabela_diz_se_logo() {
    let old = [&[0xd0, 0xcf, 0x11, 0xe0][..], &[0; 600]].concat();
    assert!(read(&old).unwrap_err().to_string().contains(".xls"));
    for bytes in [
        &b"%PDF-1.7 a;b"[..],
        b"\x89PNG\r\n\x1a\n\0\0",
        b"PK\x03\x04",
    ] {
        assert!(read(bytes).is_err());
    }
    assert!(read(b"").unwrap()[0].rows.is_empty());
}

/// Um livro como o Excel o escreve, com o que lhe pusermos na folha.
fn book(sheet: &str) -> Vec<u8> {
    let files = [
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0"?><workbook xmlns="m" xmlns:r="r"><sheets><sheet name="Capa" sheetId="1" state="hidden" r:id="rId2"/><sheet name="Preços &amp; mais" sheetId="2" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="p"><Relationship Id="rId1" Type="x/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="rId2" Type="x/worksheet" Target="/xl/worksheets/sheet1.xml"/><Relationship Id="rId3" Type="x/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#,
        ),
        (
            "xl/sharedStrings.xml",
            r#"<sst xmlns="m"><si><t>Ref</t></si><si><r><t>Con</t></r><r><rPr><b/></rPr><t xml:space="preserve">tactor &lt;9 A&gt; &#169;</t></r><rPh sb="0" eb="1"><t>zzz</t></rPh></si><si/></sst>"#,
        ),
        ("xl/worksheets/sheet1.xml", "<worksheet/>"),
        ("xl/worksheets/sheet2.xml", sheet),
    ];
    let files = files.map(|(n, t)| (n.to_string(), t.as_bytes().to_vec()));
    crate::base::archive::zip(&files).unwrap()
}

#[test]
fn excel_com_textos_partilhados_formulas_e_celulas_em_falta() {
    let sheet = r#"<worksheet xmlns="m"><sheetData>
            <row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="inlineStr"><is><t>Preço</t></is></c></row>
            <row r="2"/>
            <row r="4"><c r="A4" t="s"><v>1</v></c><c r="B4" s="3"/><c r="C4"><f>B4*2</f><v>24.100000000000001</v></c><c r="D4" t="e"><v>#N/A</v></c><c r="AA4" t="str"><f>A4</f><v>fim</v></c></row>
            <row><c><v>3606480</v></c><c s="1"/><c><v>0.5</v></c></row>
            </sheetData></worksheet>"#;
    let sheets = read(&book(sheet)).unwrap();
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "Preços & mais");
    let rows = texts(&sheets[0].rows);
    assert_eq!(rows[0], ["Ref", "", "Preço"]);
    assert_eq!(rows[1][..4], ["Contactor <9 A> ©", "", "24.1", ""]);
    assert_eq!((rows[1].len(), rows[1][26].as_str()), (27, "fim"));
    assert_eq!(rows[2], ["3606480", "", "0.5"]);
    assert_eq!(sheets[0].rows[2][2], Value::Number(0.5));
    // Também com prefixo em todos os elementos.
    let prefixed = r#"<x:worksheet xmlns:x="m"><x:sheetData><x:row><x:c r="B1" t="s"><x:v>0</x:v></x:c></x:row></x:sheetData></x:worksheet>"#;
    let sheets = read(&book(prefixed)).unwrap();
    assert_eq!(texts(&sheets[0].rows), [["", "Ref"]]);
    assert!(read(&book("<worksheet><row><c></row>")).is_err());
}

#[test]
fn as_colunas_tem_as_letras_do_excel() {
    for (n, name) in [(0, "A"), (25, "Z"), (26, "AA"), (701, "ZZ"), (702, "AAA")] {
        assert_eq!(letters(n), name);
        assert_eq!(column(&format!("{name}7")), Some(n));
    }
    assert_eq!(column("12"), None);
}
