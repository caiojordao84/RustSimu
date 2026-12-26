use super::*;
use crate::library::libraries::{base, bases, terminals_of, MOST_TERMINALS};
use crate::sheet::viewport::View;
use crate::text::i18n::AppLanguage;

const MOUSE: How = How {
    reach: 2.0,
    mouse: true,
    add: false,
    copy: false,
    straight: false,
    under: false,
};
const FINGER: How = How {
    reach: 6.0,
    mouse: false,
    ..MOUSE
};
const SHIFT: How = How {
    straight: true,
    ..MOUSE
};

fn blank(like: &str) -> SymbolEditor {
    let symbol = Symbol {
        name: "Novo".into(),
        like: like.into(),
        terminals: base(like).map(terminals_of).unwrap_or_default(),
        ..Default::default()
    };
    SymbolEditor::open(symbol).expect("em branco")
}

fn draw(e: &mut SymbolEditor, tool: Tool, points: &[Point]) {
    e.set_tool(tool);
    for p in points {
        e.tap(*p, MOUSE);
    }
}

fn drag(e: &mut SymbolEditor, from: Point, to: Point, how: How) -> Done {
    e.start_drag(from, how);
    e.end_drag(to, how)
}

fn line(a: Point, b: Point) -> SvgShape {
    SvgShape::Line {
        x1: a.0,
        y1: a.1,
        x2: b.0,
        y2: b.1,
        dashed: false,
    }
}

fn shapes(e: &SymbolEditor) -> Vec<SvgShape> {
    e.shown().iter().map(|f| f.shape.clone()).collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.06
}

/// Os números de dois desenhos, sem contar com os centésimos.
fn same_drawing(a: &[Figure], b: &[Figure]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            let (one, other) = (a.area(), b.area());
            std::mem::discriminant(&a.shape) == std::mem::discriminant(&b.shape)
                && a.fill() == b.fill()
                && a.dashed() == b.dashed()
                && close(one.0, other.0)
                && close(one.1, other.1)
                && close(one.2, other.2)
                && close(one.3, other.3)
        })
}

#[test]
fn uma_linha_faz_se_com_dois_toques_ou_a_arrastar() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.7, 1.0), (25.0, 47.0)]);
    assert_eq!(shapes(&e), [line((0.0, 0.0), (24.0, 48.0))]);
    assert_eq!(
        e.chosen().len(),
        1,
        "fica escolhida, para lhe mudar o traço"
    );

    drag(&mut e, (24.0, 47.0), (40.0, 47.0), MOUSE);
    assert_eq!(shapes(&e)[1], line((24.0, 48.0), (40.0, 48.0)));
    assert_eq!(
        e.tool(),
        Tool::Line,
        "a ferramenta fica para a linha seguinte"
    );

    // Outra vez no mesmo ponto: nada fica a meio.
    draw(&mut e, Tool::Line, &[(80.0, 0.0), (80.0, 0.0)]);
    assert!(!e.is_drawing());
    assert_eq!(shapes(&e).len(), 2);
}

#[test]
fn encosta_se_as_pontas_e_senao_a_grelha() {
    let mut e = blank("");
    e.set_step(1);
    draw(&mut e, Tool::Line, &[(3.0, 3.0), (21.0, 3.0)]);
    e.set_step(8);
    // A ponta fora da grelha chama de perto…
    draw(&mut e, Tool::Line, &[(20.0, 3.6), (24.0, 24.0)]);
    assert_eq!(shapes(&e)[1], line((21.0, 3.0), (24.0, 24.0)));
    // … mas não tapa os pontos da grelha à volta dela.
    draw(&mut e, Tool::Line, &[(24.0, 0.2), (48.0, 0.0)]);
    assert_eq!(shapes(&e)[2], line((24.0, 0.0), (48.0, 0.0)));
}

#[test]
fn shift_endireita() {
    let mut e = blank("");
    e.set_tool(Tool::Line);
    drag(&mut e, (0.0, 0.0), (48.0, 8.0), SHIFT);
    drag(&mut e, (0.0, 0.0), (8.0, -48.0), SHIFT);
    drag(&mut e, (0.0, 0.0), (48.0, 40.0), SHIFT);
    e.set_tool(Tool::Rect);
    drag(&mut e, (0.0, 0.0), (-48.0, 16.0), SHIFT);
    let all = shapes(&e);
    assert_eq!(all[0], line((0.0, 0.0), (48.0, 0.0)));
    assert_eq!(all[1], line((0.0, 0.0), (0.0, -48.0)));
    assert_eq!(all[2], line((0.0, 0.0), (48.0, 48.0)));
    let SvgShape::Rect { x, y, w, h, .. } = all[3] else {
        panic!("{:?}", all[3])
    };
    assert_eq!((x, y, w, h), (-48.0, 0.0, 48.0, 48.0));
}

