//! Atuadores com a eletroválvula embutida (`10500` a `10509`), no estilo dos cilindros de ar: o
//! corpo, o êmbolo, a haste e a mola de `cilindro.rs`, os solenoides por cima, com os bornes `Y1±`
//! e `Y2±`, e as vias de ar da válvula embutida por baixo (alimentação `1` e escapes `3` e `5`),
//! como nas válvulas: o atuador só se move com ar na via 1.
//!
//! O desenho segue a posição que a simulação calcula (`actuator_pos_permille`): a haste, o carro, as
//! maxilas, o ponteiro do atuador rotativo e a marca do motor. Cada posição é uma chave
//! `ATUADOR:<tipo>:<posição>:<sentido>`, gerada a pedido e guardada como as outras. A ventosa
//! `10507` e o motor `10509` são desenhos SVG em `Docs/Estilo-Valvulas-SVG`, com os mesmos bornes.
//!
//! O atuador linear elétrico `10550` não tem ar: um motor roda o fuso e a porca leva a haste. Tem o
//! corpo, a haste e o curso dos cilindros, e o sentido da chave é o do comando (`AV` ou `RET`).

use crate::model::ItemSimState;
use crate::pneu::hidraulica::Desenho;
use crate::symbols::SymbolPin;

const PREFIXO: &str = "ATUADOR:";

/// Atuadores desenhados aqui.
pub fn e_atuador(tipo: i32) -> bool {
    matches!(tipo, 10500..=10506 | 10508 | 10509 | 10550)
}

/// Quantos bornes elétricos (`Y1±`, e `Y2±` com dois solenoides) tem um atuador com eletroválvula
/// embutida. Vêm primeiro na lista dos bornes; as vias de ar vêm a seguir.
pub fn bornes_eletricos(tipo: i32) -> Option<usize> {
    match tipo {
        10500 | 10501 | 10506 | 10507 => Some(2),
        10502..=10505 | 10508 | 10509 => Some(4),
        _ => None,
    }
}

/// Vias de ar da válvula embutida, pela ordem dos bornes, com a posição em unidades da folha. A
/// primeira é sempre a alimentação `1`; as outras são escapes. A ventosa alimenta o ejetor pela
/// via 1 e solta o ar pelo escape 3.
pub fn vias(tipo: i32) -> &'static [(&'static str, i32, i32)] {
    match tipo {
        10500 | 10501 => &[("1", 3, 9), ("3", 6, 9)],
        10502..=10505 => &[("1", 6, 9), ("3", 9, 9), ("5", 3, 9)],
        10506 => &[("1", 3, 9), ("3", 6, 9), ("5", 0, 9)],
        10507 => &[("1", 3, 9), ("3", 18, 9)],
        10508 | 10509 => &[("1", 9, 9), ("3", 12, 9), ("5", 6, 9)],
        _ => &[],
    }
}

/// Linha dos bornes elétricos, em unidades acima da âncora: o carro do cilindro sem haste corre
/// por cima do corpo, e os solenoides sobem mais.
fn topo(tipo: i32) -> i32 {
    if tipo == 10503 {
        -9
    } else {
        -6
    }
}

/// Bornes elétricos `(nome, x)` em unidades, na linha de [`topo`].
fn eletricos(tipo: i32) -> &'static [(&'static str, i32)] {
    match (tipo, bornes_eletricos(tipo)) {
        (10507, _) => &[("Y1+", 6), ("Y1-", 12)],
        (_, Some(2)) => &[("Y1+", 0), ("Y1-", 6)],
        (_, Some(_)) => &[("Y1+", 0), ("Y1-", 6), ("Y2+", 12), ("Y2-", 18)],
        _ => &[],
    }
}

