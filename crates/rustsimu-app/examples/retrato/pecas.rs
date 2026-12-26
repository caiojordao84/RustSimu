//! A biblioteca: cada peça em todas as posições e formatos, as propriedades dela, os símbolos,
//! os blocos prontos, os modelos de legenda, a procura e os textos nas quatro línguas.

use std::collections::BTreeSet;
use std::path::Path;

use rustsimu_app::sheet::catalog::{Catalog, Row};
use rustsimu_app::sheet::editor::Editor;
use rustsimu_app::sheet::properties;
use rustsimu_core::editing::circuits;
use rustsimu_core::editing::circuits::Filling;
use rustsimu_core::editing::{hit_test_all, place_part_wired};
use rustsimu_core::export::{export_drawn_region_to_svg, export_to_dxf, ExportOptions};
use rustsimu_core::library::libraries::Libraries;
use rustsimu_core::library::{fluid_entries, part_svg, LibraryPart};
use rustsimu_core::model::parts_list::PartsList;
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::model::{ProjectPage, SchematicDocument};
use rustsimu_core::symbols::identity::item_bounds;
use rustsimu_core::symbols::pneu::valvula::ConfigValvula;
use rustsimu_core::symbols::{self, symbol_catalog};
use rustsimu_core::{
    files::conversion, files::qet_drawing, project::checks, sheet::title_block, symbols::canonical,
    text::help,
};

use crate::album::{Album, Folha};
use crate::projetos::{cena, folha, json, LINGUAS};
use crate::simulacao::{limpo, Diario};
use crate::Tarefa;

/// As chaves dos textos, tiradas do código quando se tira o retrato.
pub const CHAVES: &str = "chaves.txt";

const PROCURAS: [&str; 16] = [
    "motor",
    "km",
    "contato na",
    "bobina",
    "borne",
    "relé",
    "válvula 5/2",
    "cilindro",
    "fim de curso",
    "botão",
    "disjuntor",
    "siemens",
    "partida",
    "sensor",
    "13",
    "zzz",
];

pub fn tarefas<'a>(entrada: &Path, tarefas: &mut Vec<Tarefa<'a>>) {
    for (n, pecas) in symbol_catalog().chunks(12).enumerate() {
        let faz = move |album: &Album| {
            for peca in pecas {
                let mut f = Folha::nova(format!("pecas/{}.txt", peca.tipo));
                f.linha(format!("{peca:#?}"));
                for lang in LINGUAS {
                    f.valor("no nosso símbolo", &Symbol::from_ours(peca, lang));
                }
                retrata(f, album, &LibraryPart::Native(peca.tipo));
            }
        };
        tarefas.push((format!("peças {n}"), Box::new(faz)));
    }
    for dominio in [0, 1, 2] {
        for entrada in fluid_entries(dominio) {
            let classe = entrada.classe;
            let faz = move |album: &Album| {
                let mut f = Folha::nova(format!("pecas/{dominio}-{}.txt", limpo(entrada.classe)));
                f.linha(format!("{entrada:#?}"));
                retrata(f, album, &LibraryPart::Fluid(entrada.classe.to_string()));
            };
            tarefas.push((format!("peça {classe}"), Box::new(faz)));
        }
    }
    tarefas.push(("válvulas".into(), Box::new(valvulas)));
    let todos = &canonical::global_dictionary()
        .expect("os símbolos")
        .elements;
    for (n, simbolos) in todos.chunks(200).enumerate() {
        let faz = move |album: &Album| {
            let mut f = Folha::nova(format!("simbolos/{n:02}.txt"));
            for simbolo in simbolos {
                f.valor("símbolo", simbolo);
                let parte = LibraryPart::Qet(simbolo.id.clone());
                f.soma("miniatura", format!("{:?}", part_svg(&parte, true)));
                if simbolo.tipo.is_none() {
                    na_folha(&mut f, &parte, &[0]);
                }
            }
            album.guarda(f);
        };
        tarefas.push((format!("símbolos {n}"), Box::new(faz)));
    }
    for bloco in circuits::gallery() {
        let faz = move |album: &Album| blocos(album, bloco);
        tarefas.push((format!("bloco {}", bloco.card.name), Box::new(faz)));
    }
    tarefas.push(("legendas".into(), Box::new(legendas)));
    tarefas.push(("procura".into(), Box::new(procura)));
    let chaves = std::fs::read_to_string(entrada.join(CHAVES)).expect("as chaves dos textos");
    tarefas.push((
        "textos".into(),
        Box::new(move |album: &Album| textos(album, &chaves)),
    ));
}

