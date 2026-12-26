use super::*;

const ALL: [AppLanguage; 4] = AppLanguage::ALL;

/// As frases de `failure!(…)` e do `ct-parser` lidas no código: uma nova sem tradução falha.
#[test]
fn todas_as_mensagens_tecnicas_tem_traducao() {
    fn visit(dir: &std::path::Path, found: &mut usize) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for marker in [concat!("failure", "!("), concat!("ErroParse", "::new(")] {
                    for rest in text.split(marker).skip(1) {
                        let Some(rest) = rest.trim_start().strip_prefix('"') else {
                            continue;
                        };
                        let key = rest.split('"').next().unwrap();
                        // O PIC.BIN vem embutido no programa: os erros dele não chegam à tela.
                        if path.ends_with("pic.rs") {
                            continue;
                        }
                        assert_ne!(AppLanguage::En.tr(key), key, "sem tradução: {key}");
                        *found += 1;
                    }
                }
            }
        }
    }
    let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = core.join("../..");
    let mut found = 0;
    visit(&core.join("src"), &mut found);
    visit(&root.join("crates/rustsimu-app/src"), &mut found);
    visit(&root.join("crates/ct-parser/src"), &mut found);
    assert!(found > 60, "só {found} mensagens encontradas");
}

#[test]
fn causa_aninhada_segue_o_idioma_e_o_nome_do_arquivo_fica_intacto() {
    let error = failure!(
        "Falha ao ler '{}': {}",
        "Bomba {}: A.json";
        io::Error::from(io::ErrorKind::PermissionDenied)
    );
    assert_eq!(
        ALL.map(|lang| error.text_in(lang)),
        [
            "Falha ao ler 'Bomba {}: A.json': sem permissão de acesso",
            "Falha ao ler «Bomba {}: A.json»: sem permissão de acesso",
            "No se pudo leer «Bomba {}: A.json»: sin permiso de acceso",
            "Could not read “Bomba {}: A.json”: permission denied",
        ]
    );
    assert_eq!(error.to_string(), error.text_in(AppLanguage::Pt));
}

#[test]
fn erro_do_sistema_guarda_o_codigo() {
    let missing = std::env::temp_dir().join("rustsimu-nao-existe");
    let error = std::fs::read(missing).unwrap_err();
    let code = error.raw_os_error().unwrap();
    assert_eq!(
        Failure::from(error).text_in(AppLanguage::En),
        format!("file or folder not found (system code {code})")
    );
}

#[test]
fn json_toml_e_xml_indicam_a_posicao_uma_so_vez() {
    let json = serde_json::from_str::<Vec<u8>>("[1,\n x]").unwrap_err();
    assert_eq!(
        Failure::from(json).text_in(AppLanguage::Es),
        "error de sintaxis en la línea 2, columna 2 (detalle técnico: expected value)"
    );
    let source = "\"ç\" = 1\nb = ";
    let toml = toml::from_str::<toml::Table>(source).unwrap_err();
    assert!(Failure::toml(&toml, source)
        .text_in(AppLanguage::En)
        .starts_with("invalid content at line 2, column "));
    let xml = roxmltree::Document::parse("<a>\n<b></a>").unwrap_err();
    assert!(Failure::from(xml)
        .text_in(AppLanguage::PtPt)
        .starts_with("XML mal formado na linha 2, coluna "));
}

#[test]
fn ct_danificado_explica_se_nos_quatro_idiomas() {
    let error = crate::files::ct::schematic_from_ct_bytes(b"nada disto").unwrap_err();
    let texts = ALL.map(|lang| error.text_in(lang));
    assert!(texts.iter().all(|t| t.contains("COMPRESS")), "{texts:?}");
    assert!(texts[1].contains("ficheiro") && texts[2].contains("archivo"));
    let parse = ct_parser::Pagina::parse(b"nada").unwrap_err();
    assert_eq!(
        Failure::from(parse).text_in(AppLanguage::PtPt),
        "falta a secção PREVIEW"
    );
}