/// Bornes da peça: os elétricos por cima e as vias de ar por baixo, com o nome escrito pela folha
/// à esquerda de cada um.
pub fn pinos(tipo: i32) -> Vec<SymbolPin> {
    let y = topo(tipo);
    let eletricos = eletricos(tipo).iter().map(|&(nome, x)| ((nome, x, y), 4));
    let vias = vias(tipo).iter().map(|&via| (via, 2));
    eletricos
        .chain(vias)
        .enumerate()
        .map(|(index, ((nome, x, y), recuo))| SymbolPin {
            index,
            default_label: nome,
            conn_pos: (x, y),
            label_pos: (x - recuo, y),
        })
        .collect()
}

/// Repouso e ativo, para a paleta e para quem não tem estado de simulação.
pub fn chaves_fixas(tipo: i32) -> Option<(&'static str, &'static str)> {
    Some(match tipo {
        10500 => ("ATUADOR:10500:0:0", "ATUADOR:10500:1000:0"),
        // Avança por mola: em repouso está avançado.
        10501 => ("ATUADOR:10501:1000:0", "ATUADOR:10501:0:0"),
        10502 => ("ATUADOR:10502:0:0", "ATUADOR:10502:1000:0"),
        10503 => ("ATUADOR:10503:0:0", "ATUADOR:10503:1000:0"),
        10504 => ("ATUADOR:10504:0:0", "ATUADOR:10504:1000:0"),
        10505 => ("ATUADOR:10505:0:0", "ATUADOR:10505:1000:0"),
        10506 => ("ATUADOR:10506:0:0", "ATUADOR:10506:1000:0"),
        10508 => ("ATUADOR:10508:0:0", "ATUADOR:10508:1000:0"),
        10509 => ("ATUADOR:10509:0:0", "ATUADOR:10509:250:1"),
        10550 => ("ATUADOR:10550:0:0", "ATUADOR:10550:1000:1"),
        _ => return None,
    })
}

/// Chave do desenho de um atuador no estado da simulação; fora dela, a de repouso.
pub fn chave(tipo: i32, simulando: bool, st: &ItemSimState) -> Option<String> {
    if !e_atuador(tipo) {
        return None;
    }
    if !simulando {
        return chaves_fixas(tipo).map(|(repouso, _)| repouso.to_string());
    }
    // O motor inclui os quartos de volta e fecha o círculo na mesma chave de 0°.
    let curso = st.actuator_pos_permille.clamp(0, 1000);
    let (pos, sentido) = match tipo {
        10509 => (((curso + 5) / 10 * 10) % 1000, st.motor_dir),
        10550 => (curso / 20 * 20, st.valve_spool),
        _ => (curso / 20 * 20, 0),
    };
    Some(format!("{PREFIXO}{tipo}:{pos}:{sentido}"))
}

/// SVG de uma chave `ATUADOR:...`.
pub fn svg_da_chave(chave: &str) -> Option<String> {
    let mut partes = chave.strip_prefix(PREFIXO)?.split(':');
    let tipo: i32 = partes.next()?.parse().ok()?;
    let pos: i32 = partes.next()?.parse().ok()?;
    let sentido: i32 = partes.next()?.parse().ok()?;
    let pos = f64::from(pos.clamp(0, 1000)) / 1000.0;
    if tipo == 10509 {
        return crate::pneu::motores::motor_reversivel(pos, sentido);
    }
    if tipo == 10550 {
        return Some(linear_eletrico(pos, sentido));
    }
    svg(tipo, pos)
}

/// Contorno de um retângulo, sem enchimento (deixa ver as paredes que a haste atravessa).
fn contorno(d: &mut Desenho, x: f64, y: f64, w: f64, h: f64) {
    d.linha(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)]);
}

/// Solenoide entre os bornes `x0` (+) e `x0 + 48` (−), na linha `t` (px), ligado pelo tracejado
/// até `ate` (o topo do corpo).
fn solenoide(d: &mut Desenho, x0: f64, t: f64, ate: Option<f64>) {
    d.abre("Solenoid");
    contorno(d, x0 + 16.0, t + 8.0, 16.0, 16.0);
    d.linha(&[(x0 + 16.0, t + 24.0), (x0 + 32.0, t + 8.0)])
        .linha(&[(x0, t), (x0, t + 16.0), (x0 + 16.0, t + 16.0)])
        .linha(&[(x0 + 32.0, t + 16.0), (x0 + 48.0, t + 16.0), (x0 + 48.0, t)]);
    if let Some(y) = ate {
        d.tracejada(&[(x0 + 24.0, t + 24.0), (x0 + 24.0, y)]);
    }
    d.encerra();
}

