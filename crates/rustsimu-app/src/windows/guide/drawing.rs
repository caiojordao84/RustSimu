//! As páginas de desenhar: o primeiro símbolo, as ferramentas e mudar o que está feito.

use super::draw::*;
use super::example::{self, MOUSE};
use super::{
    caption, cell, figure, heading, sample, ui, window, BODY, BOTTOM, LEFT, NAME, RIGHT, SMALL, TOP,
};
use rustsimu_core::library::libraries::editor::{How, SymbolEditor, Tool, WIDTHS};
use rustsimu_core::symbols::svg_symbol::SvgFill;
use rustsimu_core::text::i18n::AppLanguage;

/// Um símbolo do princípio ao fim.
pub(super) fn first_symbol(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("Exemplo: um botão NEMA"),
        lang.tr("Seis passos, do símbolo em branco à simulação. Com qualquer outra peça é igual."),
    );
    let name = sample(lang);
    let tall = 188.0;
    let center = (-10.0, 48.0);
    let zoom = 1.72;
    let shot = |a: Area| area(a.x, a.y, a.w, tall);
    let cells: Vec<Area> = (0..6).map(|i| cell(i, 3, 2, BOTTOM)).collect();
    let texts = [
        (
            lang.tr("Escolha a peça"),
            lang.format(
                "Em {}, clique em {} e procure {}. Os bornes da peça aparecem no lugar deles.",
                &[
                    &ui(lang, "Simula como"),
                    &ui(lang, "Escolher..."),
                    &format!("*{}*", lang.tr(example::button_part())),
                ],
            ),
        ),
        (
            lang.tr("Desenhe os fios"),
            lang.format(
                "Com a ferramenta {}, a tecla {}, arraste de cada borne para dentro, três passos da grade.",
                &[&ui(lang, "Linha"), &"*2*"],
            ),
        ),
        (
            lang.tr("Faça os contatos"),
            lang.format(
                "Com o {}, a tecla {}, arraste do centro até a ponta de cada fio.",
                &[&ui(lang, "Círculo"), &"*5*"],
            ),
        ),
        (
            lang.tr("Junte a parte que se move"),
            lang.format(
                "Outra vez com a {}, faça a barra ao lado dos contatos e a haste do botão.",
                &[&ui(lang, "Linha")],
            ),
        ),
        (
            lang.tr("Desenhe-o acionado"),
            lang.format(
                "Em {}, escolha {}. Arraste uma caixa em volta da barra e da haste e, com a seta do teclado, encoste as duas nos contatos.",
                &[&ui(lang, "Acionado"), &ui(lang, "Começar por uma cópia")],
            ),
        ),
        (
            lang.tr("Salve e use"),
            lang.format(
                "Dê um nome a ele e clique em {}. Está pronto para a folha e, na simulação, muda de desenho quando é acionado.",
                &[&ui(lang, "Salvar")],
            ),
        ),
    ];
    // 1: a peça.
    let a = shot(cells[0]);
    let e = example::with_part(name);
    figure(p, a, &e, (40.0, 48.0), zoom);
    let panel = area(a.right() - 186.0, a.y + 26.0, 172.0, 78.0);
    p.shadow(panel, 8.0);
    p.block(panel, 8.0, SURFACE, STRONG);
    p.placed((panel.x + 10.0, panel.y + 9.0), 0.78, |p| {
        p.label(0.0, 8.0, lang.tr("Simula como"), pen(13.0, SOFT));
        window::simulates(p, lang, (0.0, 24.0, 195.0), example::BUTTON);
    });
    p.pointer((panel.right() - 34.0, panel.bottom() - 26.0));
    // 2, 3 e 4: as linhas e os círculos.
    let f = figure(p, shot(cells[1]), &example::with_wires(name), center, zoom);
    f.drag(p, example::WIRE.0, example::WIRE.1, (-13.0, 0.0));
    let f = figure(p, shot(cells[2]), &example::with_rings(name), center, zoom);
    p.pointer(f.at(example::RING.1));
    let f = figure(p, shot(cells[3]), &example::with_rod(name), center, zoom);
    p.pointer(f.at(example::ROD.1));
    // 5: a caixa, e o que ela apanhou já no sítio.
    let a = shot(cells[4]);
    let half = area(a.x, a.y, a.w / 2.0 - 5.0, a.h);
    let f = figure(p, half, &example::boxed(name), center, zoom);
    p.pointer(f.at(example::BOX.1));
    let half = area(a.x + a.w / 2.0 + 5.0, a.y, a.w / 2.0 - 5.0, a.h);
    figure(p, half, &example::moved(name), center, zoom);
    p.key(half.x + 10.0, half.bottom() - 18.0, "→");
    // 6: na folha, em repouso e acionado.
    let a = shot(cells[5]);
    for (i, pressed) in [false, true].into_iter().enumerate() {
        let x = a.x + (a.w / 2.0 + 5.0) * i as f32;
        let half = area(x, a.y, a.w / 2.0 - 5.0, a.h);
        p.block(half, 8.0, WHITE, STRONG);
        example::lamp(lang, true, Some(pressed)).draw(p, half.inset(4.0));
        let state = [lang.tr("Em repouso"), lang.tr("Acionado")][i];
        p.label(x + 10.0, half.y + 15.0, state, SMALL);
    }
    for (i, (name, text)) in texts.iter().enumerate() {
        caption(
            p,
            cells[i],
            cells[i].y + tall + 4.0,
            Some(i + 1),
            name,
            text,
        );
    }
}

