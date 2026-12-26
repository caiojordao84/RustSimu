//! Os projetos de exemplo: abrir, exportar em todos os formatos, guardar, relatórios, verificação,
//! numeração, cabos e referências.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rustsimu_app::sheet::{export_piece, export_sheet, Look};
use rustsimu_core::base::scene::{Frame, Shape, Size};
use rustsimu_core::export::project_reports;
use rustsimu_core::export::project_reports::{Kind, Page, Project};
use rustsimu_core::export::{self, ExportFormat, ExportJob, ExportOptions, ExportScope, WireInk};
use rustsimu_core::files::{conversion, io, qet_drawing};
use rustsimu_core::model::{ProjectDocument, ProjectPage, SchematicDocument};
use rustsimu_core::project::wires::WireColors;
use rustsimu_core::project::{cables, checks, numbering, parts, wires, xref};
use rustsimu_core::sheet::sheet_view::{SheetTokens, SheetView};
use rustsimu_core::sheet::{sheet_tree, title_block};
use rustsimu_core::text::i18n::AppLanguage;

use crate::album::{Album, Folha};
use crate::Tarefa;

pub const LINGUAS: [AppLanguage; 4] = AppLanguage::ALL;

/// Os projetos do retrato, por ordem do nome.
pub fn ficheiros(entrada: &Path) -> Vec<PathBuf> {
    let mut todos: Vec<PathBuf> = std::fs::read_dir(entrada)
        .expect("a pasta dos projetos")
        .map(|f| f.expect("um ficheiro").path())
        .filter(|f| !f.ends_with(crate::pecas::CHAVES))
        .collect();
    todos.sort();
    todos
}

pub fn nome(ficheiro: &Path) -> String {
    let nome = ficheiro.file_name().expect("tem nome");
    nome.to_string_lossy().into_owned()
}

pub fn tarefas<'a>(entrada: &Path, tarefas: &mut Vec<Tarefa<'a>>) {
    for ficheiro in ficheiros(entrada) {
        let nome = nome(&ficheiro);
        let caminho = ficheiro.clone();
        let faz = move |album: &Album| abrir_e_guardar(album, &caminho);
        tarefas.push((format!("guardar {nome}"), Box::new(faz)));
        let Ok(projeto) = io::load_project(&ficheiro) else {
            continue;
        };
        let (titulo, meu) = (nome.clone(), projeto.clone());
        let faz = move |album: &Album| dados(album, &titulo, &meu);
        tarefas.push((format!("dados {nome}"), Box::new(faz)));
        let (titulo, meu) = (nome.clone(), projeto.clone());
        let faz = move |album: &Album| pdf(album, &titulo, &meu);
        tarefas.push((format!("pdf {nome}"), Box::new(faz)));
        for indice in 0..projeto.pages.len() {
            let (titulo, meu) = (nome.clone(), projeto.clone());
            let faz = move |album: &Album| {
                let base = format!("projetos/{titulo}/folha{:02}", indice + 1);
                folha(album, &base, &meu.pages, indice);
            };
            tarefas.push((format!("folha {} de {nome}", indice + 1), Box::new(faz)));
        }
    }
}

pub fn json(valor: &impl serde::Serialize) -> String {
    serde_json::to_string_pretty(valor).expect("passar a texto")
}

fn abrir_e_guardar(album: &Album, ficheiro: &Path) {
    let nome = nome(ficheiro);
    let mut f = Folha::nova(format!("projetos/{nome}/guardar.txt"));
    let projeto = match io::load_project(ficheiro) {
        Ok(projeto) => projeto,
        Err(erro) => {
            f.valor("não abre", &erro);
            return album.guarda(f);
        }
    };
    album.guarda(Folha::com(
        format!("projetos/{nome}/aberto.json"),
        &json(&projeto),
    ));
    for lang in LINGUAS {
        f.valor(
            "ao abrir",
            &conversion::after_opening(lang, ficheiro, &projeto.pages),
        );
        f.valor("retiradas", &conversion::retired_note(lang, &projeto.pages));
    }
    let pasta = std::env::temp_dir().join(format!("retrato-{}-{nome}", std::process::id()));
    std::fs::create_dir_all(&pasta).expect("pasta temporária");
    for ext in ["toml", "json", "qet", "cad"] {
        let saida = pasta.join(format!("saida.{ext}"));
        let (pages, active) = (&projeto.pages, projeto.active_page_index);
        if let Err(erro) = io::save_project_with_parts(&saida, pages, active, &projeto.parts) {
            f.valor(ext, &erro);
            continue;
        }
        let bytes = std::fs::read(&saida).expect("o que se gravou");
        match String::from_utf8(bytes) {
            Ok(texto) => album.guarda(Folha::com(
                format!("projetos/{nome}/guardado.{ext}"),
                &texto,
            )),
            Err(erro) => f.soma(ext, erro.into_bytes()),
        }
        match io::load_project(&saida) {
            Ok(volta) => f.soma(&format!("{ext} outra vez aberto"), json(&volta)),
            Err(erro) => f.valor(&format!("{ext} não volta a abrir"), &erro),
        }
    }
    std::fs::remove_dir_all(&pasta).expect("limpar a pasta temporária");
    album.guarda(f);
}