/// Vias de ar, do fundo do corpo (`de`, em px) até aos bornes: a alimentação a direito e os escapes
/// com o triângulo das válvulas, sobre o borne.
fn vias_de_ar(d: &mut Desenho, tipo: i32, de: f64) {
    d.abre("Ports");
    for (i, &(_, x, y)) in vias(tipo).iter().enumerate() {
        let (x, y) = (f64::from(x) * 8.0, f64::from(y) * 8.0);
        if i == 0 {
            d.linha(&[(x, de), (x, y)]);
        } else {
            d.linha(&[(x, de), (x, y - 12.0)]);
            super::pecas_valvula::escape(d, x, y - 12.0);
        }
    }
    d.encerra();
}

/// Bornes, pela ordem da peça.
fn bornes(d: &mut Desenho, tipo: i32) {
    for p in pinos(tipo) {
        let (x, y) = p.conn_pos;
        d.borne_px(p.default_label, f64::from(x) * 8.0, f64::from(y) * 8.0);
    }
}

/// Cilindro com o êmbolo em `p` (proposta A da revisão): corpo, mola, haste e êmbolo, por esta
/// ordem, para a haste e o êmbolo ficarem à frente da mola.
pub(super) fn cilindro(d: &mut Desenho, tipo: i32, p: f64) {
    d.abre("Casing");
    contorno(d, -4.0, -16.0, 152.0, 64.0);
    contorno(d, 4.0, -8.0, 136.0, 48.0);
    d.encerra();
    match tipo {
        10500 => mola(d, p + 16.0, 140.0),
        10501 => mola(d, 4.0, p),
        _ => {}
    }
    if tipo == 10503 {
        // Sem haste: o carro corre numa guia por cima do corpo, preso ao êmbolo.
        d.abre("Carriage")
            .caixa_fundo(8.0, -19.0, 128.0, 3.0)
            .caixa_fundo(p + 4.0, -22.0, 8.0, 14.0)
            .caixa_fundo(p - 8.0, -29.0, 32.0, 12.0);
        d.encerra();
    } else {
        d.abre("Rod")
            .caixa_fundo(p + 16.0, 8.0, 112.0, 16.0)
            .caixa_fundo(p + 128.0, 0.0, 16.0, 32.0);
        if tipo == 10505 {
            d.caixa_fundo(p - 120.0, 8.0, 120.0, 16.0)
                .caixa_fundo(p - 136.0, 0.0, 16.0, 32.0);
        }
        d.encerra();
    }
    d.abre("Piston").caixa_fundo(p, -8.0, 16.0, 48.0);
    if tipo == 10504 {
        // Faixa magnética isolada, para os sensores reed.
        d.caixa_cheia(p + 5.0, -4.0, 6.0, 40.0);
    } else {
        d.caixa_cheia(p + 7.0, -8.0, 2.0, 48.0);
    }
    d.encerra();
}

/// Mola entre `de` e `ate`, com o passo ajustado ao comprimento (2 a 6 espiras).
fn mola(d: &mut Desenho, de: f64, ate: f64) {
    let comprimento = ate - de;
    let espiras = (comprimento / 13.0).round().clamp(2.0, 6.0) as usize;
    let mut pontos = vec![(de, 16.0), (de + 2.0, 16.0)];
    for i in 0..espiras * 2 {
        let x = de + 2.0 + (i as f64 + 0.5) * (comprimento - 4.0) / (espiras * 2) as f64;
        pontos.push((x, if i % 2 == 1 { 34.0 } else { -2.0 }));
    }
    pontos.extend([(ate - 2.0, 16.0), (ate, 16.0)]);
    d.abre("Spring").linha(&pontos);
    d.encerra();
}