#[test]
fn linha_de_varios_cantos_acaba_ou_fecha_se() {
    let mut e = blank("");
    let corners = [(0.0, 0.0), (24.0, 0.0), (24.0, 24.0)];
    draw(&mut e, Tool::Polyline, &corners);
    assert!(e.is_drawing() && shapes(&e).is_empty());
    // No último ponto outra vez: acaba.
    assert_eq!(e.tap((24.0, 25.0), MOUSE), Done::Changed);
    let open = SvgShape::Polyline {
        points: corners.to_vec(),
    };
    assert_eq!(shapes(&e), [open]);

    // No primeiro: fecha-se.
    draw(&mut e, Tool::Polyline, &corners);
    e.tap((1.0, 0.0), MOUSE);
    let closed = SvgShape::Polygon {
        points: corners.to_vec(),
        fill: SvgFill::None,
    };
    assert_eq!(shapes(&e)[1], closed);
    assert_eq!(e.look().closed, Some(true));
    e.set_closed(false);
    assert_eq!(e.look().closed, Some(false));

    // Desfazer a meio tira o último canto; Esc fica com os que há.
    draw(&mut e, Tool::Polyline, &corners);
    e.undo();
    assert_eq!(e.points_marked(), 2);
    assert!(e.escape());
    assert_eq!(shapes(&e)[2], line((0.0, 0.0), (24.0, 0.0)));
    assert_eq!(e.tool(), Tool::Polyline);
    assert!(e.escape() && e.tool() == Tool::Select);
    assert!(e.escape() && e.chosen().is_empty());
    assert!(!e.escape());
}