/// Um cartão por ferramenta.
pub(super) fn tools(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("As ferramentas"),
        lang.tr("O que você acabou de desenhar fica selecionado, para mudar logo o traço. A forma seguinte sai igual."),
    );
    let tall = 168.0;
    let both = |first: &str, then: &str| format!("{first} {then}");
    let cards = [
        (
            lang.tr("Selecionar"),
            lang.tr("Clique em uma linha para selecioná-la, ou arraste em volta de várias.")
                .to_string(),
        ),
        (
            lang.tr("Linha"),
            both(
                lang.tr("Marque o início e o fim da linha, ou arraste."),
                lang.tr("Com Shift, fica na horizontal, na vertical ou a 45°."),
            ),
        ),
        (
            lang.tr("Polilinha"),
            both(
                lang.tr("Marque os cantos, um de cada vez."),
                lang.tr(
                    "Clique de novo no último para concluir, ou no primeiro para fechar a figura.",
                ),
            ),
        ),
        (
            lang.tr("Retângulo"),
            both(
                lang.tr("Marque dois cantos opostos, ou arraste."),
                lang.tr("Com Shift, sai um quadrado."),
            ),
        ),
        (
            lang.tr("Círculo"),
            lang.tr("Marque o centro e a borda, ou arraste do centro para fora.")
                .to_string(),
        ),
        (
            lang.tr("Arco"),
            lang.tr("Marque as duas pontas do arco. Depois puxe o ponto do meio.")
                .to_string(),
        ),
        (
            lang.tr("Texto"),
            both(
                lang.tr("Marque onde fica o texto."),
                lang.tr("Escreva nas propriedades, onde também se escolhe o tamanho."),
            ),
        ),
        (
            lang.tr("Borne"),
            both(
                lang.tr("Marque onde fica o borne."),
                lang.tr("Um símbolo que simula uma peça já vem com os bornes dela."),
            ),
        ),
    ];
    for (i, (name, text)) in cards.iter().enumerate() {
        let a = cell(i, 4, 2, BOTTOM);
        let shot = area(a.x, a.y, a.w, tall);
        tool_figure(p, shot, i);
        let y = shot.bottom() + 24.0;
        window::tool(p, area(a.x, y - 15.0, 30.0, 30.0), window::TOOLS[i], true);
        p.label(a.x + 40.0, y, name, NAME);
        p.key(a.right() - 20.0, y, &(i + 1).to_string());
        let end = p.paragraph(a.x, y + 20.0, a.w, text, BODY);
        p.check(text, end, a.bottom());
    }
}