/// Bornes do atuador linear elétrico `(nome, x)` em unidades, na linha [`Y_LINEAR`].
pub const BORNES_LINEAR: [(&str, i32); 3] = [("AV", 0), ("RET", 6), ("COM", 12)];
/// Linha dos bornes do atuador linear elétrico, em unidades abaixo da âncora.
pub const Y_LINEAR: i32 = 12;

/// Atuador linear elétrico (proposta A): o motor roda o fuso e a porca empurra ou puxa a haste oca,
/// que deixa o fuso à vista atrás dela. Na caixa de comando, por baixo, há um triângulo por sentido,
/// cheio quando esse comando está ativo, e a barra do comum.
fn linear_eletrico(pos: f64, comando: i32) -> String {
    let mut d = Desenho::fino();
    let (p, eixo) = (28.0 + 80.0 * pos, 32.0);
    d.abre("Casing");
    contorno(&mut d, -4.0, 0.0, 152.0, 64.0);
    contorno(&mut d, 4.0, 8.0, 136.0, 48.0);
    d.encerra();

    d.abre("Motor")
        .circulo(-44.0, eixo, 24.0)
        .letra_motor(-44.0, eixo)
        .linha(&[(-20.0, eixo - 3.0), (-4.0, eixo - 3.0)])
        .linha(&[(-20.0, eixo + 3.0), (-4.0, eixo + 3.0)])
        .linha(&[(-44.0, eixo + 24.0), (-44.0, 75.0), (-16.0, 75.0)]);
    d.encerra();

    // O fuso não sai do sítio: acaba na porca, e o resto fica dentro da haste.
    d.abre("Screw")
        .linha(&[(4.0, eixo - 5.0), (p, eixo - 5.0)])
        .linha(&[(4.0, eixo + 5.0), (p, eixo + 5.0)]);
    for i in 0..18 {
        let x = 10.0 + 7.0 * f64::from(i);
        if x + 2.2 < p {
            d.linha(&[(x - 2.2, eixo + 5.0), (x + 2.2, eixo - 5.0)]);
        }
    }
    d.encerra();

    d.abre("Rod")
        .caixa_fundo(p + 20.0, eixo - 8.0, 108.0, 16.0)
        .caixa_fundo(p + 128.0, eixo - 16.0, 16.0, 32.0);
    d.encerra();
    d.abre("Nut")
        .caixa_fundo(p, eixo - 18.0, 20.0, 36.0)
        .caixa_cheia(p + 4.0, eixo - 13.0, 12.0, 5.0)
        .caixa_cheia(p + 4.0, eixo + 8.0, 12.0, 5.0);
    d.encerra();

    d.abre("Drive");
    contorno(&mut d, -16.0, 64.0, 128.0, 22.0);
    for (base, bico, ativo) in [(-5.0, 5.0, comando > 0), (53.0, 43.0, comando < 0)] {
        let seta = [(base, 69.5), (bico, 75.0), (base, 80.5)];
        if ativo {
            d.triangulo(seta);
        } else {
            d.triangulo_vazio(seta);
        }
    }
    d.linha(&[(89.0, 75.0), (103.0, 75.0)])
        .linha(&[(96.0, 75.0), (96.0, 86.0)]);
    d.encerra();

    for (nome, x) in BORNES_LINEAR {
        let (x, y) = (f64::from(x) * 8.0, f64::from(Y_LINEAR) * 8.0);
        d.linha(&[(x, 86.0), (x, y)]).borne_px(nome, x, y);
    }
    d.fecha().0
}