#[test]
fn arcos() {
    for (a, b) in [((0.0, 0.0), (48.0, 0.0)), ((10.0, 30.0), (-20.0, 5.0))] {
        for rise in [4.0, 12.0, 24.0, 40.0, -9.0, -50.0] {
            let arc = Arc { a, b, rise };
            let SvgShape::Polyline { points } = arc.shape() else {
                panic!("devia ser um arco")
            };
            let top = arc.top();
            assert!(
                (points.iter()).any(|p| far(*p, top) < 0.01),
                "{rise}: passa pelo meio"
            );
            let read = Arc::of(&points).expect("lê-se outra vez");
            assert!((read.rise - rise).abs() < 0.05, "{rise}: {read:?}");
        }
    }
    let up = Arc {
        a: (0.0, 0.0),
        b: (48.0, 0.0),
        rise: 24.0,
    };
    assert_eq!(up.top(), (24.0, -24.0), "da esquerda para a direita, sobe");
    // Um ziguezague, meia figura de oito lados e um círculo fechado não são arcos.
    let zigzag: Vec<Point> = (0..8)
        .map(|i| (i as f32 * 8.0, (i % 2) as f32 * 8.0))
        .collect();
    assert_eq!(Arc::of(&zigzag), None);
    let sides: Vec<Point> = (0..5)
        .map(|i| (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos())
        .map(|(s, c)| (24.0 * c, 24.0 * s))
        .collect();
    assert_eq!(Arc::of(&sides), None);
}

#[test]
fn um_arco_muda_se_pelo_meio_e_pelas_pontas() {
    let mut e = blank("");
    draw(&mut e, Tool::Arc, &[(0.0, 0.0), (48.0, 0.0)]);
    assert_eq!(e.tool(), Tool::Select, "com as pegas à vista");
    let handles = e.handles();
    assert_eq!(handles.len(), 3);
    assert_eq!(handles[1], (Handle::Middle, (24.0, -24.0)));

    drag(&mut e, (24.0, -24.0), (25.0, -9.0), MOUSE);
    let SvgShape::Polyline { points } = &shapes(&e)[0] else {
        panic!("continua a ser um arco")
    };
    assert!((Arc::of(points).expect("arco").rise - 8.0).abs() < 0.05);

    drag(&mut e, (48.0, 0.0), (96.0, 0.0), MOUSE);
    let SvgShape::Polyline { points } = &shapes(&e)[0] else {
        panic!("continua a ser um arco")
    };
    let wider = Arc::of(points).expect("arco");
    assert_eq!(wider.b, (96.0, 0.0));
    assert!((wider.rise - 16.0).abs() < 0.1, "dá a mesma volta");

    // Sem altura, é uma linha direita.
    let middle = e.handles()[1].1;
    drag(&mut e, middle, (48.0, 1.0), MOUSE);
    assert_eq!(shapes(&e), [line((0.0, 0.0), (96.0, 0.0))]);
}

#[test]
fn circulos_e_retangulos_esticam_pelas_pegas() {
    let mut e = blank("");
    draw(&mut e, Tool::Circle, &[(48.0, 48.0), (72.0, 56.0)]);
    let circle = |e: &SymbolEditor| match shapes(e)[0] {
        SvgShape::Circle { cx, cy, r, .. } => (cx, cy, r, r),
        SvgShape::Ellipse { cx, cy, rx, ry, .. } => (cx, cy, rx, ry),
        ref s => panic!("{s:?}"),
    };
    assert_eq!(circle(&e), (48.0, 48.0, 24.0, 24.0));
    e.set_tool(Tool::Select);
    e.tap((72.0, 48.0), MOUSE);
    assert_eq!(e.handles().len(), 8);
    // Um lado faz uma elipse, um canto conserva a forma, e o centro não sai do sítio.
    drag(&mut e, (72.0, 48.0), (96.0, 48.0), MOUSE);
    assert_eq!(circle(&e), (48.0, 48.0, 48.0, 24.0));
    drag(&mut e, (0.0, 48.0), (24.0, 48.0), MOUSE);
    assert_eq!(circle(&e), (48.0, 48.0, 24.0, 24.0));
    assert!(matches!(shapes(&e)[0], SvgShape::Circle { .. }));
    drag(&mut e, (72.0, 72.0), (88.0, 80.0), MOUSE);
    assert_eq!(circle(&e), (48.0, 48.0, 40.0, 40.0));

    let mut e = blank("");
    draw(&mut e, Tool::Rect, &[(0.0, 0.0), (48.0, 24.0)]);
    e.set_tool(Tool::Select);
    e.tap((48.0, 12.0), MOUSE);
    drag(&mut e, (48.0, 24.0), (32.0, 40.0), MOUSE);
    let SvgShape::Rect { x, y, w, h, .. } = shapes(&e)[0] else {
        panic!("um retângulo")
    };
    assert_eq!((x, y, w, h), (0.0, 0.0, 32.0, 40.0));
}

#[test]
fn escolher_com_o_rato() {
    let mut e = blank("");
    draw(&mut e, Tool::Rect, &[(0.0, 0.0), (48.0, 48.0)]);
    draw(&mut e, Tool::Line, &[(8.0, 24.0), (40.0, 24.0)]);
    draw(&mut e, Tool::Circle, &[(80.0, 24.0), (96.0, 24.0)]);
    e.set_tool(Tool::Select);
    let chosen = |e: &SymbolEditor| e.chosen().iter().copied().collect::<Vec<_>>();
    // Um traço, dentro de uma figura vazia e o vazio.
    e.tap((20.0, 25.0), MOUSE);
    assert_eq!(chosen(&e), [Pick::Shape(1)]);
    e.tap((20.0, 40.0), MOUSE);
    assert_eq!(chosen(&e), [Pick::Shape(0)]);
    e.tap((60.0, 80.0), MOUSE);
    assert!(chosen(&e).is_empty());
    // Juntar e tirar.
    let add = How { add: true, ..MOUSE };
    e.tap((20.0, 24.0), MOUSE);
    e.tap((80.0, 8.0), add);
    assert_eq!(chosen(&e), [Pick::Shape(1), Pick::Shape(2)]);
    e.tap((20.0, 24.0), add);
    assert_eq!(chosen(&e), [Pick::Shape(2)]);
    // A caixa apanha o que toca.
    e.select_none();
    drag(&mut e, (60.0, 20.0), (30.0, 30.0), MOUSE);
    assert_eq!(chosen(&e), [Pick::Shape(0), Pick::Shape(1)]);
    // O que está por baixo.
    e.set_step(1);
    draw(&mut e, Tool::Line, &[(10.0, 24.0), (30.0, 24.0)]);
    e.set_tool(Tool::Select);
    let under = How {
        under: true,
        ..MOUSE
    };
    e.tap((20.0, 24.0), MOUSE);
    assert_eq!(chosen(&e), [Pick::Shape(3)]);
    e.tap((20.0, 24.0), under);
    assert_eq!(chosen(&e), [Pick::Shape(1)]);
    e.tap((20.0, 24.0), under);
    assert_eq!(chosen(&e), [Pick::Shape(0)], "o retângulo à volta");
    e.tap((20.0, 24.0), under);
    assert_eq!(chosen(&e), [Pick::Shape(3)], "dá a volta");
}

#[test]
fn arrastar_com_o_rato_e_com_o_dedo() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 48.0)]);
    e.set_tool(Tool::Select);
    e.select_none();
    // O rato agarra logo; o dedo só arrasta o que está escolhido, para poder mover a vista.
    assert!(!e.start_drag((0.0, 20.0), FINGER));
    drag(&mut e, (0.0, 20.0), (17.0, 21.0), MOUSE);
    assert_eq!(shapes(&e), [line((16.0, 0.0), (16.0, 48.0))]);
    assert!(e.start_drag((16.0, 25.0), FINGER));
    e.end_drag((0.0, 25.0), FINGER);
    assert_eq!(shapes(&e), [line((0.0, 0.0), (0.0, 48.0))]);

    // Com Ctrl leva uma cópia; se não sair do sítio, nada.
    let copy = How {
        copy: true,
        add: true,
        ..MOUSE
    };
    drag(&mut e, (0.0, 20.0), (48.0, 20.0), copy);
    let two = [
        line((0.0, 0.0), (0.0, 48.0)),
        line((48.0, 0.0), (48.0, 48.0)),
    ];
    assert_eq!(shapes(&e), two);
    drag(&mut e, (48.0, 20.0), (49.0, 20.0), copy);
    assert_eq!(shapes(&e).len(), 2);
    e.undo();
    assert_eq!(shapes(&e).len(), 1);

    // Esc a meio repõe.
    e.start_drag((0.0, 25.0), MOUSE);
    e.drag((40.0, 25.0), MOUSE);
    assert_ne!(shapes(&e), [line((0.0, 0.0), (0.0, 48.0))]);
    assert!(e.escape());
    assert_eq!(shapes(&e), [line((0.0, 0.0), (0.0, 48.0))]);
}

