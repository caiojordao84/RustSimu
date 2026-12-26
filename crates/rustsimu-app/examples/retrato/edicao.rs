//! Editar às cegas: milhares de operações sorteadas, sempre as mesmas, com o editor da aplicação.
//! Regista como fica o projeto depois de cada uma, e por isso apanha uma regra de edição que mude
//! mesmo que nenhum teste fale dela.

use std::path::Path;

use rustsimu_app::sheet::editor::{Editor, Held, Tapped, Tool};
use rustsimu_app::sheet::properties::{self, Act, Input, Row};
use rustsimu_core::editing::circuits;
use rustsimu_core::editing::circuits::Filling;
use rustsimu_core::editing::properties::{apply, Change};
use rustsimu_core::editing::selection::Paste;
use rustsimu_core::editing::transform::Op;
use rustsimu_core::editing::Shape;
use rustsimu_core::files::io::load_project;
use rustsimu_core::library::libraries::Libraries;
use rustsimu_core::library::{fluid_entries, LibraryPart};
use rustsimu_core::model::parts_list::PartsList;
use rustsimu_core::model::{SchematicItem, FERRAMENTA_3F, FERRAMENTA_TUBO_OLEO, TUBO};
use rustsimu_core::project::{checks, numbering, xref};
use rustsimu_core::sheet::sheet_tree;
use rustsimu_core::sheet::sheet_tree::{Group, Heading};
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::symbols::canonical;
use rustsimu_core::symbols::symbol_catalog;
use rustsimu_core::text::i18n::AppLanguage;

use crate::album::{sem_data, soma, Album, Folha};
use crate::projetos::{cena, ficheiros, json, nome};
use crate::Tarefa;

/// Operações em cada partida.
const OPERACOES: usize = 500;
/// Peças numa folha a partir das quais já não se copia mais nada: a copiar cópias, chegavam a
/// milhares.
const CHEIA: usize = 200;
/// Partidas com a folha em branco, cada uma com a sua semente.
const EM_BRANCO: u64 = 16;

pub fn tarefas<'a>(entrada: &Path, tarefas: &mut Vec<Tarefa<'a>>) {
    for semente in 1..=EM_BRANCO {
        let faz = move |album: &Album| {
            let e = Editor::new(Vec::new(), 0, PartsList::default());
            joga(album, &format!("branco-{semente:02}"), e, semente);
        };
        tarefas.push((format!("editar em branco {semente}"), Box::new(faz)));
    }
    for (n, ficheiro) in ficheiros(entrada).into_iter().enumerate() {
        // O mesmo projeto noutro formato já foi.
        let ext = ficheiro.extension().unwrap_or_default();
        let Ok(projeto) = load_project(&ficheiro) else {
            continue;
        };
        if ext != "toml" && ext != "json"
            || ficheiro.with_extension("toml").exists() && ext == "json"
        {
            continue;
        }
        let nome = nome(&ficheiro);
        let titulo = nome.clone();
        let faz = move |album: &Album| {
            let e = Editor::new(
                projeto.pages.clone(),
                projeto.active_page_index,
                projeto.parts.clone(),
            );
            joga(album, &titulo, e, 1000 + n as u64);
        };
        tarefas.push((format!("editar {nome}"), Box::new(faz)));
    }
}

/// SplitMix64.
struct Sorte(u64);

impl Sorte {
    fn numero(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn ate(&mut self, fim: usize) -> usize {
        (self.numero() % fim.max(1) as u64) as usize
    }

    fn entre(&mut self, de: i32, a: i32) -> i32 {
        de + self.ate((a - de + 1) as usize) as i32
    }

    fn um<'a, T>(&mut self, de: &'a [T]) -> Option<&'a T> {
        de.get(self.ate(de.len()))
    }

    fn moeda(&mut self) -> bool {
        self.ate(2) == 0
    }
}

fn joga(album: &Album, nome: &str, mut e: Editor, semente: u64) {
    let mut sorte = Sorte(semente);
    let mut f = Folha::nova(format!("edicao/{nome}.txt"));
    let mut guardadas: Vec<SchematicItem> = Vec::new();
    for passo in 0..OPERACOES {
        let feito = opera(&mut e, &mut sorte, &mut guardadas);
        let estado = json(&e.pages) + &json(&e.parts);
        let mut escolhidas: Vec<i32> = e.chosen.iter().copied().collect();
        escolhidas.sort_unstable();
        f.linha(format!(
            "{passo:>4} {feito} | {:016x} f{} {:?} {escolhidas:?} {:?}",
            soma(sem_data(&estado).as_bytes()),
            e.active + 1,
            e.selected,
            (e.can_undo(), e.can_redo(), e.modified, e.wire_from()),
        ));
        if passo % 50 == 49 {
            f.soma("ecrã", cena(e.doc(), true, 1.0, false, &escolhidas));
            f.valor("a rever", &checks::inspect(AppLanguage::Pt, &e.pages).len());
        }
    }
    // Desfazer tudo e voltar ao fim, que tem de dar o mesmo.
    let fim = json(&e.pages);
    let mut voltas = 0;
    while e.undo() {
        voltas += 1;
    }
    f.linha(format!(
        "desfeitos {voltas}: {:016x}",
        soma(sem_data(&json(&e.pages)).as_bytes())
    ));
    while e.redo() {}
    f.valor("volta ao mesmo", &(json(&e.pages) == fim));
    album.guarda(f);
    album.guarda(Folha::com(format!("edicao/{nome}.json"), &json(&e.pages)));
}