/// Seta em arco à volta de `c`, de `de` a `ate` graus, com a ponta cheia em `ate`.
fn seta_arco(d: &mut Desenho, c: (f64, f64), r: f64, de: f64, ate: f64, ponta: f64) {
    let sinal = (ate - de).signum();
    let fim = ate - sinal * (ponta * 0.84 / r).to_degrees();
    let passos = ((fim - de).abs() / 6.0).ceil().max(2.0) as usize;
    let ponto = |a: f64| {
        let a = a.to_radians();
        (c.0 + r * a.cos(), c.1 + r * a.sin())
    };
    let pontos: Vec<(f64, f64)> = (0..=passos)
        .map(|i| ponto(de + (fim - de) * i as f64 / passos as f64))
        .collect();
    d.linha(&pontos);
    let bico = ponto(ate);
    let giro = (ate + sinal * 90.0 - sinal * (ponta * 0.5 / r).to_degrees()).to_radians();
    let roda = |x: f64, y: f64| {
        (
            bico.0 + x * giro.cos() - y * giro.sin(),
            bico.1 + x * giro.sin() + y * giro.cos(),
        )
    };
    d.triangulo([
        roda(0.0, 0.0),
        roda(-ponta, 0.43 * ponta),
        roda(-ponta, -0.43 * ponta),
    ]);
}

