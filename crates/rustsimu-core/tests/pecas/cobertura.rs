//! O que a matriz e a paleta dão como feito existe mesmo: a peça, o desenho, os ajustes e o teste.
//!
//! Uma peça com uma coluna em `Feito` tem de cumprir o que essa coluna diz. As declarações de
//! ajustes comparam-se sempre com a ficha, mesmo antes de alguma coluna estar feita.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::comuns::AINDA_FALHAM;
use crate::excecoes::{adapted, of_sheet, ONE_DRAWING};
use crate::fichas::{own_sheets, sheets, table, Row, Sheet, SheetParam};
use rustsimu_core::files::ct::{cilindros_do_tipo, tipos_da_classe, vias_do_tipo};
use rustsimu_core::library::{part_svg, LibraryPart};
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::find_symbol_ref;
use rustsimu_core::symbols::params::{self, Kind, Param, PartParams};
use rustsimu_core::symbols::pneu::{
    blocos, bloqueio, proporcionais, sensores, tratamento, valvulas_fixas,
};
use rustsimu_core::text::i18n::AppLanguage;

const GATES: [&str; 5] = [
    "Desenho",
    "Simulação",
    "Ajustes e falhas",
    "Integração",
    "Aprovação",
];

/// O que o programa tem, para comparar com o que as tabelas dizem.
struct Program {
    sheets: HashMap<String, Sheet>,
    /// Os testes desta pasta: `módulo::nome`.
    tests: HashSet<String>,
    declared: Vec<PartParams>,
}

impl Program {
    fn read() -> Self {
        Self {
            sheets: sheets().into_iter().chain(own_sheets()).collect(),
            tests: tests_here(),
            declared: params::all().copied().collect(),
        }
    }

    fn declared_for(&self, code: &str) -> Option<&PartParams> {
        self.declared.iter().find(|p| p.part == code)
    }
}

/// Os testes que correm sempre: um ignorado não prova nada.
fn tests_here() -> HashSet<String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/pecas");
    let mut out = HashSet::new();
    for entry in std::fs::read_dir(&dir).expect("tests/pecas") {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        let mut marked = false;
        for line in text.lines().map(str::trim) {
            if line == "#[test]" {
                marked = true;
            } else if line.starts_with("#[ignore") {
                marked = false;
            } else if let Some(rest) = line.strip_prefix("fn ") {
                if std::mem::take(&mut marked) {
                    let name = rest.split('(').next().unwrap();
                    out.insert(format!("{module}::{name}"));
                }
            }
        }
    }
    out
}

/// A peça com este código da matriz ou da paleta: um tipo (`8000`) ou uma classe (`PAL1`).
fn part_of(code: &str) -> Option<LibraryPart> {
    // O código do manómetro de ar também é um número, mas é uma peça de fluidos.
    let fluid = LibraryPart::Fluid(code.to_string());
    let native = code.parse().ok().map(LibraryPart::Native);
    let all = crate::comum::every_part();
    all.into_iter()
        .find(|p| *p == fluid || Some(p) == native.as_ref())
}

/// O que falta a uma linha para ser verdade o que ela diz. `sheet` é o número da ficha, se a tem.
fn wrong(row: &Row, codes: &[String], sheet: Option<&str>, program: &Program) -> Vec<String> {
    let mut out = Vec::new();
    let done = |gate: &str| row[gate] == "Feito";
    for gate in GATES {
        if !["Por fazer", "Feito", "Não se aplica"].contains(&row[gate].as_str()) {
            out.push(format!("{gate}: valor desconhecido «{}»", row[gate]));
        }
    }
    if !GATES.into_iter().any(done) {
        return out;
    }
    let parts: Vec<LibraryPart> = codes.iter().filter_map(|c| part_of(c)).collect();
    // Um tubo ou uma derivação não estão na biblioteca: são ferramentas da folha.
    let tool = codes.is_empty()
        && row.get("Relação com a biblioteca").map(String::as_str) == Some("Ferramenta da folha");
    if tool && !tested(row, program) {
        out.push("ferramenta da folha sem um teste".into());
    }
    if (codes.is_empty() && !tool) || parts.len() != codes.len() {
        out.push(format!("a biblioteca não tem todas as peças {codes:?}"));
    }
    if done("Desenho") {
        out.extend(parts.iter().filter_map(drawing));
    }
    let test = row["Teste"].as_str();
    let tested = tested(row, program);
    if test != "—" && !tested {
        out.push(format!("não há nenhum teste «{test}» em tests/pecas"));
    }
    if (done("Simulação") || done("Ajustes e falhas")) && !tested {
        out.push("dada como simulada sem um teste".into());
    }
    if done("Integração") {
        out.extend(parts.iter().flat_map(names));
        out.extend(ct_classes(row, codes));
    }
    for code in codes.iter().filter(|_| done("Simulação")) {
        if AINDA_FALHAM.iter().any(|(c, _)| c.ends_with(code.as_str())) {
            out.push(format!("{code} ainda funciona sem alimentação"));
        }
    }
    out.extend(settings(row, codes, sheet, program));
    let open = |g: &str| row[g] == "Por fazer";
    if done("Aprovação") && GATES.into_iter().any(open) {
        out.push("aprovada com colunas por fazer".into());
    }
    out
}