/// O que há a dizer de uma peça da biblioteca.
fn retrata(mut f: Folha, album: &Album, parte: &LibraryPart) {
    for lang in LINGUAS {
        f.linha(parte.name(lang));
    }
    for dark in [false, true] {
        f.soma("miniatura", format!("{:?}", part_svg(parte, dark)));
    }
    na_folha(&mut f, parte, &[0, 1, 2, 3, 4, 5, 6, 7]);
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    if let Some(id) = place_part_wired(e.doc_mut(), parte, (150, 120), 0, true) {
        let item = e.item(id).expect("está na folha").clone();
        f.linha(format!("{item:#?}"));
        for lang in LINGUAS {
            f.linha(properties::title(lang, &item));
            for linha in properties::rows(lang, &e, &Libraries::default(), &item) {
                f.valor("linha", &linha);
            }
        }
    }
    album.guarda(f);
}

/// A peça posta na folha em cada uma das `posicoes`, desenhada parada e acionada.
fn na_folha(f: &mut Folha, parte: &LibraryPart, posicoes: &[i32]) {
    for &posicao in posicoes {
        let mut doc = SchematicDocument::default();
        let Some(id) = place_part_wired(&mut doc, parte, (150, 120), posicao, true) else {
            f.linha("não se põe na folha");
            return;
        };
        let item = doc.items[0].clone();
        f.linha(format!(
            "posição {posicao}: caixa {:?} TAG {:?} valor {:?} papel {:?} bornes {:?}",
            item_bounds(&item),
            rustsimu_core::sheet::tag::tag_position(&item),
            rustsimu_core::sheet::tag::value_label(&item),
            symbols::classify_item_role(&item),
            rustsimu_core::sim::graph::item_pin_points(&item),
        ));
        let (x1, y1, x2, y2) = item_bounds(&item);
        let toques: usize = (x1 - 3..=x2 + 3)
            .step_by(3)
            .flat_map(|x| (y1 - 3..=y2 + 3).step_by(3).map(move |y| (x, y)))
            .filter(|(x, y)| !hit_test_all(&doc.items, *x, *y).is_empty())
            .count();
        f.linha(format!(
            "toques {toques} rótulo {} simula {} .cad {} no .qet {:016x}",
            conversion::item_label_in(Default::default(), &item),
            conversion::simulates(&item),
            conversion::cad_representable(&item),
            crate::album::soma(format!("{:?}", qet_drawing::of(&item)).as_bytes()),
        ));
        for ativa in [false, true] {
            let estado = doc.sim.get_mut(id);
            estado.active = ativa;
            estado.manual_latched = ativa;
            let opcoes = ExportOptions {
                simulation: ativa,
                show_terminals: true,
                ..Default::default()
            };
            let svg = export_drawn_region_to_svg(&doc, opcoes).map(String::into_bytes);
            f.saida(&format!("svg {ativa}"), svg);
            f.soma("ecrã", cena(&doc, true, 1.0, ativa, &[id]));
        }
        f.soma("dxf", export_to_dxf(&doc, None, ExportOptions::default()));
    }
}

fn valvulas(album: &Album) {
    let mut f = Folha::nova("pecas/valvulas.txt");
    let mut codigos: BTreeSet<String> = BTreeSet::new();
    for (nome, base) in ConfigValvula::predefinicoes() {
        f.linha(nome);
        for vias in 2..=8 {
            for casas in 2..=3 {
                codigos.insert(base.with_ways(vias).with_positions(casas).codigo());
            }
        }
    }
    for codigo in codigos {
        f.linha(&codigo);
        let Some(valvula) = ConfigValvula::de_codigo(&codigo) else {
            f.linha("não se lê");
            continue;
        };
        for lang in LINGUAS {
            f.linha(valvula.descricao_in(lang));
        }
        f.valor("bornes", &valvula.bornes());
        f.valor("tabela", &valvula.tabela());
        for posicao in [0.0, 0.5, 1.0] {
            f.soma("desenho", format!("{:?}", valvula.svg_na_posicao(posicao)));
        }
        na_folha(&mut f, &LibraryPart::Fluid(codigo), &[0, 1]);
    }
    album.guarda(f);
}