pub fn projeto_de<'a>(
    lang: AppLanguage,
    projeto: &'a ProjectDocument,
    nome: &'a str,
) -> Project<'a> {
    static SEM: std::sync::LazyLock<rustsimu_core::library::articles::Photos> =
        std::sync::LazyLock::new(Default::default);
    Project {
        lang,
        pages: &projeto.pages,
        parts: &projeto.parts,
        colors: WireColors::default(),
        photos: &SEM,
        name: nome,
    }
}

/// Relatórios, verificação, lista de peças, numeração, cabos, referências e árvore.
fn dados(album: &Album, nome: &str, projeto: &ProjectDocument) {
    let pages = &projeto.pages;
    for lang in LINGUAS {
        let fonte = projeto_de(lang, projeto, nome);
        let mut f = Folha::nova(format!("projetos/{nome}/relatorios-{}.txt", lang.code()));
        let feitos: Vec<_> = Kind::ALL.map(|k| project_reports::build(&fonte, k)).into();
        for (tipo, feito) in Kind::ALL.iter().zip(&feitos) {
            f.linha(format!("== {tipo:?}"));
            f.linha(project_reports::to_csv(lang, feito));
            f.soma("por extenso", format!("{feito:?}"));
        }
        let todos: Vec<_> = feitos.iter().collect();
        f.saida("xlsx", project_reports::to_xlsx(lang, &todos));
        for pagina in project_reports::layout(&fonte, &todos, true) {
            match pagina {
                Page::Report(tipo, svg) => f.soma(&format!("página {tipo:?}"), svg),
                Page::Sheet(n) => f.valor("folha", &n),
            }
        }
        let linhas = parts::build_rows_in(lang, pages, &projeto.parts);
        f.linha(rustsimu_core::export::project_reports::to_csv_in(
            lang,
            &linhas,
            &projeto.parts.currency,
        ));
        f.valor("total", &parts::total_cents(&linhas));
        album.guarda(f);
        let mut f = Folha::nova(format!("projetos/{nome}/verificacao-{}.txt", lang.code()));
        for achado in checks::inspect(lang, pages) {
            f.valor("-", &achado);
        }
        album.guarda(f);
    }
    let mut f = Folha::nova(format!("projetos/{nome}/ligacoes.txt"));
    for cabo in cables::collect(pages) {
        f.valor("cabo", &cabo);
    }
    let dir = xref::collect_project_xrefs(pages, 0, &pages[0].doc);
    f.valor(
        "totais",
        &(dir.total_pages, dir.total_tags, dir.total_terminals),
    );
    for grupo in &dir.groups {
        f.valor("aparelho", grupo);
    }
    for regua in &dir.terminal_strips {
        f.valor("régua", regua);
    }
    for linha in sheet_tree::rows(pages, &HashSet::new()) {
        f.valor("árvore", &linha);
    }
    for (chave, tag) in parts::keys_by_tag(pages) {
        f.linha(format!("peça {chave}: {tag}"));
    }
    for (named, all) in [(true, true), (false, true), (true, false)] {
        let mut copia = pages.clone();
        let quantos = numbering::number(
            &mut copia,
            numbering::Options {
                page: None,
                all,
                first: 1,
                named,
            },
        );
        f.valor("numerados", &quantos);
        for page in &copia {
            let numeros: Vec<_> = numbering::labels(&page.doc.items);
            f.valor("números", &numeros);
        }
    }
    let mut copia = pages.clone();
    f.valor("réguas renumeradas", &xref::renumber_all_strips(&mut copia));
    f.soma("depois de renumerar", json(&copia));
    f.valor("cabos com nome", &cables::name_new(&mut copia));
    f.soma("depois de dar nome", json(&copia));
    album.guarda(f);
}

fn pdf(album: &Album, nome: &str, projeto: &ProjectDocument) {
    let mut f = Folha::nova(format!("projetos/{nome}/pdf.txt"));
    let lang = AppLanguage::default();
    let fonte = projeto_de(lang, projeto, nome);
    let pecas = project_reports::parts_pages(
        lang,
        &project_reports::build(&fonte, Kind::Parts),
        "Lista de peças",
    );
    for monochrome in [false, true] {
        let opcoes = ExportOptions {
            monochrome,
            ..Default::default()
        };
        let trabalho = ExportJob::print(&projeto.pages, 0, true, opcoes, &pecas);
        f.valor("nome", &trabalho.file_name(lang, "projeto"));
        f.saida("projeto", trabalho.render());
    }
    f.saida("primeira folha", {
        ExportJob::print(&projeto.pages, 0, false, Default::default(), &[]).render()
    });
    album.guarda(f);
}

/// As formas de uma folha, por extenso, sem o número das imagens, que depende da ordem em que se
/// carregam.
pub fn formas(quadro: &Frame) -> String {
    let mut texto = String::new();
    for forma in &quadro.shapes {
        match forma {
            Shape::Image(imagem, p, s) => {
                let soma = crate::album::soma(&imagem.rgba);
                texto.push_str(&format!("Image({soma:x}, {p:?}, {s:?})\n"));
            }
            outra => texto.push_str(&format!("{outra:?}\n")),
        }
    }
    texto
}