fn tested(row: &Row, program: &Program) -> bool {
    program.tests.contains(&row["Teste"])
}

/// Um desenho nosso, em repouso e atuado.
fn drawing(part: &LibraryPart) -> Option<String> {
    let ours = match part {
        LibraryPart::Native(tipo) => find_symbol_ref(*tipo)
            .and_then(|s| s.svg_paths())
            .is_some_and(|(idle, active)| idle != active || ONE_DRAWING.contains(tipo)),
        part => part_svg(part, false).is_some(),
    };
    (!ours).then(|| format!("{}: sem desenho em cada estado", part.code()))
}

/// O nome tem de estar no catálogo das línguas.
fn names(part: &LibraryPart) -> Option<String> {
    let [pt, others @ ..] = AppLanguage::ALL.map(|lang| part.name(lang));
    // Siglas que se escrevem da mesma maneira nas quatro línguas.
    let translated = matches!(&pt[..], "DIAC" | "TRIAC") || others.iter().any(|name| *name != pt);
    (pt.trim().is_empty() || !translated).then(|| format!("{}: nome por traduzir", part.code()))
}

/// Cada classe `.ct` da linha entra como uma das peças dela.
fn ct_classes(row: &Row, codes: &[String]) -> Vec<String> {
    let Some(classes) = row.get("Classe CT relacionada") else {
        return Vec::new();
    };
    let classes = classes.split(',').map(str::trim);
    let classes = classes.filter(|c| !c.is_empty() && *c != "—");
    let enters = |class: &str| {
        // Não é uma peça: entra como tabela. Prova-o `files/ct/listas/tests.rs`.
        if class == "PART_LIST" {
            return row.get("Ficha").is_some_and(|f| f == "FS596");
        }
        let concept = global_concept_dictionary().get_by_fluidsim_class(class);
        let natives = tipos_da_classe(class);
        let native = (natives.first().copied()).or_else(|| concept.and_then(|c| c.cade_tipo));
        let native = native.map(|t| t.to_string());
        let code = native.or(concept.map(|_| class.to_string()));
        let other_name = tratamento::da_classe_do_ct(class).iter().copied();
        let other_name = other_name.chain(bloqueio::da_classe_do_ct(class));
        let other_name = other_name.chain(blocos::da_classe_do_ct(class));
        let other_name = other_name.chain(sensores::da_classe_do_ct(class));
        let other_name = other_name.chain(proporcionais::da_classe_do_ct(class));
        let mut other_name = other_name.chain(cilindros_do_tipo(class).iter().copied());
        // Uma válvula entra pela configuração que o ficheiro lhe dá, com as vias da classe.
        let ways = vias_do_tipo(class);
        let same_ways = |code: &String| {
            let bodies = valvulas_fixas::corpos(code);
            ways.is_some() && bodies.first().map(|b| b.cfg.vias) == ways
        };
        code.is_some_and(|code| codes.contains(&code))
            || natives.iter().any(|t| codes.contains(&t.to_string()))
            || codes.iter().any(same_ways)
            || other_name.any(|ours| codes.iter().any(|c| c == ours))
    };
    classes
        .filter(|class| !enters(class))
        .map(|class| format!("a classe {class} não entra como esta peça"))
        .collect()
}

fn settings(row: &Row, codes: &[String], sheet: Option<&str>, program: &Program) -> Vec<String> {
    let mut out = Vec::new();
    let Some((number, sheet)) = sheet.and_then(|n| Some((n, program.sheets.get(n)?))) else {
        return out;
    };
    let gate = row["Ajustes e falhas"].as_str();
    if gate == "Não se aplica" && *sheet != Sheet::default() {
        out.push("a ficha tem ajustes ou falhas: não pode ser «Não se aplica»".into());
    }
    if gate != "Feito" {
        return out;
    }
    for code in codes {
        match program.declared_for(code) {
            Some(part) if part.sheets.contains(&number) => {
                out.extend(differences(part, number, sheet));
            }
            _ => out.push(format!("{code} não declara os ajustes da {number}")),
        }
    }
    out
}