/// Um ponto da folha: muitas vezes um borne ou uma ponta de fio, que é onde as regras contam.
fn ponto(e: &Editor, sorte: &mut Sorte) -> (f32, f32) {
    let itens = &e.doc().items;
    match (sorte.ate(4), sorte.um(itens)) {
        (0..=1, Some(item)) if item.is_wire() => (item.x2 as f32, item.y2 as f32),
        (0..=1, Some(item)) => {
            let bornes = item_pin_points(item);
            let borne = sorte.um(&bornes).copied().unwrap_or((item.x1, item.y1));
            (borne.0 as f32, borne.1 as f32)
        }
        (2, Some(item)) => (
            (item.x1 + sorte.entre(-6, 6)) as f32,
            (item.y1 + sorte.entre(-6, 6)) as f32,
        ),
        _ => (sorte.entre(10, 320) as f32, sorte.entre(10, 220) as f32),
    }
}

fn peca(sorte: &mut Sorte) -> LibraryPart {
    match sorte.ate(10) {
        0..=6 => LibraryPart::Native(sorte.um(symbol_catalog()).expect("há peças").tipo),
        7..=8 => {
            let todas = fluid_entries(1 + sorte.ate(2) as u8);
            LibraryPart::Fluid(sorte.um(&todas).expect("há peças").classe.to_string())
        }
        _ => {
            let todos = &canonical::global_dictionary()
                .expect("os símbolos")
                .elements;
            let ids: Vec<&String> = todos
                .iter()
                .filter(|x| x.tipo.is_none())
                .map(|x| &x.id)
                .collect();
            LibraryPart::Qet(sorte.um(&ids).expect("há símbolos").to_string())
        }
    }
}