#[test]
fn dedo_parado_junta_e_abre_uma_caixa() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 48.0)]);
    draw(&mut e, Tool::Line, &[(48.0, 0.0), (48.0, 48.0)]);
    e.set_tool(Tool::Select);
    e.select_none();
    assert!(e.hold((1.0, 20.0), FINGER));
    assert!(e.hold((49.0, 20.0), FINGER));
    assert_eq!(e.chosen().len(), 2);
    e.select_none();
    assert!(e.hold((-20.0, -20.0), FINGER));
    e.drag((60.0, 10.0), FINGER);
    assert!(e.picture(&View::default()).frame.is_some());
    e.end_drag((60.0, 10.0), FINGER);
    assert_eq!(e.chosen().len(), 2);
}

#[test]
fn rodar_e_espelhar_voltam_ao_mesmo_sitio() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (24.0, 48.0)]);
    draw(&mut e, Tool::Rect, &[(8.0, 8.0), (40.0, 24.0)]);
    draw(&mut e, Tool::Arc, &[(0.0, 48.0), (0.0, 72.0)]);
    e.set_tool(Tool::Text);
    e.tap((24.0, 16.0), MOUSE);
    e.select_all();
    let before = e.shown().to_vec();
    e.rotate();
    assert!(!same_drawing(&before, e.shown()));
    for _ in 0..3 {
        e.rotate();
    }
    assert!(same_drawing(&before, e.shown()));
    e.mirror(false);
    e.mirror(false);
    e.mirror(true);
    e.mirror(true);
    assert!(same_drawing(&before, e.shown()));
    // As letras de um grupo ficam direitas; as de um texto sozinho rodam.
    let rotation = |e: &SymbolEditor| match e.shown()[3].shape {
        SvgShape::Text { rotation, .. } => rotation,
        _ => panic!("um texto"),
    };
    assert_eq!(rotation(&e), 0.0);
    e.tap((24.0, 16.0), MOUSE);
    e.rotate();
    assert_eq!(rotation(&e), -90.0);
    let middle = drawing::text_middle(&e.shown()[3].shape);
    assert!(close(middle.0, 24.0) && close(middle.1, 16.0));
    e.rotate();
    assert_eq!(rotation(&e), 0.0);
}

