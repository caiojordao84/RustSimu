// Ponte somente de leitura para a versão do rustsimu-core compilada pelo usuário.
use rustsimu_core::{
    symbols::svg_symbol::{parse_svg_content, resolve_svg_path, SvgShape},
    symbols::{
        find_symbol_ref, generate_svg_from_cmds, get_themed_symbol_svg_string, symbol_catalog,
    }};
use std::{env, fs, path::Path};

fn dump(category: &str, dir: &Path) {
    let mut count = 0;
    for s in symbol_catalog() {
        let group = format!("{:?}", s.category);
        if category != group && category != s.tipo.to_string() {
            continue;
        }
        let code = s.tipo;
        let off = get_themed_symbol_svg_string(s, false);
        let (source, on) = match s.svg_paths() {
            Some((_, p)) => (p.to_string(), fs::read_to_string(resolve_svg_path(p)).ok()),
            None if !s.active_cmds.is_empty() => (
                "active_cmds".to_owned(),
                Some(generate_svg_from_cmds(
                    s.name,
                    s.active_cmds,
                    &s.pins,
                    s.bounds,
                    "#111827",
                    true,
                )),
            ),
            _ => ("sem variante ativa direta".to_owned(), None),
        };
        fs::write(dir.join(format!("{code}-0.svg")), off).unwrap();
        if let Some(svg) = on {
            fs::write(dir.join(format!("{code}-1.svg")), svg).unwrap();
        } else {
            eprintln!("{code} requer inspeção manual da variante ativa ({source})");
        }
        let mut rows = vec![format!(
            "grupo\t{group}\npeca\t{code}\t{}\t{}\nativo\t{source}",
            s.name, s.default_value
        )];
        rows.push("indice\tnome\tx_px\ty_px\trotulo_x_px\trotulo_y_px".to_owned());
        for (i, p) in s.pins.iter().enumerate() {
            rows.push(format!(
                "{i}\t{}\t{}\t{}\t{}\t{}",
                p.default_label,
                p.conn_pos.0 * 8,
                p.conn_pos.1 * 8,
                p.label_pos.0 * 8,
                p.label_pos.1 * 8
            ));
        }
        fs::write(dir.join(format!("{code}.tsv")), rows.join("\n") + "\n").unwrap();
        println!("{code}  {}  ({} bornes)", s.name, s.pins.len());
        count += 1;
    }
    assert!(
        count > 0,
        "Categoria ou código ausente em symbol_catalog(). Verifique SymbolCategory."
    );
}

fn check(dir: &Path) {
    let mut count = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy();
        let Some((code, _)) = name.split_once("-A-") else {
            continue;
        };
        let code: i32 = code.parse().unwrap();
        let s = find_symbol_ref(code).unwrap_or_else(|| panic!("Código ausente {code}"));
        let xml = fs::read_to_string(&path).unwrap();
        let doc = parse_svg_content(&xml).unwrap_or_else(|e| panic!("{name} {e}"));
        let mut expected = s
            .pins
            .iter()
            .map(|p| (p.conn_pos.0 as f32, p.conn_pos.1 as f32))
            .collect::<Vec<_>>();
        let got = doc.terminals();
        if code == 3020 && expected.len() == 3 && got.len() == 6 {
            expected.extend([(0., 12.), (6., 12.), (12., 12.)]);
            eprintln!(
                "{name}  Exceção da Schuko. Três saídas são uma proposta, fora do catálogo atual."
            );
        }
        assert_eq!(got, expected, "Bornes de {name}");
        assert!(
            doc.pre_grid_terminals.is_empty(),
            "Reajuste inesperado em {name}"
        );
        assert!(doc.shapes.len() > got.len(), "Desenho vazio em {name}");
        // A letra e a fase de um motor são o símbolo. Nas outras peças um texto seria o nome de um borne.
        let texts: Vec<&str> = doc
            .shapes
            .iter()
            .filter_map(|x| match x {
                SvgShape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        let marks: &[&str] = match code {
            1000 | 1001 | 1004 => &["M", "3~"],
            1002 | 1008 => &["M", "1~"],
            1003 => &["M", "D 3~"],
            1005 => &["2M", "3~"],
            1006 | 1007 => &["M"],
            1010 => &["M", "1/3~"],
            1011 | 1012 => &["MPP"],
            _ => &[],
        };
        assert_eq!(texts, marks, "Texto no perfil elétrico em {name}");
        count += 1;
    }
    assert!(count > 0, "Use a pasta escrita por revisao.py extrair");
    println!("{count} propostas conferidas pelo leitor do núcleo.");
}

fn main() {
    let args: Vec<_> = env::args().collect();
    match args[1].as_str() {
        "catalogo" => dump(&args[2], Path::new(&args[3])),
        "validar" => check(Path::new(&args[2])),
        _ => panic!("Use nucleo.py"),
    }
}
