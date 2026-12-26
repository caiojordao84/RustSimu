//! As primeiras páginas: a janela e como se abre.

use super::draw::*;
use super::window::{self, Entry, Look, Shown};
use super::{
    backdrop, caption, cell, example, heading, note, sample, ui, BODY, BOTTOM, LEFT, RIGHT, TOP,
};
use rustsimu_core::sheet::viewport::View;
use rustsimu_core::text::i18n::AppLanguage;

/// A janela, com uma legenda.
pub(super) fn the_window(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("Editor de símbolos"),
        lang.tr("Desenhe os símbolos da sua empresa ou de outra norma e use-os nas folhas como qualquer outra peça."),
    );
    const SCALE: f32 = 0.78;
    let size = (960.0, 700.0);
    let at = (LEFT + 14.0, TOP + 16.0);
    let e = example::button(sample(lang));
    let mut view = View {
        zoom: 4.2,
        ..Default::default()
    };
    view.center_on(-4.0, 48.0, size.0 - 320.0, size.1 - 122.0);
    let shown = Shown {
        editor: &e,
        place: lang.format("Novo · {}", &[&lang.tr("Minha biblioteca")]),
        view,
    };
    let mut spots = window::Spots::default();
    p.placed(at, SCALE, |p| {
        spots = window::desktop(p, lang, size, &shown)
    });
    let on_page = |(x, y): Point| (at.0 + x * SCALE, at.1 + y * SCALE);
    let canvas = spots.canvas;
    let marks = [
        (spots.tools.0 - 27.0, spots.tools.1 + 165.0),
        (spots.tabs.0 - 8.0, spots.tabs.1),
        (spots.save.0 - 54.0, spots.save.1),
        (canvas.x + 60.0, canvas.y + 60.0),
        (spots.panel.0, spots.panel.1 + 60.0),
        (spots.hint.0 + 4.0, spots.hint.1 + 28.0),
        (spots.step.0 + 20.0, spots.step.1 + 28.0),
        (spots.fit.0 - 42.0, spots.fit.1),
    ];
    let texts = [
        lang.tr("As ferramentas. Cada uma tem um número: é a tecla que a escolhe.")
            .to_string(),
        lang.format(
            "Os dois desenhos do símbolo: {} e {}.",
            &[&ui(lang, "Em repouso"), &ui(lang, "Acionado")],
        ),
        lang.tr("Desfazer, refazer e salvar na biblioteca.")
            .to_string(),
        lang.tr("O desenho, sobre a mesma grade das folhas.")
            .to_string(),
        lang.tr("As propriedades do símbolo ou, com uma forma selecionada, as do traço dela.")
            .to_string(),
        lang.tr("O que fazer a seguir com a ferramenta escolhida.")
            .to_string(),
        lang.tr("As medidas e o passo da grade. Clique no passo para mudá-lo.")
            .to_string(),
        lang.tr("Ajustar a vista ao desenho.").to_string(),
    ];
    let x = on_page((size.0, 0.0)).0 + 30.0;
    let mut y = at.1 + 4.0;
    for (i, (mark, text)) in marks.into_iter().zip(&texts).enumerate() {
        p.number(i + 1, on_page(mark));
        p.number(i + 1, (x + 10.5, y + 9.0));
        let end = p.paragraph(x + 30.0, y, RIGHT - x - 30.0, text, BODY);
        y = end.max(y + 21.0) + 15.0;
    }
    p.check("legenda", y - 15.0, BOTTOM);
}