#[test]
fn textos() {
    let mut e = blank("");
    e.set_tool(Tool::Text);
    assert_eq!(e.tap((23.0, 25.0), MOUSE), Done::Text);
    e.set_text("K");
    e.set_text("KM1");
    e.set_text_size(TEXT_SIZES[2]);
    let look = e.look();
    assert_eq!(look.text.as_deref(), Some("KM1"));
    assert_eq!(look.size, Some(TEXT_SIZES[2]));
    assert!(!look.stroke);
    let middle = drawing::text_middle(&e.shown()[0].shape);
    assert!(close(middle.0, 24.0) && close(middle.1, 24.0), "{middle:?}");
    // Pôr o texto e escrevê-lo é um passo só; o tamanho é outro.
    e.undo();
    assert_eq!(e.look().size, Some(TEXT_SIZES[1]));
    e.undo();
    assert!(shapes(&e).is_empty() && !e.can_undo());
    e.redo();
    assert_eq!(e.look().text.as_deref(), Some("KM1"));
    // Sem letras, desaparece quando se deixa de o escolher.
    e.set_text(" ");
    assert_eq!(shapes(&e).len(), 1);
    e.select_none();
    assert!(shapes(&e).is_empty());
}

#[test]
fn bornes_de_um_desenho_sem_peca() {
    let mut e = blank("");
    draw(&mut e, Tool::Terminal, &[(2.0, 1.0), (30.0, 100.0)]);
    let all = |e: &SymbolEditor| -> Vec<(String, i32, i32)> {
        let all = e.terminals().iter();
        all.map(|t| (t.name.clone(), t.x, t.y)).collect()
    };
    assert_eq!(all(&e), [("1".into(), 0, 0), ("2".into(), 24, 96)]);
    // No mesmo sítio escolhe o que lá está.
    assert_eq!(e.tap((0.0, 0.0), MOUSE), Done::Shown);
    assert_eq!(e.look().terminal, Some(0));
    e.rename_terminal(0, " A1 ");
    e.delete().expect("sem peça, os bornes apagam-se");
    assert_eq!(all(&e), [("2".into(), 24, 96)]);
    e.undo();
    assert_eq!(all(&e)[0].0, "A1");
    // O número mais baixo livre, até nove.
    for i in 0..8 {
        draw(&mut e, Tool::Terminal, &[(48.0 * i as f32 + 48.0, 0.0)]);
    }
    assert_eq!(e.terminals()[2].name, "1");
    assert_eq!(e.terminals()[3].name, "3");
    assert_eq!(e.terminals().len(), MOST_TERMINALS);
    assert!(e.may_add_terminal().is_err());
    // Os bornes andam de meio em meio módulo, e o resto da seleção com eles.
    draw(&mut e, Tool::Line, &[(24.0, 96.0), (24.0, 72.0)]);
    e.set_tool(Tool::Select);
    e.tap((24.0, 96.0), MOUSE);
    e.tap((24.0, 80.0), How { add: true, ..MOUSE });
    e.nudge(1, 0, false);
    assert_eq!(e.terminals()[1].x, 48);
    assert_eq!(shapes(&e), [line((48.0, 96.0), (48.0, 72.0))]);
}

#[test]
fn os_bornes_de_uma_peca_so_mudam_de_sitio() {
    let mut e = blank("t9000");
    let count = e.terminals().len();
    assert!(count > 1);
    draw(&mut e, Tool::Terminal, &[(240.0, 240.0)]);
    assert_eq!(e.terminals().len(), count);
    e.set_tool(Tool::Select);
    e.choose([Pick::Terminal(0)]);
    assert!(e.delete().is_err());
    assert_eq!(e.terminals().len(), count);
    let before = e.terminals()[0].clone();
    e.nudge(-1, 0, false);
    assert_eq!(e.terminals()[0].x, before.x - STEP);
}

#[test]
fn o_traco_escolhido_fica_para_o_seguinte() {
    let mut e = blank("");
    e.set_tool(Tool::Rect);
    e.set_width(1.5);
    e.set_fill(SvgFill::Tint);
    e.set_alert(true);
    draw(&mut e, Tool::Rect, &[(0.0, 0.0), (24.0, 24.0)]);
    let look = e.look();
    assert_eq!((look.width, look.fill), (Some(1.5), Some(SvgFill::Tint)));
    assert!(look.alert && look.fillable && look.dashed == Some(false));
    e.set_dashed(true);
    e.set_width(1.0);
    assert_eq!((e.look().width, e.look().dashed), (Some(1.0), Some(true)));
    let dashed = e.picture(&View::default());
    let strokes = dashed.layers.iter().filter(|l| l.stroke == Ink::Alert);
    let strokes: String = strokes.map(|l| l.path.as_str()).collect();
    assert!(strokes.matches('M').count() > 8, "às riscas: {strokes}");
    draw(&mut e, Tool::Line, &[(48.0, 0.0), (48.0, 24.0)]);
    assert_eq!(e.look().dashed, Some(true));
    e.set_width(0.75);
    e.select_all();
    assert_eq!(e.look().width, None, "não são iguais");
    assert_eq!(e.look().shapes, 2);
}

