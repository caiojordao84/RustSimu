//! Verificação do projeto: o que ficou por ligar ou por acabar no esquema.
//!
//! Só entra o que quase nunca é de propósito: um polo de reserva, um escape sem tubo ou uma
//! barra que passa da última derivação não dão aviso. Uma TAG repetida também não: esse
//! cuidado é de quem desenha.

mod control;
mod fluids;
mod layout;
mod power;
mod sensors;
mod sheet;
mod solenoids;
mod tags;
mod wires;

use power::{shorts, unfed};
use sheet::{Joined, Sheet};
use tags::{parts, references, stacked, tags, terminals};
use wires::loose_wires;

use crate::model::{ProjectPage, SchematicItem};
use crate::text::i18n::AppLanguage;

/// O que se verifica, pela ordem em que se mostra: primeiro os erros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Duas linhas da alimentação juntas por fios.
    Short,
    /// Uma fonte de ar ou uma bomba ligada por tubos a um escape ou ao reservatório.
    Vented,
    /// Ar e óleo no mesmo tubo.
    Mixed,
    /// Os dois lados de um contacto ou de uma carga no mesmo fio.
    Bridged,
    /// Cargas que nunca podem ligar, mesmo com todos os contactos fechados, e ramais a que nunca
    /// chega ar nem óleo.
    Unfed,
    LooseWire,
    OrphanContact,
    LoneReference,
    /// Uma parte elétrica de um sensor sem uma só peça de que ler.
    LoneSensor,
    /// Uma régua de distâncias longe de qualquer cilindro.
    LoneRuler,
    /// Blocos de controlo em malha, sem nada que demore.
    NoDelay,
    /// Um limitador com a faixa de entrada vazia.
    NoRange,
    /// Blocos que medem em relação ao zero da folha, e nada o define.
    NoZero,
    OpenPins,
    /// Uma peça sem nenhum borne ligado.
    Unlinked,
    RepeatedTerminal,
    /// Duas peças iguais no mesmo sítio.
    Stacked,
    NoTag,
    IdleCoil,
    /// Uma válvula que nenhum circuito elétrico comanda.
    IdleSolenoid,
}

impl Kind {
    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Short => "Curto-circuito na alimentação",
            Self::Vented => "Pressão direta ao escape ou ao reservatório",
            Self::Mixed => "Ar e óleo no mesmo tubo",
            Self::Bridged => "Peças em curto",
            Self::Unfed => "Circuitos sem alimentação",
            Self::LooseWire => "Fios com uma ponta solta",
            Self::OrphanContact => "Contatos sem bobina nem relé",
            Self::LoneReference => "Referências sem par",
            Self::LoneSensor => "Sensores sem leitura",
            Self::LoneRuler => "Réguas sem cilindro",
            Self::NoDelay => "Malhas de blocos sem atraso",
            Self::NoRange => "Limitadores sem faixa",
            Self::NoZero => "Blocos sem o zero da folha",
            Self::OpenPins => "Bornes por ligar",
            Self::Unlinked => "Peças sem ligações",
            Self::RepeatedTerminal => "Números de borne repetidos",
            Self::Stacked => "Peças sobrepostas",
            Self::NoTag => "Peças sem TAG",
            Self::IdleCoil => "Bobinas sem contatos",
            Self::IdleSolenoid => "Solenoides sem comando",
        }
    }

    /// Um erro do esquema; os outros são de confirmar.
    pub fn is_error(self) -> bool {
        self < Self::OpenPins
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    pub page: usize,
    pub item: i32,
    /// O sítio a mostrar: a peça ou a ponta do fio.
    pub at: (i32, i32),
    /// TAG e nome da peça.
    pub title: String,
    pub detail: String,
    /// Folha e quadrícula (`2.C4`).
    pub place: String,
}

/// Tudo o que há para rever no projeto, por tipo e, em cada um, folha a folha.
pub fn inspect(lang: AppLanguage, pages: &[ProjectPage]) -> Vec<Finding> {
    let sheets: Vec<Sheet> = pages.iter().map(|p| Sheet::of(&p.doc.items)).collect();
    let mut out = Report {
        lang,
        pages,
        found: Vec::new(),
    };
    let mut nets = Joined::of(&sheets);
    shorts(&sheets, &mut nets, &mut out);
    let mut loose: Vec<(usize, usize)> = Vec::new();
    for (page, sheet) in sheets.iter().enumerate() {
        let ends = loose_wires(page, sheet, &mut out);
        loose.extend(ends.into_iter().map(|node| (page, node)));
        parts(page, sheet, &mut out);
        stacked(page, sheet.items, &mut out);
    }
    loose.extend(references(&sheets, &mut out));
    solenoids::inspect(&sheets, &mut out);
    fluids::inspect(&sheets, nets.clone(), &loose, &mut out);
    control::inspect(&sheets, nets.clone(), &mut out);
    unfed(&sheets, nets, &loose, &mut out);
    tags(&sheets, &mut out);
    terminals(&sheets, &mut out);
    sensors::inspect(&mut out);
    let mut found = out.found;
    found.sort_by_key(|f| (f.kind, f.page, f.at.1, f.at.0, f.item));
    found
}

struct Report<'a> {
    lang: AppLanguage,
    pages: &'a [ProjectPage],
    found: Vec<Finding>,
}

impl Report<'_> {
    fn add(&mut self, kind: Kind, page: usize, item: &SchematicItem, detail: String) {
        self.add_at(kind, page, item, (item.x1, item.y1), detail);
    }

    fn add_at(
        &mut self,
        kind: Kind,
        page: usize,
        item: &SchematicItem,
        at: (i32, i32),
        detail: String,
    ) {
        let tag = item.tag.trim();
        let name = match item {
            i if i.is_tube() => self.lang.tr("Tubo").to_string(),
            i if i.is_signal() => self.lang.tr("Linha de sinal").to_string(),
            i if i.is_wire() => self.lang.tr("Fio").to_string(),
            i if is_reference(i) => self.lang.tr("Referência de fio").to_string(),
            i => self.lang.part_name(i),
        };
        let title = match tag {
            "" => name,
            tag => format!("{tag} · {name}"),
        };
        let doc = &self.pages[page].doc;
        self.found.push(Finding {
            kind,
            page,
            item: item.id,
            at,
            title,
            detail,
            place: crate::project::xref::format_grid_ref_doc(page, at.0 as f32, at.1 as f32, doc),
        });
    }
}

fn is_reference(item: &SchematicItem) -> bool {
    matches!(item.tipo, 4013 | 4014)
}

/// Uma peça: nem fio, nem nó, nem desenho.
fn is_part(item: &SchematicItem) -> bool {
    !item.is_wire() && !item.is_junction() && !item.is_graphic()
}

#[cfg(test)]
mod tests;
