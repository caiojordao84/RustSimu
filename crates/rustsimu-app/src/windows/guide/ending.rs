//! As últimas páginas: pôr o símbolo na folha e as teclas.

use super::draw::*;
use super::window::{self, Look, Shown};
use super::{
    backdrop, cell, example, heading, note, sample, ui, BODY, BOTTOM, LEFT, NAME, RIGHT, TOP,
};
use rustsimu_core::sheet::viewport::View;
use rustsimu_core::text::help::{ShortcutSection, DRAWING, DRAWING_TOUCH};
use rustsimu_core::text::i18n::AppLanguage;

/// Depois de feito: nas folhas, nos projetos e noutro computador.
pub(super) fn using(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("Usar os símbolos"),
        lang.tr("Ficam nas suas bibliotecas, e cada projeto leva consigo os desenhos que usa."),
    );
    let bottom = BOTTOM - 74.0;
    let cards = [
        (
            lang.tr("Colocar na folha"),
            lang.tr("As suas bibliotecas vêm primeiro na lista de peças. Os símbolos são colocados, ligados e simulados como os outros.").to_string(),
        ),
        (
            lang.tr("Mudar um projeto inteiro"),
            lang.format(
                "Em {}, o botão {} redesenha com a sua biblioteca todas as peças de que ela tem um símbolo.",
                &[&ui(lang, "Bibliotecas de símbolos"), &ui(lang, "Usar no projeto")],
            ),
        ),
        (
            lang.tr("Corrigir mais tarde"),
            lang.format(
                "Mudar um símbolo na biblioteca não mexe nos projetos que já o usam. A janela das bibliotecas avisa, e {} leva o desenho novo ao projeto aberto.",
                &[&ui(lang, "Atualizar no projeto")],
            ),
        ),
        (
            lang.tr("Levar para outro computador"),
            lang.format(
                "{} junta a biblioteca em um só arquivo .zip, e {} a abre no outro computador. Também é possível copiar a pasta dela.",
                &[&ui(lang, "Exportar..."), &ui(lang, "Importar...")],
            ),
        ),
    ];
    for (i, (name, text)) in cards.iter().enumerate() {
        let a = cell(i, 2, 2, bottom);
        let shot = area(a.x, a.y, 258.0, a.h);
        backdrop(p, shot);
        p.clipped(shot, 8.0, |p| using_figure(p, lang, shot, i));
        let x = shot.right() + 20.0;
        let room = a.right() - x;
        let end = p.paragraph(x, a.y + 4.0, room, name, NAME);
        let end = p.paragraph(x, end + 8.0, room, text, BODY);
        p.check(text, end, a.bottom());
    }
    note(
        p,
        area(LEFT, BOTTOM - 54.0, RIGHT - LEFT, 54.0),
        &lang.format(
            "Já tem o desenho em .svg? {} ajusta o desenho à grade e encontra os bornes nas pontas das linhas. Depois corrija o que faltar no editor.",
            &[&ui(lang, "Importar .svg...")],
        ),
    );
}