#[test]
fn escolher_a_peca_traz_os_bornes_dela() {
    let part = base("t9000").expect("bobina");
    let ours = terminals_of(part);
    // Em branco, aparecem nos lugares que têm na peça.
    let mut e = blank("");
    e.set_part("t9000");
    assert_eq!((e.like(), e.terminals()), ("t9000", &ours[..]));
    assert!(e.may_add_terminal().is_err() && e.is_modified());
    e.undo();
    assert!(e.like().is_empty() && e.terminals().is_empty());
    assert!(e.may_add_terminal().is_ok());

    // Os que já lá estão, se são tantos, ficam onde estão, com os nomes dela.
    let far = [(0.0, 0.0), (0.0, 144.0)];
    draw(&mut e, Tool::Terminal, &far);
    draw(&mut e, Tool::Line, &far);
    e.rename_terminal(1, "X");
    e.set_part("t9000");
    let names: Vec<&str> = e.terminals().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        [ours[0].name.as_str(), "X"],
        "o que se escreveu fica"
    );
    assert_eq!(e.terminals()[1].y, 144);
    let made = e.symbol().expect("símbolo");
    assert_eq!(made.like, "t9000");
    assert_eq!(
        (made.terminals[0].x, made.terminals[0].y),
        (ours[0].x, ours[0].y)
    );

    // Se não são tantos, vêm os dela; e sem peça volta a ser só um desenho.
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (24.0, 0.0)]);
    e.set_part("");
    draw(&mut e, Tool::Terminal, &[(48.0, 0.0)]);
    assert_eq!(e.terminals().len(), 3);
    e.set_part("t9000");
    assert_eq!(e.terminals(), ours);
}

#[test]
fn copiar_colar_e_por_a_frente() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (24.0, 0.0)]);
    draw(&mut e, Tool::Line, &[(0.0, 24.0), (24.0, 24.0)]);
    e.set_tool(Tool::Select);
    e.tap((8.0, 0.0), MOUSE);
    let kept = e.copy();
    assert!(e.paste(&kept));
    assert_eq!(shapes(&e)[2], line((8.0, 8.0), (32.0, 8.0)));
    assert!(e.duplicate());
    assert_eq!(shapes(&e)[3], line((16.0, 16.0), (40.0, 16.0)));
    e.delete().expect("apaga a cópia");
    assert_eq!(shapes(&e).len(), 3);
    // Noutro símbolo fica no mesmo sítio.
    let mut other = blank("");
    assert!(other.paste(&kept));
    assert_eq!(shapes(&other), [line((0.0, 0.0), (24.0, 0.0))]);

    e.tap((8.0, 0.0), MOUSE);
    e.restack(true);
    assert_eq!(shapes(&e)[2], line((0.0, 0.0), (24.0, 0.0)));
    assert!(e.chosen().contains(&Pick::Shape(2)));
    e.restack(false);
    assert_eq!(shapes(&e)[0], line((0.0, 0.0), (24.0, 0.0)));
}

#[test]
fn setas_seguidas_sao_um_passo() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (24.0, 0.0)]);
    e.set_tool(Tool::Select);
    e.tap((8.0, 0.0), MOUSE);
    e.nudge(0, 1, false);
    e.nudge(0, 1, false);
    e.nudge(1, 0, true);
    assert_eq!(shapes(&e), [line((24.0, 16.0), (48.0, 16.0))]);
    e.undo();
    assert_eq!(shapes(&e), [line((0.0, 0.0), (24.0, 0.0))]);
    assert!(e.is_modified());
    e.undo();
    assert!(!e.is_modified() && e.can_redo());
}

