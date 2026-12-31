//! O que todas as peças da biblioteca cumprem, tenham ou não a sua própria prova.

use crate::comum::bancada::Bench;
use crate::comum::every_part;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::export::{export_to_dxf, export_to_svg, ExportOptions};
use rustsimu_core::library::{part_svg, LibraryPart};
use rustsimu_core::model::{SchematicDocument, SchematicItem, TUBO};
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::sim::{is_item_manual, step_simulation};
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::params::{self, Kind, Param};
use rustsimu_core::symbols::pneu::{alimentacao_oleo, cilindro};
use rustsimu_core::text::i18n::AppLanguage;

const PASSO: i32 = 3;

/// Só a peça, na folha, com o que o programa lhe dá ao colocá-la.
fn alone(part: &LibraryPart, orientation: i32) -> Bench {
    let mut b = Bench::new(1);
    b.put(part, "-P1", (150, 150), orientation);
    b
}

fn sheet_of(b: &mut Bench) -> &mut SchematicDocument {
    b.doc(0)
}

#[test]
fn os_bornes_ficam_na_grelha_nas_oito_orientacoes() {
    let mut wrong = Vec::new();
    for part in every_part() {
        let mut upright = Vec::new();
        for orientation in 0..8 {
            let mut b = alone(&part, orientation);
            let mut points = item_pin_points(&sheet_of(&mut b).items[0]);
            if orientation == 0 {
                upright = distances(&points);
            }
            if points.iter().any(|(x, y)| x % PASSO != 0 || y % PASSO != 0) {
                wrong.push(format!("{} {orientation}: fora da grelha", part.code()));
            }
            if distances(&points) != upright {
                wrong.push(format!("{} {orientation}: deformada", part.code()));
            }
            let total = points.len();
            points.sort_unstable();
            points.dedup();
            if points.len() != total {
                wrong.push(format!("{} {orientation}: bornes sobrepostos", part.code()));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Os quadrados das distâncias do primeiro borne aos outros: rodar e espelhar não as muda.
fn distances(points: &[(i32, i32)]) -> Vec<i32> {
    let Some(&(x0, y0)) = points.first() else {
        return Vec::new();
    };
    points
        .iter()
        .map(|(x, y)| (x - x0).pow(2) + (y - y0).pow(2))
        .collect()
}

/// Um valor do ajuste que não é o inicial.
fn another(param: &Param) -> String {
    match param.kind {
        Kind::Switch(on) => u8::from(!on).to_string(),
        Kind::Number {
            min, max, start, ..
        } => {
            let value = if start == max { min } else { max };
            value.to_string()
        }
        Kind::Text(_) => "1S9".into(),
        Kind::Choice { options, start } => options[(start + 1) % options.len()].0.to_string(),
    }
}

/// O que tem de voltar igual de um ficheiro.
fn essentials(item: &SchematicItem) -> impl PartialEq + std::fmt::Debug + use<> {
    // O conceito sai do tipo da peça: um ficheiro sem ele recebe-o ao abrir.
    let concept = global_concept_dictionary().resolve_item(item);
    let concept = concept.map(|r| r.concept.concept_id.clone());
    (
        (item.tipo, item.x1, item.y1, item.orientation),
        (item.value.clone(), item.pins.clone()),
        (item.symbol_id.clone(), concept),
        (item.subvariant, item.extra_int1, item.params.clone()),
    )
}

#[test]
fn guardar_e_reabrir_devolve_a_peca_com_os_seus_ajustes() {
    let mut b = Bench::new(1);
    let parts = every_part();
    for (i, part) in parts.iter().enumerate() {
        let i = i as i32;
        let tag = format!("-P{i}");
        b.put(part, &tag, (60 + 90 * (i % 20), 60 + 90 * (i / 20)), i % 8);
        let item = sheet_of(&mut b).items.last().unwrap();
        let Some(declared) = params::of(item) else {
            continue;
        };
        let before = essentials(item);
        for param in declared.params {
            b.change(&tag, Change::Param(param.key, another(param)));
        }
        for fault in declared.faults {
            b.change(&tag, Change::Fault(fault.key, true));
        }
        let changed = sheet_of(&mut b).items.last().unwrap();
        let has_any = !declared.params.is_empty() || !declared.faults.is_empty();
        assert_eq!(essentials(changed) != before, has_any, "{tag}: nada mudou");
    }
    for format in ["toml", "json", "qet"] {
        let mut back = b.reopened(format);
        for (i, part) in parts.iter().enumerate() {
            let tag = format!("-P{i}");
            let find = |doc: &SchematicDocument| {
                let mut items = doc.items.iter().filter(|x| x.tag == tag);
                let item = items.next().map(essentials);
                assert!(items.next().is_none(), "{format} {}: repetida", part.code());
                item
            };
            let (sent, came) = (find(sheet_of(&mut b)), find(sheet_of(&mut back)));
            assert_eq!(came, sent, "{format} {}", part.code());
        }
    }
}

#[test]
fn todas_se_desenham_e_se_exportam() {
    let options = ExportOptions::default();
    let empty = SchematicDocument::default();
    let sizes = [
        export_to_svg(&empty, None, options).len(),
        export_to_dxf(&empty, None, options).len(),
    ];
    for part in every_part() {
        let code = part.code();
        for dark in [false, true] {
            let svg = part_svg(&part, dark).unwrap_or_default();
            assert!(svg.contains("<svg"), "{code}: sem miniatura");
        }
        let mut b = alone(&part, 0);
        let doc = sheet_of(&mut b);
        let out = [
            export_to_svg(doc, None, options).len(),
            export_to_dxf(doc, None, options).len(),
        ];
        assert!(out[0] > sizes[0] && out[1] > sizes[1], "{code}: {out:?}");
    }
}

#[test]
fn encontram_se_pelo_nome_nas_quatro_linguas() {
    use rustsimu_core::library::{fluid_entries, matches_fluid, matches_symbol};
    use rustsimu_core::symbols::find_symbol_ref;
    let fluids: Vec<_> = (0..=4).flat_map(fluid_entries).collect();
    for part in every_part() {
        for lang in AppLanguage::ALL {
            let name = part.name(lang);
            assert!(!name.trim().is_empty(), "{} {lang:?}", part.code());
            let query = name.to_lowercase();
            let found = match &part {
                LibraryPart::Native(tipo) => {
                    matches_symbol(find_symbol_ref(*tipo).unwrap(), &query)
                }
                LibraryPart::Fluid(class) => (fluids.iter().filter(|e| e.classe == class.as_str()))
                    .any(|e| matches_fluid(e, lang, &query)),
                _ => true,
            };
            assert!(found, "{} {lang:?}: «{name}» não se encontra", part.code());
        }
    }
}

/// O que entrega energia por si: é o seu trabalho.
fn is_supply(part: &LibraryPart) -> bool {
    match part {
        // O operacional de três bornes tem a alimentação dentro dele. Um bloco em diagrama faz
        // contas: não tem bornes de alimentação, e a saída existe sempre.
        LibraryPart::Native(tipo) => matches!(tipo, 3000..=3037 | 1103 | 1144..=1152),
        LibraryPart::Fluid(class) => {
            let air = matches!(class.as_str(), "PPE1" | "ACOMP" | "ACOMV");
            air || alimentacao_oleo::tem_reservatorio(class)
        }
        _ => false,
    }
}

/// Peças que ainda dão energia sem a receberem, e a parte do plano em que se corrigem. Quando uma
/// passa a cumprir, o teste obriga a tirá-la daqui.
pub const AINDA_FALHAM: &[(&str, &str)] = &[];

/// Um fio ou um tubo solto em cada borne, sem nenhuma alimentação: nada recebe energia nem se
/// mexe, também com os comandos atuados.
#[test]
fn sem_alimentacao_nada_funciona() {
    let mut wrong = Vec::new();
    for part in every_part().iter().filter(|p| !is_supply(p)) {
        let mut b = alone(part, 0);
        let doc = sheet_of(&mut b);
        for (x, y) in item_pin_points(&doc.items[0]) {
            for tipo in [4000, TUBO] {
                let id = doc.next_id();
                let stub = SchematicItem::new_wire(id, tipo, x, y, x, y - 300 - 3 * id);
                doc.items.push(stub);
            }
        }
        let item = doc.items[0].clone();
        let mut works = false;
        for pressed in [false, true] {
            if pressed && is_item_manual(&item) {
                doc.sim.get_mut(item.id).manual_latched = true;
            }
            // Ao começar, a peça vai para a posição inicial dela.
            step_simulation(doc, 100);
            let start = doc.sim.get(item.id).timer_elapsed_ms;
            for _ in 0..30 {
                step_simulation(doc, 100);
            }
            let s = doc.sim.get(item.id);
            let energy = doc.items[1..].iter().any(|line| {
                let kpa = doc.sim.tube_reading(line.id).map_or(0, |r| r.kpa);
                doc.sim.get(line.id).potential.is_energized() || kpa > 0
            });
            let moves = s.motor_dir != 0 || (part_moves(part) && s.timer_elapsed_ms != start);
            works |= energy || moves;
        }
        let known = AINDA_FALHAM.iter().any(|(code, _)| *code == part.code());
        if works != known {
            wrong.push(match known {
                true => format!("{}: já cumpre; tirar da lista", part.code()),
                false => format!("{}: funciona sem alimentação", part.code()),
            });
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Os cilindros, os rotativos e os músculos guardam o curso no contador de tempo.
fn part_moves(part: &LibraryPart) -> bool {
    matches!(part, LibraryPart::Fluid(c) if cilindro::tem_curso(c) || c.starts_with("HCIL"))
}