/// Como a placa gráfica recebe a folha.
pub fn cena(
    doc: &SchematicDocument,
    escuro: bool,
    zoom: f32,
    simula: bool,
    escolhidas: &[i32],
) -> String {
    let escolhidas: HashSet<i32> = escolhidas.iter().copied().collect();
    let cores = WireColors::default();
    let mut vista = SheetView::new(doc, &escolhidas, &cores);
    vista.is_dark = escuro;
    vista.tokens = if escuro {
        SheetTokens::dark()
    } else {
        SheetTokens::light()
    };
    vista.zoom = zoom;
    vista.sim_running = simula;
    vista.selected_id = escolhidas.iter().min().copied();
    let mut quadro = Frame::new(Size::new(1200.0, 800.0));
    vista.draw(&mut quadro);
    formas(&quadro)
}

pub fn folha(album: &Album, base: &str, pages: &[ProjectPage], indice: usize) {
    let doc = &pages[indice].doc;
    album.guarda(Folha::com(
        format!("{base}.svg"),
        &export::export_to_svg(doc, None, ExportOptions::default()),
    ));
    album.guarda(Folha::com(
        format!("{base}.dxf"),
        &String::from_utf8_lossy(&export::export_to_dxf(doc, None, ExportOptions::default())),
    ));
    let mut f = Folha::nova(format!("{base}.txt"));
    let algumas: Vec<i32> = doc.items.iter().step_by(3).map(|i| i.id).collect();
    let normal = ExportOptions::default();
    let variantes = [
        (
            "bornes",
            ExportOptions {
                show_terminals: true,
                ..normal
            },
        ),
        (
            "preto",
            ExportOptions {
                monochrome: true,
                ..normal
            },
        ),
        (
            "sem legenda",
            ExportOptions {
                include_cajetin: false,
                ..normal
            },
        ),
        (
            "inglês",
            ExportOptions {
                language: AppLanguage::En,
                ..normal
            },
        ),
        (
            "lisos",
            ExportOptions {
                wires: WireInk::Plain,
                simulation: true,
                ..normal
            },
        ),
        (
            "condutores",
            ExportOptions {
                wires: WireInk::Conductors {
                    colors: WireColors::default(),
                    sheet: 0xFF_FFFF,
                },
                ..normal
            },
        ),
    ];
    for (nome, opcoes) in variantes {
        f.soma(
            &format!("svg {nome}"),
            export::export_to_svg(doc, None, opcoes),
        );
        f.soma(
            &format!("dxf {nome}"),
            export::export_to_dxf(doc, Some(&algumas), opcoes),
        );
    }
    for format in ExportFormat::ALL {
        for scope in ExportScope::valid_scopes(format, false) {
            let trabalho = ExportJob {
                pages,
                page: indice,
                format,
                scope,
                options: normal,
                selection: &algumas,
                parts_pages: &[],
            };
            f.valor("nome", &trabalho.file_name(AppLanguage::En, "projeto"));
            f.saida(&format!("{format:?} {scope:?}"), trabalho.render());
        }
    }
    for dark in [false, true] {
        for simulation in [false, true] {
            let look = Look {
                simulation,
                dark,
                ..Default::default()
            };
            f.soma(
                &format!("ecrã {dark} {simulation}"),
                export_sheet(doc, look),
            );
        }
        let look = Look {
            dark,
            plain_wires: true,
            ..Default::default()
        };
        f.soma(
            &format!("bocado {dark}"),
            format!("{:?}", export_piece(doc, look)),
        );
        for (zoom, simula) in [(1.0, false), (0.25, false), (3.0, true)] {
            let texto = cena(doc, dark, zoom, simula, &algumas);
            f.soma(&format!("cena {dark} {zoom} {simula}"), texto);
        }
    }
    let mut papeis: Vec<_> = wires::compute_roles(&doc.items).into_iter().collect();
    papeis.sort_by_key(|p| p.0);
    f.valor("condutores", &papeis);
    f.valor("numerados", &numbering::labels(&doc.items));
    let pecas: Vec<_> = doc.items.iter().filter(|i| !i.is_wire()).collect();
    for item in &pecas {
        f.soma(
            &format!("{} no .qet", item.id),
            format!("{:?}", qet_drawing::of(item)),
        );
    }
    // Cada análise percorre o projeto todo: numa folha grande, só algumas peças.
    for item in pecas.iter().step_by(1 + pecas.len() / 30) {
        let id = item.id;
        f.valor(
            &format!("ligações de {id}"),
            &xref::analyze_pin_connections(id, doc, indice),
        );
        f.valor(
            "aparelho",
            &xref::analyze_element_xref(id, pages, indice, doc),
        );
    }
    for lang in LINGUAS {
        let sheet = xref::sheet_dimensions(doc);
        f.valor("legenda", &title_block::of(doc, sheet, lang));
    }
    album.guarda(f);
}