/// O gesto de cada ferramenta, pela ordem da barra.
fn tool_figure(p: &mut Paper, a: Area, tool: usize) {
    let zoom = 1.9;
    let mut e = example::blank("", "");
    let by = Tool::ALL[tool];
    let show = |p: &mut Paper, e: &SymbolEditor| figure(p, a, e, (40.0, 28.0), zoom);
    match by {
        Tool::Select => {
            example::lines(
                &mut e,
                &[((8.0, 0.0), (8.0, 56.0)), ((32.0, 16.0), (32.0, 40.0))],
            );
            example::drag(&mut e, Tool::Circle, (64.0, 28.0), (64.0, 40.0));
            example::rest(&mut e);
            example::start(&mut e, Tool::Select, (20.0, 8.0), (84.0, 50.0));
            let f = show(p, &e);
            p.pointer(f.at((84.0, 50.0)));
        }
        Tool::Line => {
            example::start(&mut e, by, (8.0, 48.0), (72.0, 8.0));
            let f = show(p, &e);
            p.pointer(f.at((72.0, 8.0)));
        }
        Tool::Polyline => {
            e.set_tool(by);
            for at in [(8.0, 48.0), (8.0, 8.0), (48.0, 8.0)] {
                e.tap(at, MOUSE);
            }
            e.hover(Some((72.0, 40.0)), MOUSE);
            let f = show(p, &e);
            p.pointer(f.at((72.0, 40.0)));
        }
        Tool::Rect => {
            example::start(&mut e, by, (8.0, 8.0), (72.0, 48.0));
            let f = show(p, &e);
            p.pointer(f.at((72.0, 48.0)));
        }
        Tool::Circle => {
            example::start(&mut e, by, (40.0, 28.0), (64.0, 28.0));
            let f = show(p, &e);
            p.pointer(f.at((64.0, 28.0)));
        }
        Tool::Arc => {
            example::drag(&mut e, by, (8.0, 40.0), (72.0, 40.0));
            let f = show(p, &e);
            p.pointer(f.at((40.0, 8.0)));
        }
        Tool::Text => {
            example::drag(&mut e, Tool::Circle, (40.0, 24.0), (64.0, 24.0));
            e.set_tool(by);
            e.tap((40.0, 24.0), MOUSE);
            e.set_text("M");
            let f = show(p, &e);
            p.pointer(f.at((58.0, 34.0)));
        }
        Tool::Terminal => {
            example::lines(
                &mut e,
                &[((0.0, 0.0), (0.0, 24.0)), ((48.0, 0.0), (48.0, 24.0))],
            );
            example::drag(&mut e, Tool::Rect, (-16.0, 24.0), (64.0, 56.0));
            e.set_tool(by);
            e.tap((0.0, 0.0), MOUSE);
            e.set_tool(by);
            e.hover(Some((48.0, 0.0)), MOUSE);
            let f = figure(p, a, &e, (24.0, 26.0), zoom);
            p.pointer(f.at((48.0, 0.0)));
        }
    }
}

/// O que se faz ao que já está desenhado.
pub(super) fn changing(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("Mudar o desenho"),
        &lang.format(
            "Com a ferramenta {}. Qualquer mudança se desfaz com Ctrl + Z.",
            &[&ui(lang, "Selecionar")],
        ),
    );
    let tall = 184.0;
    let cards = [
        (
            lang.tr("Mover"),
            lang.tr("Arraste o que está selecionado. As setas movem um passo da grade; com Shift, meio módulo.").to_string(),
        ),
        (
            lang.tr("Mudar a forma"),
            lang.tr("Puxe os pontos azuis: a ponta de uma linha, o canto de uma figura ou o meio de um arco.").to_string(),
        ),
        (
            lang.tr("Selecionar várias"),
            lang.tr("Arraste uma caixa em volta delas, a partir do vazio. Ctrl + clique inclui ou tira uma.").to_string(),
        ),
        (
            lang.tr("Copiar"),
            lang.format(
                "Arraste com Ctrl para levar uma cópia, ou use {}.",
                &[&ui(lang, "Duplicar")],
            ),
        ),
        (
            lang.tr("Girar e espelhar"),
            lang.tr("Nas propriedades, ou com as teclas R, H e V.").to_string(),
        ),
        (
            lang.tr("Traço e preenchimento"),
            lang.tr("Três espessuras, tracejado e vermelho de aviso. As figuras fechadas podem ter fundo.").to_string(),
        ),
    ];
    for (i, (name, text)) in cards.iter().enumerate() {
        let a = cell(i, 3, 2, BOTTOM);
        let shot = area(a.x, a.y, a.w, tall);
        change_figure(p, lang, shot, i);
        caption(p, a, shot.bottom() + 4.0, None, name, text);
    }
}

/// Uma peça em L com um furo, para mudar.
fn bracket() -> SymbolEditor {
    let mut e = example::blank("", "");
    e.set_tool(Tool::Polyline);
    for at in [
        (0.0, 0.0),
        (0.0, 48.0),
        (48.0, 48.0),
        (48.0, 32.0),
        (16.0, 32.0),
        (16.0, 0.0),
        (0.0, 0.0),
    ] {
        e.tap(at, MOUSE);
    }
    e.finish();
    e
}

/// Um nome escrito por cima da grelha, ao lado do que ele diz.
fn name_beside(p: &mut Paper, (x, y): Point, text: &str) {
    let wide = width(text, SMALL.size, false);
    p.block(area(x - 3.0, y - 8.0, wide + 6.0, 16.0), 2.0, WHITE, "");
    p.label(x, y, text, pen(SMALL.size, INK));
}