#[test]
fn em_repouso_e_acionado() {
    let mut e = blank("t9000");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 24.0)]);
    e.show_active(true);
    assert!(!e.is_editable() && !e.has_active());
    assert_eq!(e.tap((0.0, 8.0), MOUSE), Done::Nothing);
    e.start_active(true);
    assert!(e.is_editable());
    draw(&mut e, Tool::Line, &[(24.0, 0.0), (24.0, 24.0)]);
    assert_eq!(shapes(&e).len(), 2);
    e.show_active(false);
    assert_eq!(shapes(&e).len(), 1);
    // O outro vê-se por trás, e as linhas encostam-se a ele.
    let ghosts = |e: &SymbolEditor| {
        let layers = e.picture(&View::default()).layers;
        layers.iter().filter(|l| l.stroke == Ink::Ghost).count()
    };
    assert_eq!(ghosts(&e), 1);
    e.ghost = false;
    assert_eq!(ghosts(&e), 0);
    let symbol = e.symbol().expect("pronto");
    assert!(!symbol.active.is_empty() && symbol.active != symbol.drawing);
    // Desfazer volta ao desenho em que se mexeu.
    e.undo();
    assert!(e.shows_active());
    e.remove_active();
    assert!(e.symbol().expect("pronto").active.is_empty());
}

#[test]
fn acionado_igual_ou_vazio_nao_se_guarda() {
    let mut e = blank("");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 24.0)]);
    e.show_active(true);
    e.start_active(true);
    assert!(e.symbol().expect("igual").active.is_empty());
    e.select_all();
    e.delete().expect("apaga");
    assert!(e.symbol().expect("vazio").active.is_empty());
    e.show_active(false);
    e.select_all();
    e.delete().expect("apaga");
    assert!(e.symbol().is_err());
}

#[test]
fn os_nossos_simbolos_abrem_e_guardam_se_iguais() {
    for def in bases() {
        let Some(symbol) = Symbol::from_ours(def, AppLanguage::Pt) else {
            continue;
        };
        let name = symbol.name.clone();
        let e = SymbolEditor::open(symbol).expect("abre");
        let out = e.symbol().expect("guarda");
        let again = SymbolEditor::open(out.clone()).expect("reabre");
        assert!(same_drawing(&e.now.idle, &again.now.idle), "{name}");
        match (&e.now.active, &again.now.active) {
            (Some(a), Some(b)) => assert!(same_drawing(a, b), "{name} acionado"),
            (a, b) => assert_eq!(a.is_some(), b.is_some(), "{name}"),
        }
        assert_eq!(e.terminals(), again.terminals(), "{name}");
        // Guardar outra vez não muda nada.
        assert_eq!(
            out.drawing,
            again.symbol().expect("guarda").drawing,
            "{name}"
        );
    }
}

#[test]
fn mudar_tudo_de_sitio_nao_tira_a_peca_do_lugar() {
    let ours = base("t9000").expect("a bobina");
    let symbol = Symbol::from_ours(ours, AppLanguage::Pt).expect("tem desenho");
    let mut e = SymbolEditor::open(symbol.clone()).expect("abre");
    e.select_all();
    e.nudge(3, -2, true);
    assert_ne!(e.terminals(), symbol.terminals);
    let out = e.symbol().expect("guarda");
    assert_eq!(out.terminals, symbol.terminals);

    // Um símbolo novo segura-se pelo primeiro borne.
    let mut e = blank("");
    draw(&mut e, Tool::Terminal, &[(96.0, 48.0), (96.0, 144.0)]);
    draw(&mut e, Tool::Line, &[(96.0, 48.0), (96.0, 144.0)]);
    let out = e.symbol().expect("guarda");
    assert_eq!((out.terminals[0].x, out.terminals[0].y), (0, 0));
    assert_eq!((out.terminals[1].x, out.terminals[1].y), (0, 96));

    // Sem bornes, fica junto da origem se foi desenhado longe dela.
    let mut e = blank("");
    draw(&mut e, Tool::Rect, &[(200.0, 104.0), (248.0, 152.0)]);
    let out = e.symbol().expect("guarda");
    let again = SymbolEditor::open(out).expect("abre");
    assert_eq!(again.shown()[0].area(), (8.0, 8.0, 56.0, 56.0));
}