fn blocos(album: &Album, bloco: &circuits::Ready) {
    let base = format!("blocos/{}", limpo(&bloco.card.name));
    let mut f = Folha::nova(format!("{base}.txt"));
    for lang in LINGUAS {
        let dele = bloco.localized(lang);
        f.valor("cartão", &dele.card);
        f.valor("aparelhos", &dele.devices(lang));
    }
    f.valor(
        "medida",
        &(bloco.domain(), bloco.bounds(), bloco.area_at((90, 90))),
    );
    let mut pages = vec![ProjectPage::new(1, "Folha 1", SchematicDocument::default())];
    // Duas vezes, para o segundo ter de escolher outras TAGs.
    for em in [(30, 30), (180, 60)] {
        let filling = Filling::free(bloco, &pages);
        let posto = bloco.place(&mut pages, 0, &filling, em, true);
        f.valor("posto", &posto);
    }
    for achado in checks::inspect(Default::default(), &pages) {
        f.valor("a rever", &achado);
    }
    album.guarda(f);
    album.guarda(Folha::com(format!("{base}.json"), &json(&pages)));
    folha(album, &format!("{base}-folha"), &pages, 0);
    let mut diario = Diario::novo(format!("{base}-simulacao.txt"));
    diario.anda(&mut pages, 30, 200);
    album.guarda(diario.folha);
}

fn legendas(album: &Album) {
    for modelo in title_block::gallery() {
        let mut f = Folha::nova(format!("legendas/{}.txt", limpo(&modelo.name)));
        f.linha(format!("{modelo:#?}"));
        for lang in LINGUAS {
            f.valor("modelo", &modelo.localized(lang, modelo.name.clone()));
        }
        let texto = title_block::to_titleblock(&modelo);
        f.linha(&texto);
        f.valor("de volta", &title_block::from_titleblock(&texto));
        album.guarda(f);
    }
}

fn procura(album: &Album) {
    for lang in LINGUAS {
        let mut f = Folha::nova(format!("biblioteca-{}.txt", lang.code()));
        for dominio in 0..=3 {
            let mut catalogo = Catalog::searching(dominio, "");
            let grupos = catalogo.rows(lang);
            f.valor("grupos", &grupos);
            for grupo in &grupos {
                if let Row::Group { name, .. } = grupo {
                    catalogo.open = Some(name.clone());
                    f.linha(format!("== {name}"));
                    for linha in catalogo.rows(lang) {
                        f.valor("-", &linha);
                    }
                }
            }
            for texto in PROCURAS {
                f.linha(format!("== procurar {texto} em {dominio}"));
                for linha in Catalog::searching(dominio, texto).rows(lang) {
                    f.valor("-", &linha);
                }
            }
        }
        album.guarda(f);
    }
}

/// Cada chave do código nas quatro línguas, e os textos da ajuda.
fn textos(album: &Album, chaves: &str) {
    let mut f = Folha::nova("textos.txt");
    for chave in chaves.lines() {
        let chave = chave.replace("\\n", "\n");
        f.valor(
            &chave.replace('\n', "\\n"),
            &LINGUAS.map(|lang| lang.tr(&chave)),
        );
    }
    f.linha(format!(
        "{:#?}",
        (
            help::TOUCH,
            help::SHORTCUTS,
            help::DRAWING_TOUCH,
            help::DRAWING,
            help::BLOCKS_TOUCH,
            help::BLOCKS
        )
    ));
    album.guarda(f);
}

/// A primeira coluna do catálogo das línguas, uma chave por linha.
pub fn chaves(raiz: &Path) -> std::io::Result<String> {
    let mut chaves = String::new();
    for ficheiro in ["catalog.rs", "components.rs"] {
        let texto = std::fs::read_to_string(
            raiz.join("crates/rustsimu-core/src/text/i18n")
                .join(ficheiro),
        )?;
        for linha in texto.lines() {
            let linha = linha.trim_start();
            let resto = linha
                .strip_prefix("[\"")
                .or_else(|| linha.strip_prefix("(\""));
            let Some(resto) = resto else {
                continue;
            };
            // Até às aspas que fecham, com o que lá estiver escrito como `\"`.
            let mut chave = String::new();
            let mut letras = resto.chars();
            while let Some(letra) = letras.next() {
                match letra {
                    '"' => break,
                    '\\' => match letras.next() {
                        Some('n') => chave.push_str("\\n"),
                        Some(outra) => chave.push(outra),
                        None => break,
                    },
                    _ => chave.push(letra),
                }
            }
            chaves.push_str(&chave);
            chaves.push('\n');
        }
    }
    Ok(chaves)
}