/// O que a declaração de uma peça tem de diferente da ficha.
fn differences(part: &PartParams, number: &str, sheet: &Sheet) -> Vec<String> {
    let sheet = &adapted(part.part, sheet);
    let part = &of_sheet(part, number);
    let mut out = compare("ajuste", part.params, &sheet.params);
    let ours: Vec<&str> = (part.faults.iter().map(|f| f.sheet_name))
        // Uma falha sem nome de ficha é nossa.
        .filter(|name| !name.is_empty())
        .collect();
    if ours != sheet.faults {
        out.push(format!("falhas {ours:?}; a ficha pede {:?}", sheet.faults));
    }
    let of_faults: Vec<Param> = (part.faults.iter().flat_map(|f| f.params).copied()).collect();
    out.extend(compare("ajuste de falha", &of_faults, &sheet.fault_params));
    let names = part.params.iter().chain(&of_faults).map(|p| p.name);
    for name in names.chain(part.faults.iter().map(|f| f.name)) {
        if AppLanguage::ALL.iter().all(|lang| lang.tr(name) == name) {
            out.push(format!("«{name}» não está no catálogo das línguas"));
        }
    }
    out
}

fn compare(what: &str, ours: &[Param], theirs: &[SheetParam]) -> Vec<String> {
    let mut out = Vec::new();
    // Um ajuste sem nome de ficha é nosso.
    let ours: Vec<&Param> = ours.iter().filter(|p| !p.sheet_name.is_empty()).collect();
    if ours.len() != theirs.len() {
        let (have, want) = (ours.len(), theirs.len());
        out.push(format!("{what}: tem {have}, a ficha pede {want}"));
    }
    for (param, wanted) in ours.iter().zip(theirs) {
        if param.sheet_name != wanted.name || !same_values(param.kind, wanted) {
            out.push(format!("{what}: {param:?}; a ficha pede {wanted:?}"));
        }
    }
    out
}

/// Se a faixa e o valor inicial são os da ficha: `0.1 ... 300 V`, `NA, NF` ou `0 ... 1`.
fn same_values(kind: Kind, wanted: &SheetParam) -> bool {
    let number = |text: &str| text.trim().parse::<f64>().ok();
    match kind {
        Kind::Switch(on) => {
            let start = match wanted.start.as_str() {
                "Inativo" | "Falso" | "0" => false,
                "Ativo" | "Verdadeiro" | "1" => true,
                _ => return false,
            };
            start == on && ["0 ... 1", "—"].contains(&wanted.range.as_str())
        }
        Kind::Number {
            unit,
            min,
            max,
            start,
        } => {
            let Some((low, rest)) = wanted.range.split_once(" ... ") else {
                return false;
            };
            let (high, their_unit) = rest.split_once(' ').unwrap_or((rest, ""));
            let theirs = [low, high, &wanted.start].map(number);
            theirs == [min, max, start].map(Some) && their_unit == unit
        }
        // Só nas peças em que os ajustes são nossos.
        Kind::Text(_) => false,
        Kind::Choice { options, start } => {
            // Uma opção pode ter uma vírgula no nome.
            let ours: Vec<&str> = options.iter().map(|(_, name)| *name).collect();
            ours.join(", ") == wanted.range && ours.get(start) == Some(&wanted.start.as_str())
        }
    }
}

fn codes_of(row: &Row, column: &str) -> Vec<String> {
    let codes = row[column].split(',').map(str::trim);
    codes
        .filter(|c| !c.is_empty() && *c != "—")
        .map(String::from)
        .collect()
}

#[test]
fn o_que_esta_feito_na_matriz_e_verdade() {
    let program = Program::read();
    let mut out = Vec::new();
    for row in table("Matriz.csv") {
        let sheet = row["Ficha"].as_str();
        assert!(program.sheets.contains_key(sheet), "{sheet} sem ficha");
        let codes = codes_of(&row, "Códigos da biblioteca própria");
        let wrong = wrong(&row, &codes, Some(sheet), &program);
        out.extend(wrong.iter().map(|w| format!("{sheet}: {w}")));
    }
    for row in table("Paleta.csv") {
        // Os códigos das válvulas configuráveis têm vírgulas: cada linha é uma peça só.
        let code = row["Tipo ou configuração"].clone();
        let own = Some(format!("RS{code}")).filter(|own| program.sheets.contains_key(own));
        let wrong = wrong(&row, std::slice::from_ref(&code), own.as_deref(), &program);
        out.extend(wrong.iter().map(|w| format!("{code}: {w}")));
    }
    assert!(out.is_empty(), "\n{}", out.join("\n"));
}