fn svg(tipo: i32, pos: f64) -> Option<String> {
    let mut d = Desenho::fino();
    // O êmbolo anda 80 px, como nos cilindros de ar.
    let p = 28.0 + 80.0 * pos;
    let t = f64::from(topo(tipo)) * 8.0;
    // Solenoides primeiro: o carro do cilindro sem haste passa por cima do tracejado.
    if bornes_eletricos(tipo) == Some(4) {
        let ate = if tipo == 10508 {
            // Os dois comandos juntam-se por cima, até à seta da oscilação.
            d.tracejada(&[
                (24.0, t + 24.0),
                (24.0, t + 29.0),
                (120.0, t + 29.0),
                (120.0, t + 24.0),
            ])
            .tracejada(&[(72.0, t + 29.0), (72.0, -13.0)]);
            None
        } else {
            Some(-16.0)
        };
        solenoide(&mut d, 0.0, t, ate);
        solenoide(&mut d, 96.0, t, ate);
    } else {
        solenoide(&mut d, 0.0, t, Some(-16.0));
    }
    match tipo {
        10500..=10505 => cilindro(&mut d, tipo, p),
        10506 => {
            d.abre("Body");
            contorno(&mut d, -4.0, -16.0, 64.0, 64.0);
            contorno(&mut d, 4.0, -8.0, 48.0, 48.0);
            d.encerra();
            // Mordentes em L: abertos em repouso, a tocar-se ao meio quando a garra fecha.
            let folga = 12.0 * (1.0 - pos);
            d.abre("Jaws");
            for s in [-1.0, 1.0] {
                let y0 = 16.0 + s * folga;
                let pontos: Vec<(f64, f64)> = [
                    (0.0, 4.0),
                    (24.0, 4.0),
                    (24.0, 0.0),
                    (32.0, 0.0),
                    (32.0, 12.0),
                    (0.0, 12.0),
                    (0.0, 4.0),
                ]
                .iter()
                .map(|&(x, y)| (60.0 + x, y0 + s * y))
                .collect();
                d.linha(&pontos);
            }
            d.encerra();
        }
        10508 => {
            // Atuador rotativo de 180°: corpo semicircular e o ponteiro a rodar por cima.
            let (cx, cy) = (72.0, 24.0);
            let mut corpo: Vec<(f64, f64)> = (0..=30)
                .map(|i| {
                    let a = (180.0 + 6.0 * f64::from(i)).to_radians();
                    (cx + 29.0 * a.cos(), cy + 29.0 * a.sin())
                })
                .collect();
            corpo.extend([
                (cx + 29.0, cy + 6.0),
                (cx - 29.0, cy + 6.0),
                (cx - 29.0, cy),
            ]);
            d.abre("Body").linha(&corpo);
            d.linha(&[(cx + 29.0, cy - 3.0), (cx + 45.0, cy - 3.0)])
                .linha(&[(cx + 29.0, cy + 3.0), (cx + 45.0, cy + 3.0)]);
            d.encerra();
            d.abre("Oscillation");
            seta_arco(&mut d, (cx, cy), 37.0, 198.0, 350.0, 6.0);
            d.triangulo([
                (cx - 36.44, cy - 6.43),
                (cx - 37.42, cy - 12.87),
                (cx - 32.42, cy - 11.56),
            ]);
            d.encerra();
            d.abre("Pointer");
            let a = (180.0 + 180.0 * pos).to_radians();
            d.linha(&[(cx, cy), (cx + 23.0 * a.cos(), cy + 23.0 * a.sin())])
                .disco(cx, cy, 2.4);
            d.encerra();
        }
        _ => return None,
    }
    let fundo = if tipo == 10508 { 30.0 } else { 48.0 };
    vias_de_ar(&mut d, tipo, fundo);
    bornes(&mut d, tipo);
    Some(d.fecha().0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_desenho_segue_o_curso_da_simulacao() {
        let mut st = ItemSimState::default();
        assert_eq!(chave(10502, false, &st).unwrap(), "ATUADOR:10502:0:0");
        st.actuator_pos_permille = 517;
        assert_eq!(chave(10502, true, &st).unwrap(), "ATUADOR:10502:500:0");
        assert_ne!(
            svg_da_chave("ATUADOR:10502:0:0"),
            svg_da_chave("ATUADOR:10502:500:0")
        );
        // No atuador linear elétrico, o sentido é o do comando, mesmo já parado no fim do curso.
        st.valve_spool = 1;
        assert_eq!(chave(10550, true, &st).unwrap(), "ATUADOR:10550:500:1");
        st.motor_dir = -1;
        assert_eq!(chave(10509, true, &st).unwrap(), "ATUADOR:10509:520:-1");
        assert!(chave(10507, true, &st).is_none());
    }

    #[test]
    fn no_atuador_linear_so_o_triangulo_do_comando_ativo_fica_cheio() {
        use crate::svg_symbol::{parse_svg_content, SvgFill, SvgShape};
        for (sentido, esperado) in [(0, [false, false]), (1, [true, false]), (-1, [false, true])] {
            let svg = svg_da_chave(&format!("ATUADOR:10550:500:{sentido}")).unwrap();
            let formas = parse_svg_content(&svg).unwrap().shapes;
            let cheios: Vec<bool> = formas
                .iter()
                .filter_map(|s| match s {
                    SvgShape::Polygon { fill, .. } => Some(*fill == SvgFill::Solid),
                    _ => None,
                })
                .collect();
            assert_eq!(cheios, esperado, "{sentido}");
            // A ponteira está a meio do curso: 28 + 40 + 128 px.
            assert!(formas
                .iter()
                .any(|s| matches!(s, SvgShape::Rect { x, .. } if *x == 196.0)));
        }
    }

    #[test]
    fn os_bornes_do_desenho_sao_os_da_peca() {
        for tipo in [
            10500, 10501, 10502, 10503, 10504, 10505, 10506, 10508, 10509, 10550,
        ] {
            let sym = crate::symbols::find_symbol_ref(tipo).unwrap();
            let (repouso, ativo) = chaves_fixas(tipo).unwrap();
            for chave in [repouso, ativo] {
                let svg = svg_da_chave(chave).unwrap();
                let parsed = crate::svg_symbol::parse_svg_content(&svg).unwrap();
                let bornes: Vec<(f32, f32)> = parsed
                    .shapes
                    .iter()
                    .filter_map(|s| match s {
                        crate::svg_symbol::SvgShape::Circle {
                            cx,
                            cy,
                            is_terminal: true,
                            ..
                        } => Some((*cx / 8.0, *cy / 8.0)),
                        _ => None,
                    })
                    .collect();
                let pinos: Vec<(f32, f32)> = sym
                    .pins
                    .iter()
                    .map(|p| (p.conn_pos.0 as f32, p.conn_pos.1 as f32))
                    .collect();
                assert_eq!(bornes, pinos, "{chave}");
            }
        }
    }
}