fn using_figure(p: &mut Paper, lang: AppLanguage, shot: Area, which: usize) {
    let name = sample(lang);
    match which {
        0 => {
            // A lista de peças, com a biblioteca aberta.
            let a = area(shot.x + 16.0, shot.y + 16.0, 226.0, shot.h);
            p.block(a, 8.0, SURFACE, STRONG);
            p.placed((a.x + 10.0, a.y + 10.0), 0.86, |p| {
                let room = 239.0;
                window::search(
                    p,
                    area(0.0, 0.0, room, 36.0),
                    lang.tr("Procurar peça"),
                    false,
                );
                let y = 48.0;
                p.icon(window::CHEVRON_DOWN, (10.0, y + 16.0), 14.0, INK);
                let title = pen(14.0, INK).bold();
                p.label(26.0, y + 16.0, lang.tr("Minha biblioteca"), title);
                p.label(room, y + 16.0, "1", pen(13.0, SOFT).end());
                let row = area(0.0, y + 34.0, room, 50.0);
                p.block(row, 6.0, WHITE, STRONG);
                p.picture(
                    &example::icon(&example::button(name)),
                    area(6.0, row.y + 4.0, 42.0, 42.0),
                );
                p.label_in(58.0, row.center().1, room - 66.0, name, pen(14.0, INK));
                let groups = [lang.tr("Alimentações"), lang.tr("Fusíveis")];
                for (i, group) in groups.into_iter().enumerate() {
                    let y = row.bottom() + 24.0 + 34.0 * i as f32;
                    p.icon(window::CHEVRON, (10.0, y), 14.0, INK);
                    p.label(26.0, y, group, title);
                }
                p.pointer((room - 40.0, row.center().1 + 4.0));
            });
        }
        1 => {
            // O mesmo circuito com os dois desenhos.
            let half = (shot.w - 42.0) / 2.0;
            for (i, title) in ["IEC", "NEMA"].into_iter().enumerate() {
                let x = shot.x + 12.0 + (half + 18.0) * i as f32;
                let a = area(x, shot.y + 14.0, half, shot.h - 28.0);
                p.block(a, 4.0, WHITE, STRONG);
                p.label(
                    a.center().0,
                    a.y + 14.0,
                    title,
                    pen(11.0, SOFT).bold().middle(),
                );
                let inside = area(a.x + 1.0, a.y + 26.0, a.w - 2.0, a.h - 34.0);
                example::starter(lang, i == 1, false).draw(p, inside);
            }
            let y = shot.center().1;
            let middle = shot.x + 12.0 + half + 9.0;
            p.arrow((middle - 12.0, y), (middle + 14.0, y));
        }
        2 => {
            // O aviso da janela do símbolo.
            let a = area(shot.x + 16.0, shot.y + 30.0, shot.w + 20.0, shot.h);
            p.shadow(a, 10.0);
            p.block(a, 10.0, SURFACE, STRONG);
            p.placed((a.x + 14.0, a.y + 14.0), 0.86, |p| {
                p.label(0.0, 8.0, lang.tr("Desenho"), pen(13.0, SOFT));
                p.label(136.0, 8.0, lang.tr("Acionado"), pen(13.0, SOFT));
                let e = example::button(name);
                let symbol = e.symbol().ok();
                for (i, active) in [false, true].into_iter().enumerate() {
                    let box_ = area(136.0 * i as f32, 22.0, 128.0, 92.0);
                    p.block(box_, 6.0, WHITE, BORDER);
                    let svg = symbol.as_ref().and_then(|s| s.preview(active, false));
                    p.picture(&svg.unwrap_or_default(), box_.inset(6.0));
                }
                let text = lang.tr("Este projeto tem uma versão mais antiga deste símbolo.");
                let end = p.paragraph(0.0, 122.0, 262.0, text, pen(13.0, SOFT));
                let update = lang.tr("Atualizar no projeto");
                let wide = window::button_width(update, Look::Plain);
                let a = area(0.0, end + 8.0, wide, 36.0);
                window::button(p, a, update, Look::Chosen);
                p.block(a, 6.0, "none", PRIMARY);
                p.pointer((a.right() - 24.0, a.center().1 + 4.0));
            });
        }
        _ => {
            // A pasta da biblioteca, com os ficheiros dela, e o que se exporta.
            let slug = rustsimu_core::library::libraries::slug(name);
            let folder = rustsimu_core::library::libraries::slug(lang.tr("Minha biblioteca"));
            let a = area(shot.x + 20.0, shot.y + 16.0, shot.w - 40.0, 34.0);
            p.path(
                &format!("M{} {}h9l3 4h12v14h-24z", a.x, a.y + 7.0),
                &format!("fill=\"#E9C46A\" stroke=\"{INK}\" stroke-width=\"1.2\" stroke-linejoin=\"round\""),
            );
            p.label(a.x + 34.0, a.y + 17.0, &folder, pen(14.0, INK).bold());
            let files = [
                "biblioteca.toml".to_string(),
                format!("{slug}.svg"),
                format!("{slug}-1.svg"),
            ];
            for (i, file) in files.iter().enumerate() {
                let y = a.bottom() + 20.0 + 36.0 * i as f32;
                let x = a.x + 34.0;
                p.path(
                    &format!("M{} {}V{y}H{}", a.x + 12.0, a.y + 30.0, x - 8.0),
                    &format!("fill=\"none\" stroke=\"{STRONG}\" stroke-width=\"1.4\""),
                );
                let row = area(x - 4.0, y - 14.0, a.right() - x + 4.0, 28.0);
                p.block(row, 5.0, WHITE, BORDER);
                p.label_in(x + 6.0, y, row.w - 20.0, file, pen(12.5, INK));
            }
            let zip = area(a.x, shot.bottom() - 50.0, a.w, 34.0);
            let x = zip.center().0;
            p.arrow((x, zip.y - 34.0), (x, zip.y - 4.0));
            p.block(zip, 6.0, WHITE, STRONG);
            let name = format!("{folder}.zip");
            p.label(x, zip.center().1, &name, pen(13.0, INK).bold().middle());
        }
    }
}

/// As teclas, os gestos e a janela num telemóvel.
pub(super) fn keys_and_touch(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("No celular e pelo teclado"),
        lang.tr("Em uma tela pequena, as ferramentas ficam embaixo e as propriedades se abrem no lápis."),
    );
    const SCALE: f32 = 0.74;
    let size = (390.0, 780.0);
    let e = example::moved(sample(lang));
    let mut view = View {
        zoom: 3.2,
        ..Default::default()
    };
    view.center_on(-4.0, 48.0, size.0, size.1 - 215.0);
    let shown = Shown {
        editor: &e,
        place: lang.format("Novo · {}", &[&lang.tr("Minha biblioteca")]),
        view,
    };
    let at = (LEFT + 8.0, TOP + 14.0);
    p.placed(at, SCALE, |p| {
        window::phone(p, lang, size, &shown);
    });
    let x = at.0 + size.0 * SCALE + 44.0;
    let gap = 30.0;
    let room = (RIGHT - x - gap) / 2.0;
    let columns: [&[&ShortcutSection]; 2] = [
        &[&DRAWING_TOUCH, &DRAWING[1], &DRAWING[3]],
        &[&DRAWING[0], &DRAWING[2]],
    ];
    for (i, sections) in columns.into_iter().enumerate() {
        let x = x + (room + gap) * i as f32;
        let mut y = TOP + 2.0;
        for section in sections {
            y = shortcuts(p, lang, (x, y, room), section) + 16.0;
        }
        p.check("teclas", y - 16.0, BOTTOM);
    }
}

fn shortcuts(
    p: &mut Paper,
    lang: AppLanguage,
    (x, y, room): (f32, f32, f32),
    section: &ShortcutSection,
) -> f32 {
    p.label(x, y + 10.0, lang.tr(section.title), NAME);
    let mut y = y + 24.0;
    p.line((x, y), (x + room, y), STRONG, 1.0);
    y += 6.0;
    let split = room * 0.46;
    for item in section.items {
        let keys = p.paragraph(
            x,
            y,
            split - 12.0,
            lang.tr(item.keys),
            pen(11.5, INK).bold(),
        );
        let action = p.paragraph(
            x + split,
            y,
            room - split,
            lang.tr(item.action),
            pen(11.5, INK),
        );
        y = keys.max(action) + 5.0;
    }
    y
}