fn opera(e: &mut Editor, sorte: &mut Sorte, guardadas: &mut Vec<SchematicItem>) -> String {
    let (x, y) = ponto(e, sorte);
    let vez = sorte.ate(40);
    if e.doc().items.len() + e.chosen.len().max(guardadas.len()) > CHEIA && (17..=31).contains(&vez)
    {
        return format!("folha cheia: apaga {}", e.delete_selected());
    }
    match vez {
        0..=6 => {
            let peca = peca(sorte);
            let codigo = peca.code();
            e.set_tool(Tool::Place(peca));
            let caiu = e.preview(&e.tool.clone(), x, y).map(|l| (l.area, l.wires));
            format!("põe {codigo} em {x},{y}: {:?} {caiu:?}", e.tap(x, y, 2.0))
        }
        7..=13 => fio(e, sorte, (x, y)),
        14 => {
            let blocos = circuits::gallery();
            let bloco = sorte.um(blocos).expect("há blocos").clone();
            let filling = Filling::free(&bloco, &e.pages);
            let nome = bloco.card.name.clone();
            e.set_tool(Tool::Circuit(Held {
                circuit: bloco,
                filling,
            }));
            format!("bloco {nome} em {x},{y}: {:?}", e.tap(x, y, 2.0))
        }
        15 => {
            let formas = [
                Shape::Line,
                Shape::Rect,
                Shape::Circle,
                Shape::Arc,
                Shape::TextField,
                Shape::Cable,
            ];
            let forma = formas[sorte.ate(formas.len())];
            e.constrain = sorte.moeda();
            e.set_tool(Tool::Shape(forma));
            let um = e.tap(x, y, 2.0);
            let (x2, y2) = ponto(e, sorte);
            let dois = e.tap(x2, y2, 2.0);
            e.constrain = false;
            e.set_tool(Tool::Select);
            format!("forma {forma:?} {x},{y} {x2},{y2}: {um:?} {dois:?}")
        }
        16 => {
            let ferramenta = [Tool::Text, Tool::Junction, Tool::Fill][sorte.ate(3)].clone();
            e.set_tool(ferramenta.clone());
            let feito: Tapped = e.tap(x, y, 2.0);
            e.set_tool(Tool::Select);
            format!("{ferramenta:?} em {x},{y}: {feito:?}")
        }
        17..=22 => {
            e.set_tool(Tool::Select);
            let copia = sorte.ate(5) == 0;
            let pegou = match copia {
                true => e.start_copy_drag(x, y, 2.0),
                false => e.start_drag(x, y, 2.0, true),
            };
            let (dx, dy) = (sorte.entre(-60, 60) as f32, sorte.entre(-60, 60) as f32);
            for parte in [0.3, 0.7, 1.0] {
                e.drag_to(x + dx * parte, y + dy * parte);
            }
            let fios = e.drag_preview();
            if sorte.ate(8) == 0 {
                e.cancel_drag();
            } else {
                e.end_drag();
            }
            format!("arrasta {x},{y} {dx},{dy} cópia {copia}: {pegou} {fios:?}")
        }
        23..=25 => {
            e.set_tool(Tool::Select);
            match sorte.ate(6) {
                0 => format!("escolhe {:?}", e.select_at(x, y, 2.0)),
                1 => format!("dá a volta {:?}", e.cycle_at(x, y)),
                2 => format!("junta {:?}", e.toggle_at(x, y, 2.0)),
                3 | 4 => {
                    let outro = ponto(e, sorte);
                    let mais = sorte.moeda();
                    e.select_rect((x, y), outro, mais);
                    format!("retângulo {x},{y} {outro:?} {mais}")
                }
                _ => {
                    e.invert_selection();
                    "inverte".to_string()
                }
            }
        }
        26..=27 => {
            let op = [Op::RotateCw, Op::RotateCcw, Op::MirrorH, Op::MirrorV][sorte.ate(4)];
            format!("{op:?}: {}", e.transform(op))
        }
        28 => {
            let (dx, dy) = (sorte.entre(-4, 4), sorte.entre(-4, 4));
            format!(
                "empurra {dx},{dy}: {} grelha {}",
                e.nudge(dx, dy),
                e.align_to_grid()
            )
        }
        29 => {
            *guardadas = e.copy();
            format!("copia {}", guardadas.len())
        }
        30 => {
            let como = [Paste::Shifted(12), Paste::InPlace, Paste::Duplicate(6)][sorte.ate(3)];
            format!("cola {como:?}: {}", e.paste(guardadas.clone(), como))
        }
        31 => match sorte.ate(4) {
            0 => format!("duplica {}", e.duplicate()),
            1 => format!("agrupa {:?}", e.group()),
            2 => format!("desagrupa {}", e.ungroup()),
            _ => format!("apaga {}", e.delete_selected()),
        },
        32..=33 => {
            let quantos = 1 + sorte.ate(3);
            let desfeitos = (0..quantos).filter(|_| e.undo()).count();
            let refeitos = (0..sorte.ate(4)).filter(|_| e.redo()).count();
            format!("desfaz {desfeitos}, refaz {refeitos}")
        }
        34..=37 => propriedade(e, sorte),
        38 => folhas(e, sorte),
        _ => projeto(e, sorte, (x, y)),
    }
}

/// Traça um fio ou um tubo com um a três cantos.
fn fio(e: &mut Editor, sorte: &mut Sorte, (x, y): (f32, f32)) -> String {
    let tipos = [
        4000,
        4001,
        4002,
        4003,
        4004,
        TUBO,
        FERRAMENTA_TUBO_OLEO,
        FERRAMENTA_3F,
    ];
    let tipo = tipos[sorte.ate(tipos.len())];
    e.set_tool(Tool::Wire(tipo));
    let mut dito = format!("fio {tipo} {x},{y}: {:?}", e.tap(x, y, 2.0));
    for _ in 0..1 + sorte.ate(3) {
        let (x, y) = ponto(e, sorte);
        let antes = e.wire_preview(x, y, 2.0);
        dito += &format!(" {x},{y}: {:?} {antes:?}", e.tap(x, y, 2.0));
    }
    if sorte.moeda() {
        e.end_wire();
    }
    e.set_tool(Tool::Select);
    dito
}