/// As três maneiras de o abrir.
pub(super) fn opening(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("Abrir o editor"),
        lang.tr("Há três maneiras, conforme o que você quer desenhar."),
    );
    let bottom = BOTTOM - 78.0;
    let tall = 400.0;
    // Uma peça da folha, com o menu dela.
    let a = cell(0, 3, 1, bottom);
    let shot = area(a.x, a.y, a.w, tall);
    backdrop(p, shot);
    p.clipped(shot, 8.0, |p| {
        let paper = shot.inset(14.0);
        p.block(paper, 2.0, WHITE, STRONG);
        let on_sheet = area(paper.x + 2.0, paper.y + 6.0, 196.0, paper.h - 12.0);
        let circuit = example::lamp(lang, false, None);
        circuit.draw(p, on_sheet);
        let button = example::LAMP_BUTTON;
        let from = circuit.at(on_sheet, (button.x, button.y));
        let to = circuit.at(on_sheet, (button.right(), button.bottom()));
        let held = area(from.0, from.1, to.0 - from.0, to.1 - from.1);
        p.path(
            &format!(
                "M{} {}h{}v{}h{}z",
                held.x, held.y, held.w, held.h, -held.w
            ),
            &format!("fill=\"{PRIMARY}\" fill-opacity=\"0.08\" stroke=\"{PRIMARY}\" stroke-width=\"1.4\" stroke-dasharray=\"5 3\""),
        );
        let entries = [
            Entry::Item(lang.tr("Editar TAG e valor")),
            Entry::Item(lang.tr("Girar")),
            Entry::Item(lang.tr("Espelhar")),
            Entry::This(lang.tr("Editar o símbolo...")),
            Entry::Gap,
            Entry::Item(lang.tr("Copiar")),
            Entry::Item(lang.tr("Recortar")),
            Entry::Item(lang.tr("Duplicar")),
        ];
        let corner = (held.right() - 14.0, held.center().1);
        let row = window::menu(p, corner, &entries);
        p.pointer((row.right() - 26.0, row.center().1 - 2.0));
    });
    caption(
        p,
        a,
        shot.bottom() + 8.0,
        None,
        lang.tr("Mudar o símbolo de uma peça"),
        &lang.format(
            "Na folha, clique na peça com o botão direito, ou mantenha o dedo nela, e escolha {}. Ao salvar, a peça fica com o desenho novo.",
            &[&ui(lang, "Editar o símbolo...")],
        ),
    );
    // Um símbolo novo, na janela das bibliotecas.
    let a = cell(1, 3, 1, bottom);
    let shot = area(a.x, a.y, a.w, tall);
    backdrop(p, shot);
    p.clipped(shot, 8.0, |p| libraries_window(p, lang, shot));
    caption(
        p,
        a,
        shot.bottom() + 8.0,
        None,
        lang.tr("Fazer um símbolo novo"),
        &lang.format(
            "Em {} › {}, abra a sua biblioteca e escolha {}. Comece em branco ou por uma peça do programa.",
            &[
                &ui(lang, "Inserir"),
                &ui(lang, "Bibliotecas de símbolos..."),
                &ui(lang, "Novo símbolo..."),
            ],
        ),
    );
    // O menu Inserir.
    let a = cell(2, 3, 1, bottom);
    let shot = area(a.x, a.y, a.w, tall);
    backdrop(p, shot);
    p.clipped(shot, 8.0, |p| insert_menu(p, lang, shot));
    caption(
        p,
        a,
        shot.bottom() + 8.0,
        None,
        lang.tr("Ir direto ao editor"),
        &lang.format(
            "{} › {} abre o símbolo da peça selecionada na folha ou, sem nenhuma, um em branco. No celular, está no menu do canto de cima.",
            &[&ui(lang, "Inserir"), &ui(lang, "Editor de símbolos...")],
        ),
    );
    note(
        p,
        area(LEFT, BOTTOM - 56.0, RIGHT - LEFT, 56.0),
        &lang.format(
            "Os símbolos do programa nunca mudam. O que você salva fica em {}, que é criada sozinha na primeira vez.",
            &[&ui(lang, "Minha biblioteca")],
        ),
    );
}