fn change_figure(p: &mut Paper, lang: AppLanguage, a: Area, which: usize) {
    let zoom = 1.9;
    match which {
        0 => {
            let mut e = example::with_before(bracket());
            let (from, to) = ((0.0, 40.0), (56.0, 40.0));
            e.start_drag(from, MOUSE);
            e.drag(to, MOUSE);
            let f = figure(p, a, &e, (52.0, 24.0), zoom);
            p.arrow(f.at((18.0, 40.0)), f.at((53.0, 40.0)));
            p.pointer(f.at(to));
        }
        1 => {
            let mut e = example::blank("", "");
            example::drag(&mut e, Tool::Line, (0.0, 48.0), (64.0, 48.0));
            let mut e = example::with_before(e);
            e.tap((32.0, 48.0), MOUSE);
            e.start_drag((64.0, 48.0), MOUSE);
            e.end_drag((64.0, 8.0), MOUSE);
            let f = figure(p, a, &e, (36.0, 28.0), zoom);
            f.drag(p, (64.0, 48.0), (64.0, 8.0), (15.0, 2.0));
        }
        2 => {
            let mut e = example::blank("", "");
            example::lines(
                &mut e,
                &[
                    ((0.0, 0.0), (0.0, 56.0)),
                    ((24.0, 16.0), (24.0, 40.0)),
                    ((40.0, 16.0), (40.0, 40.0)),
                ],
            );
            example::drag(&mut e, Tool::Circle, (72.0, 28.0), (72.0, 40.0));
            example::rest(&mut e);
            example::drag(&mut e, Tool::Select, (12.0, 6.0), (92.0, 50.0));
            figure(p, a, &e, (44.0, 28.0), zoom);
        }
        3 => {
            let mut e = example::blank("", "");
            example::drag(&mut e, Tool::Circle, (8.0, 28.0), (8.0, 44.0));
            e.set_tool(Tool::Select);
            let copy = How {
                copy: true,
                ..MOUSE
            };
            e.start_drag((8.0, 44.0), copy);
            e.drag((64.0, 44.0), copy);
            let f = figure(p, a, &e, (40.0, 28.0), zoom);
            p.arrow(f.at((8.0, 28.0)), f.at((62.0, 28.0)));
            p.pointer(f.at((64.0, 44.0)));
            p.key(a.x + 12.0, a.bottom() - 20.0, "Ctrl");
        }
        4 => {
            let third = (a.w - 20.0) / 3.0;
            for (i, key) in ["R", "H", "V"].into_iter().enumerate() {
                let mut e = example::with_before(bracket());
                e.tap((0.0, 24.0), MOUSE);
                match i {
                    0 => e.rotate(),
                    1 => e.mirror(false),
                    _ => e.mirror(true),
                }
                e.select_none();
                let a = area(a.x + (third + 10.0) * i as f32, a.y, third, a.h);
                figure(p, a, &e, (24.0, 24.0), 1.35);
                let end = p.key(a.x + 10.0, a.y + 20.0, key);
                let icon = [window::ROTATE, window::MIRROR, window::MIRROR_V][i];
                p.icon(icon, (end + 16.0, a.y + 20.0), 16.0, INK);
            }
        }
        _ => {
            let mut e = example::blank("", "");
            let step = 12.0;
            e.set_step(4);
            for (i, thick) in WIDTHS.into_iter().chain([1.0, 1.0]).enumerate() {
                let y = step * i as f32;
                example::drag(&mut e, Tool::Line, (0.0, y), (24.0, y));
                e.set_width(thick);
                e.set_dashed(i == 3);
                e.set_alert(i == 4);
            }
            let fills = [SvgFill::None, SvgFill::Tint, SvgFill::Solid];
            for (i, fill) in fills.into_iter().enumerate() {
                let y = 20.0 * i as f32 - 4.0;
                example::drag(&mut e, Tool::Rect, (96.0, y), (116.0, y + 12.0));
                e.set_alert(false);
                e.set_fill(fill);
            }
            example::rest(&mut e);
            let f = figure(p, a, &e, (72.0, 24.0), zoom);
            let strokes = [
                lang.tr("Fino"),
                lang.tr("Normal"),
                lang.tr("Grosso"),
                lang.tr("Tracejado"),
                lang.tr("Vermelho, de aviso"),
            ];
            for (i, name) in strokes.into_iter().enumerate() {
                let (x, y) = f.at((24.0, step * i as f32));
                name_beside(p, (x + 9.0, y), name);
            }
            let fills = [lang.tr("Nenhum"), lang.tr("Suave"), lang.tr("Cheio")];
            for (i, name) in fills.into_iter().enumerate() {
                let (x, y) = f.at((116.0, 20.0 * i as f32 + 2.0));
                name_beside(p, (x + 9.0, y), name);
            }
        }
    }
}