/// Muda uma propriedade de uma peça, pelas mesmas linhas que o painel mostra.
fn propriedade(e: &mut Editor, sorte: &mut Sorte) -> String {
    let Some(item) = sorte.um(&e.doc().items).cloned() else {
        return "sem peças".to_string();
    };
    let id = item.id;
    let linhas = properties::rows(AppLanguage::Pt, e, &Libraries::default(), &item);
    let Some(linha) = sorte.um(&linhas).cloned() else {
        return format!("sem propriedades: {id}");
    };
    let textos = ["1", "-K7", "2,5", "L1", "", "14", "0.37 kW", "RVV 4x1,5"];
    let texto = textos[sorte.ate(textos.len())].to_string();
    let mudanca = match linha {
        Row::Text(campo) | Row::Pair(campo, _) => match campo.input {
            Input::WireNumber => {
                let page = e.active;
                e.edit_pages_merged("número", |pages| {
                    numbering::rename(pages, page, id, &texto)
                });
                return format!("número de {id}: {texto}");
            }
            Input::Part(coluna) => {
                if let Some(chave) = properties::part_key(e, &item) {
                    e.parts.entry_mut(&chave).set(coluna, texto.clone());
                    e.parts.prune();
                }
                return format!("{coluna:?} de {id}: {texto}");
            }
            input => properties::change_for(input, &item, texto),
        },
        Row::Check { change, .. } => Some(change),
        Row::Choices { choices, .. } | Row::Stepper { choices, .. } => {
            sorte.um(&choices).map(|c| c.change.clone())
        }
        Row::Actions { actions, .. } => match sorte.um(&actions) {
            Some((_, Act::Change(change))) => Some(change.clone()),
            Some((_, Act::Renumber(Some(tag)))) => {
                return format!(
                    "régua {tag}: {}",
                    e.edit_pages(|p| xref::renumber_strip(tag, p))
                );
            }
            _ => None,
        },
        _ => None,
    };
    let Some(mudanca) = mudanca else {
        return format!("nada a mudar: {id}");
    };
    let dita = format!("{mudanca:?}");
    let mudou = match mudanca {
        Change::Cable(cabo) => {
            e.change_cable(id, &cabo, None);
            true
        }
        Change::Symbol(_) => false,
        Change::Wire(fio) => {
            let ids = e.wires_with(id);
            e.edit(|doc| numbering::change(&mut doc.items, &ids, &fio))
        }
        outra => e.edit(|doc| {
            if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
                apply(item, outra);
            }
        }),
    };
    format!("{id} {dita}: {mudou}")
}

fn folhas(e: &mut Editor, sorte: &mut Sorte) -> String {
    let (uma, outra) = (sorte.ate(e.pages.len()), sorte.ate(e.pages.len()));
    match sorte.ate(8) {
        0 => {
            e.add_page(AppLanguage::En);
            "folha nova".to_string()
        }
        1 => format!("apaga a folha {uma}: {}", e.delete_page(uma)),
        2 => format!(
            "leva a folha {uma} para {outra}: {}",
            e.move_page(uma, outra)
        ),
        3 => {
            e.show_page(uma);
            format!("mostra a folha {uma}")
        }
        4 => format!(
            "muda o nome: {}",
            e.rename_page(uma, &format!("Folha n.º {outra}"))
        ),
        5 => {
            let local = ["+A1", "+A2", ""][sorte.ate(3)];
            format!(
                "grupo {local}: {}",
                e.regroup(&[uma], |_| Group::new(local, "=B"))
            )
        }
        6 => {
            let linhas = sheet_tree::rows(&e.pages, &Default::default());
            format!(
                "larga {uma}: {:?}",
                e.drop_page(uma, &linhas, sorte.ate(linhas.len()))
            )
        }
        _ => {
            let titulo: Heading = sheet_tree::above(&e.pages[uma])[sorte.ate(2)].clone();
            format!(
                "troca {titulo:?}: {}",
                e.shift_group(&titulo, sorte.moeda())
            )
        }
    }
}

fn projeto(e: &mut Editor, sorte: &mut Sorte, em: (f32, f32)) -> String {
    match sorte.ate(6) {
        0 => {
            let opcoes = numbering::Options {
                page: sorte.moeda().then_some(e.active),
                all: sorte.moeda(),
                first: sorte.ate(20) as u32,
                named: sorte.moeda(),
            };
            let mudou = e.edit_pages(|pages| numbering::number(pages, opcoes) > 0);
            format!("numera {opcoes:?}: {mudou}")
        }
        1 => {
            let ligado = sorte.moeda();
            let mudou = e.edit_pages(|pages| numbering::set_automatic(pages, ligado, true));
            format!("numeração automática {ligado}: {mudou}")
        }
        2 => format!(
            "limpa números {}",
            e.edit_pages(|p| numbering::clear(p, None) > 0)
        ),
        3 => {
            e.insert_parts_table(em);
            format!("tabela de peças em {em:?}")
        }
        4 => format!("atualiza tabelas {}", e.refresh_tables()),
        _ => {
            e.wiring.connect = sorte.moeda();
            e.wiring.disconnect = sorte.moeda();
            e.grid_snap = sorte.ate(4) != 0;
            format!("modo {:?} {}", e.wiring, e.grid_snap)
        }
    }
}