#[test]
fn a_tela_mostra_o_desenho_as_pegas_e_os_bornes() {
    let mut e = blank("");
    draw(&mut e, Tool::Terminal, &[(0.0, 0.0)]);
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 24.0)]);
    draw(&mut e, Tool::Line, &[(24.0, 0.0), (24.0, 24.0)]);
    e.set_tool(Tool::Select);
    e.select_none();
    let view = View {
        zoom: 2.0,
        pan_x: 10.0,
        pan_y: 20.0,
    };
    let picture = e.picture(&view);
    // Linhas com o mesmo traço são um caminho só.
    assert_eq!(picture.layers.len(), 1);
    assert!(picture.layers[0]
        .path
        .starts_with("M10.00 20.00 L10.00 68.00"));
    assert_eq!(picture.marks.len(), 1);
    assert_eq!(picture.marks[0].at, (10.0, 20.0));
    e.tap((24.0, 10.0), MOUSE);
    let picture = e.picture(&view);
    assert_eq!(picture.layers[0].stroke, Ink::Halo);
    assert_eq!(
        picture.handles,
        [((58.0, 20.0), true), ((58.0, 68.0), true)]
    );

    let [fine, modules] = grid(&view, (100.0, 100.0), 8);
    // Os módulos não se repetem nas finas.
    assert!(modules.contains("M10.5 0") && !fine.contains("M10.5 0"));
    assert!(fine.contains("M26.5 0"));
    let far = View { zoom: 0.2, ..view };
    assert!(grid(&far, (100.0, 100.0), 8)[0].is_empty());
}

#[test]
fn os_textos_do_catalogo_grande_copiam_se_do_mesmo_tamanho() {
    let all = crate::symbols::canonical::global_dictionary().expect("as bibliotecas");
    let element = all.get_by_slug("three-pole_source").expect("existe");
    let copy = Symbol::from_extra(element, AppLanguage::Pt).expect("copia");
    let parsed =
        crate::symbols::svg_symbol::get_parsed_svg(element.file('0').expect("tem")).expect("lê");
    let size = |shapes: &[SvgShape]| {
        let sizes = shapes.iter().filter_map(|s| match s {
            SvgShape::Text { size, .. } => Some(*size),
            _ => None,
        });
        sizes.fold(0.0, f32::max)
    };
    let on_sheet = size(&parsed.shapes) * parsed.scale_factor() * UNIT as f32;
    let e = SymbolEditor::open(copy).expect("abre");
    assert!(on_sheet > 0.0);
    assert!(close(size(&shapes(&e)), on_sheet), "{on_sheet}");
}

#[test]
fn os_bornes_postos_no_editor_servem_para_a_peca() {
    // Um quadrado sem pontas soltas, com os bornes no meio dos lados.
    let mut e = blank("");
    draw(&mut e, Tool::Rect, &[(-24.0, 0.0), (24.0, 96.0)]);
    draw(&mut e, Tool::Terminal, &[(0.0, 0.0), (0.0, 96.0)]);
    let coil = e.symbol().expect("pronto").as_part("t9000").expect("serve");
    let ours = base("t9000").map(terminals_of).expect("a bobina");
    assert_eq!(coil.terminals, ours);
    let e = SymbolEditor::open(coil).expect("abre");
    assert_eq!(e.shown().len(), 1, "sem linhas a mais");
}

#[test]
fn mede_o_que_se_desenha_e_o_que_esta_escolhido() {
    let mut e = blank("");
    e.set_tool(Tool::Rect);
    assert_eq!(e.measure(), None);
    e.hover(Some((9.0, 15.0)), MOUSE);
    assert_eq!(e.measure(), Some(Measure::At((8.0, 16.0))));
    e.tap((8.0, 16.0), MOUSE);
    e.hover(Some((40.0, 32.0)), MOUSE);
    assert_eq!(e.measure(), Some(Measure::Size((32.0, 16.0))));
    e.tap((40.0, 32.0), MOUSE);
    e.hover(None, MOUSE);
    assert_eq!(e.measure(), Some(Measure::Size((32.0, 16.0))));
    assert_eq!(e.look().kind, Some(Kind::Rect));
}

#[test]
fn um_simbolo_por_salvar_recupera_se() {
    let mut e = blank("t9000");
    draw(&mut e, Tool::Line, &[(0.0, 0.0), (0.0, 24.0)]);
    let kept = Unsaved {
        library: "NEMA".into(),
        id: String::new(),
        symbol: e.draft(),
    };
    let read = Unsaved::read(&kept.write()).expect("lê-se");
    assert_eq!(read, kept);
    let mut again = SymbolEditor::recover(read.symbol).expect("abre");
    assert!(again.is_modified(), "continua por salvar");
    assert_eq!(shapes(&again), shapes(&e));
    again.mark_saved();
    assert!(!again.is_modified());
    assert_eq!(Unsaved::read("isto não é um símbolo"), None);
}