/// As medidas que ligam um símbolo às folhas.
pub(super) fn grid_and_terminals(p: &mut Paper, lang: AppLanguage) {
    heading(
        p,
        lang.tr("A grade e os bornes"),
        lang.tr(
            "É a mesma grade das folhas: um símbolo bem encaixado se liga aos fios sem ajustes.",
        ),
    );
    let a = area(LEFT, TOP, 500.0, BOTTOM - TOP);
    let mut e = example::blank(sample(lang), "t7000");
    example::lines(
        &mut e,
        &[
            ((0.0, 0.0), (0.0, 32.0)),
            ((0.0, 64.0), (0.0, 96.0)),
            ((-16.0, 32.0), (0.0, 64.0)),
        ],
    );
    example::rest(&mut e);
    let f = figure(p, a, &e, (2.0, 46.0), 4.4);
    let (one, two) = (lang.tr("1 módulo"), lang.tr("2 módulos"));
    p.dimension(f.at((-32.0, 0.0)), f.at((-32.0, 96.0)), two);
    p.dimension(f.at((0.0, -12.0)), f.at((48.0, -12.0)), one);
    p.dimension(
        f.at((24.0, 108.0)),
        f.at((48.0, 108.0)),
        lang.tr("meio módulo"),
    );
    p.dimension(f.at((-32.0, 108.0)), f.at((-24.0, 108.0)), "8");
    // Os números das notas, ao pé do que elas dizem.
    let (label, small) = (|t: &str| width(t, 12.5, true), 17.0);
    let (x, y) = f.at((24.0, -12.0));
    let marks = [
        (x - label(one) / 2.0 - small, y - 14.0),
        {
            let (x, y) = f.at((-32.0, 48.0));
            (x - 10.0 - label(two) / 2.0, y - 22.0)
        },
        {
            let (x, y) = f.at((-28.0, 108.0));
            (x - 4.0 - small, y - 14.0)
        },
        {
            let (x, y) = f.at((0.0, 64.0));
            (x + 20.0, y)
        },
        {
            let (x, y) = f.at((24.0, 14.0));
            (x + 8.0, y - 4.0)
        },
    ];
    for (i, mark) in marks.into_iter().enumerate() {
        p.number(i + 1, mark);
    }
    let notes = [
        (
            lang.tr("Módulo"),
            lang.tr("As linhas fortes marcam os módulos, por onde passam os fios das folhas. Os bornes encaixam nelas ou no meio entre duas."),
        ),
        (
            lang.tr("Altura de um contato"),
            lang.tr("Dois módulos de um borne ao outro, como nos contatos do programa: assim os símbolos ficam alinhados uns com os outros."),
        ),
        (
            lang.tr("Passo da grade"),
            lang.tr("As linhas encaixam de 8 em 8: são seis passos por módulo. Para um detalhe, passe para 4, 2 ou 1 com a tecla G ou no canto de baixo da janela."),
        ),
        (
            lang.tr("Pontas"),
            lang.tr("Perto da ponta de outra linha ou de um borne, o que você desenha encaixa ali, mesmo fora da grade."),
        ),
        (
            lang.tr("Nomes dos bornes"),
            lang.tr("Não é preciso desenhá-los: a folha os escreve ao lado de cada borne, e eles mudam nas propriedades de cada peça."),
        ),
    ];
    let x = a.right() + 36.0;
    let mut y = TOP + 4.0;
    for (i, (name, text)) in notes.into_iter().enumerate() {
        p.number(i + 1, (x + 10.5, y + 10.0));
        p.label(x + 32.0, y + 10.0, name, NAME);
        y = p.paragraph(x + 32.0, y + 24.0, RIGHT - x - 32.0, text, BODY) + 14.0;
    }
    // Porque é que a altura é sempre a mesma.
    let shot = area(x, BOTTOM - 160.0, 214.0, 160.0);
    p.check("notas", y, shot.y);
    p.block(shot, 8.0, WHITE, STRONG);
    example::parallel(lang).draw(p, shot.inset(4.0));
    let x = shot.right() + 20.0;
    let text = lang.tr("Com a mesma altura, dois contatos em paralelo se ligam com fios retos.");
    let tall = height(text, RIGHT - x, BODY);
    p.paragraph(x, shot.center().1 - tall / 2.0, RIGHT - x, text, BODY);
    p.check(text, tall, shot.h);
}