/// Uma peça nova na biblioteca entra na paleta, senão ficava por provar sem ninguém dar por isso.
#[test]
fn a_paleta_tem_todas_as_pecas_da_biblioteca() {
    let rows = table("Paleta.csv");
    let listed: HashSet<&str> = rows
        .iter()
        .map(|r| r["Tipo ou configuração"].as_str())
        .collect();
    assert_eq!(listed.len(), rows.len(), "há linhas repetidas");
    let parts = crate::comum::every_part();
    let codes: HashSet<String> = parts
        .iter()
        .map(|p| match p {
            LibraryPart::Native(tipo) => tipo.to_string(),
            LibraryPart::Fluid(class) => class.clone(),
            other => other.code(),
        })
        .collect();
    let codes: HashSet<&str> = codes.iter().map(String::as_str).collect();
    let missing: Vec<_> = codes.difference(&listed).collect();
    let extra: Vec<_> = listed.difference(&codes).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "faltam na paleta: {missing:?}; a mais: {extra:?}"
    );
}

#[test]
fn os_ajustes_declarados_sao_os_das_fichas() {
    let program = Program::read();
    for part in &program.declared {
        assert!(part_of(part.part).is_some(), "{} não existe", part.part);
        for number in part.sheets {
            let sheet = program.sheets.get(*number).expect(number);
            let out = differences(part, number, sheet);
            assert!(out.is_empty(), "{number}: {}", out.join("\n"));
        }
    }
}

/// O próprio teste de cobertura: estraga-se uma coisa de cada vez na primeira peça provada, e
/// cada estrago tem de se notar.
#[test]
fn estragar_qualquer_parte_nota_se() {
    let sheet = "FS460";
    let row = || {
        let mut row = table("Matriz.csv")
            .into_iter()
            .find(|r| r["Ficha"] == sheet)
            .unwrap();
        GATES.iter().for_each(|g| {
            row.insert(g.to_string(), "Feito".into());
        });
        row
    };
    let check = |row: &Row, program: &Program| {
        let codes = codes_of(row, "Códigos da biblioteca própria");
        wrong(row, &codes, Some(sheet), program)
    };
    let whole = check(&row(), &Program::read());
    assert!(whole.is_empty(), "inteira: {whole:?}");

    let cells = [
        ("Códigos da biblioteca própria", "7999"),
        ("Códigos da biblioteca própria", "—"),
        ("Classe CT relacionada", "E_S012"),
        ("Teste", "—"),
        ("Teste", "comandos::nao_existe"),
        ("Simulação", "Por fazer"),
        ("Ajustes e falhas", "Não se aplica"),
        ("Desenho", "Quase"),
    ];
    for (column, value) in cells {
        let mut row = row();
        row.insert(column.into(), value.into());
        let out = check(&row, &Program::read());
        assert!(!out.is_empty(), "{column} = {value} passou");
    }

    let part = *params::of_part("8000").unwrap();
    let spoilt_param = |kind: Kind| -> &'static [Param] {
        let param = Param {
            kind,
            ..part.params[0]
        };
        Box::leak(Box::new([param]))
    };
    let spoilt = [
        PartParams {
            sheets: &[],
            ..part
        },
        PartParams {
            params: &[],
            ..part
        },
        PartParams {
            faults: &part.faults[..1],
            ..part
        },
        PartParams {
            params: spoilt_param(Kind::Switch(true)),
            ..part
        },
        PartParams {
            params: spoilt_param(Kind::Number {
                unit: "V",
                min: 0.0,
                max: 1.0,
                start: 0.0,
            }),
            ..part
        },
    ];
    for declared in spoilt {
        let program = Program {
            declared: vec![declared],
            ..Program::read()
        };
        let out = check(&row(), &program);
        assert!(!out.is_empty(), "passou com {declared:?}");
    }
}

#[test]
fn as_faixas_das_fichas_leem_se() {
    let wanted = |range: &str, start: &str| SheetParam {
        name: String::new(),
        range: range.into(),
        start: start.into(),
    };
    let flow = Kind::Number {
        unit: "l/min",
        min: 1e-6,
        max: 5000.0,
        start: 60.0,
    };
    assert!(same_values(flow, &wanted("1e-6 ... 5000 l/min", "60")));
    assert!(!same_values(flow, &wanted("1e-6 ... 5000 l/s", "60")));
    assert!(!same_values(flow, &wanted("1e-6 ... 500 l/min", "60")));
    assert!(!same_values(flow, &wanted("1e-6 ... 5000 l/min", "61")));
    let contact = Kind::Choice {
        options: &[("no", "NA"), ("nc", "NF")],
        start: 0,
    };
    assert!(same_values(contact, &wanted("NA, NF", "NA")));
    assert!(!same_values(contact, &wanted("NA, NF", "NF")));
    assert!(!same_values(contact, &wanted("NA, NF, Comutador", "NA")));
}