/// A janela das bibliotecas, com a do utilizador aberta.
fn libraries_window(p: &mut Paper, lang: AppLanguage, shot: Area) {
    const SCALE: f32 = 0.64;
    let at = (shot.x + 14.0, shot.y + 18.0);
    p.placed(at, SCALE, |p| {
        let card = area(0.0, 0.0, 640.0, 700.0);
        window::card(p, card, lang.tr("Bibliotecas de símbolos"));
        const LIST: f32 = 285.0;
        window::search(
            p,
            area(20.0, 62.0, LIST, 36.0),
            lang.tr("Procurar símbolo"),
            false,
        );
        let rows = [
            (lang.tr("Minha biblioteca"), "1", true),
            (lang.tr("IEC, do programa"), "180", false),
            (lang.tr("Mais símbolos, do programa"), "2693", false),
        ];
        // A primeira está aberta, com o símbolo que tem.
        let inside = 50.0;
        for (i, (name, count, on)) in rows.into_iter().enumerate() {
            let below = if on { 0.0 } else { inside };
            let row = area(20.0, 108.0 + 46.0 * i as f32 + below, LIST, 44.0);
            if on {
                p.block(row, 6.0, SELECTED, "");
            }
            let color = if on { PRIMARY } else { INK };
            let arrow = if on {
                window::CHEVRON_DOWN
            } else {
                window::CHEVRON
            };
            p.icon(arrow, (row.x + 14.0, row.center().1), 14.0, INK);
            let used = width(count, 13.0, false) + 50.0;
            let (x, y) = (row.x + 28.0, row.center().1);
            p.label_in(x, y, LIST - used, name, pen(14.0, color).bold());
            p.label(row.right() - 8.0, y, count, pen(13.0, SOFT).end());
        }
        let icon = area(32.0, 157.0, 42.0, 40.0);
        p.block(icon, 6.0, WHITE, BORDER);
        let example = example::button(sample(lang));
        p.picture(&example::icon(&example), icon.inset(3.0));
        p.label(84.0, icon.center().1, sample(lang), pen(14.0, INK));
        let x = 20.0 + LIST + 16.0;
        p.line((x, 62.0), (x, 700.0), BORDER, 1.0);
        let (x, room) = (x + 16.0, 340.0);
        p.label(x, 72.0, lang.tr("Nome"), pen(13.0, SOFT));
        window::field(p, area(x, 85.0, room, 36.0), lang.tr("Minha biblioteca"));
        p.label(x, 143.0, lang.tr("Descrição"), pen(13.0, SOFT));
        window::field(p, area(x, 156.0, room, 36.0), "");
        let half = (room - 6.0) / 2.0;
        let new = area(x, 212.0, half, 36.0);
        window::button(p, new, lang.tr("Novo símbolo..."), Look::Chosen);
        p.block(new, 6.0, "none", PRIMARY);
        let other = area(x + half + 6.0, 212.0, half, 36.0);
        window::button(p, other, lang.tr("Importar .svg..."), Look::Plain);
        let other = area(x, 254.0, half, 36.0);
        window::button(p, other, lang.tr("Exportar..."), Look::Plain);
        let other = area(x + half + 6.0, 254.0, half, 36.0);
        window::button(p, other, lang.tr("Abrir a pasta"), Look::Plain);
        p.pointer((new.center().0 + 34.0, new.center().1 + 4.0));
    });
}

/// O menu Inserir, aberto na barra.
fn insert_menu(p: &mut Paper, lang: AppLanguage, shot: Area) {
    let bar = area(shot.x + 16.0, shot.y + 18.0, shot.w + 20.0, 34.0);
    p.block(area(bar.x, bar.y, bar.w, shot.h), 8.0, SURFACE, STRONG);
    let mut x = bar.x + 14.0;
    let mut open = x;
    let menus = [
        lang.tr("Arquivo"),
        lang.tr("Editar"),
        lang.tr("Inserir"),
        lang.tr("Folha"),
        lang.tr("Simular"),
    ];
    for (i, text) in menus.into_iter().enumerate() {
        let wide = width(text, 13.0, false);
        if i == 2 {
            open = x - 8.0;
            let a = area(open, bar.y + 5.0, wide + 16.0, 24.0);
            p.block(a, 4.0, SELECTED, "");
        }
        p.label(x, bar.y + 17.0, text, pen(13.0, INK));
        x += wide + 20.0;
    }
    let entries = [
        Entry::Item(lang.tr("Buscar peça...")),
        Entry::Gap,
        Entry::Item(lang.tr("Fio")),
        Entry::Item(lang.tr("Cabo")),
        Entry::Item(lang.tr("Texto")),
        Entry::Item(lang.tr("Imagem...")),
        Entry::Item(lang.tr("Tabela de peças")),
        Entry::Item(lang.tr("Formas")),
        Entry::Gap,
        Entry::Item(lang.tr("Bibliotecas de símbolos...")),
        Entry::This(lang.tr("Editor de símbolos...")),
    ];
    let row = window::menu(p, (open, bar.bottom() + 2.0), &entries);
    p.pointer((row.right() - 30.0, row.center().1 - 2.0));
}
