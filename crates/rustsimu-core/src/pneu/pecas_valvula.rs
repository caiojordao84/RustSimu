//! Partes das válvulas direcionais, com as medidas de `Docs/Estilo-Valvulas-SVG`: setas, vias
//! fechadas, escapes e acionamentos. Uma parte desenha-se uma vez e serve todas as válvulas de ar
//! e de óleo.

use crate::pneu::hidraulica::Desenho;
use crate::pneu::valvula::{Manual, Mecanico, Meio};

/// Meia altura do veio dos comandos.
const VEIO: f64 = 2.0;

/// Sítio de um acionamento: aresta onde encosta, altura do eixo e sentido para fora
/// (`-1` à esquerda da válvula, `1` à direita).
#[derive(Clone, Copy)]
pub(super) struct Sitio {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

impl Sitio {
    /// Ponto a `dx` da aresta, para fora, e `dy` do eixo.
    fn p(self, dx: f64, dy: f64) -> (f64, f64) {
        (self.x + self.s * dx, self.y + dy)
    }

    fn caixa(self, d: &mut Desenho, de: f64, ate: f64, meia_altura: f64) {
        let (a, b) = (self.p(de, 0.0).0, self.p(ate, 0.0).0);
        d.caixa(
            a.min(b),
            self.y - meia_altura,
            (b - a).abs(),
            2.0 * meia_altura,
        );
    }

    /// Veio: duas linhas da aresta até `ate`, sem fecho.
    fn veio(self, d: &mut Desenho, ate_cima: f64, ate_baixo: f64) {
        d.linha(&[self.p(0.0, -VEIO), self.p(ate_cima, -VEIO)])
            .linha(&[self.p(0.0, VEIO), self.p(ate_baixo, VEIO)]);
    }

    /// Triângulo de pressão a apontar para a válvula: vazio no ar, cheio no óleo (ISO 1219).
    fn pressao(self, d: &mut Desenho, meio: Meio, ponta: f64, base: f64, meia_altura: f64) {
        let t = [
            self.p(ponta, 0.0),
            self.p(base, -meia_altura),
            self.p(base, meia_altura),
        ];
        match meio {
            Meio::Ar => d.triangulo_vazio(t),
            Meio::Oleo => d.triangulo(t),
        };
    }

    fn linha(self, d: &mut Desenho, pontos: &[(f64, f64)]) {
        let p: Vec<_> = pontos.iter().map(|&(x, y)| self.p(x, y)).collect();
        d.linha(&p);
    }

    /// Meia circunferência virada para fora, com o centro a `x` da aresta.
    fn arco(self, d: &mut Desenho, x: f64, r: f64) {
        let p: Vec<_> = (0..=12)
            .map(|i| {
                let a = std::f64::consts::PI * (f64::from(i) / 12.0 - 0.5);
                self.p(x + r * a.cos(), r * a.sin())
            })
            .collect();
        d.linha(&p);
    }

    fn circulo(self, d: &mut Desenho, x: f64, y: f64, r: f64) {
        let (cx, cy) = self.p(x, y);
        d.circulo(cx, cy, r);
    }

    fn ponto(self, d: &mut Desenho, x: f64, y: f64) {
        let (cx, cy) = self.p(x, y);
        d.disco(cx, cy, 1.0);
    }
}

// --- Dentro das casas -----------------------------------------------------------------------

/// Folga entre a ponta de uma passagem e a aresta da casa.
const FOLGA: f64 = 4.0;

/// Passagem de `de` para `para` (os dois na aresta da casa), com a ponta no destino.
pub(super) fn seta(d: &mut Desenho, de: (f64, f64), para: (f64, f64)) {
    let (dx, dy) = (para.0 - de.0, para.1 - de.1);
    let n = dx.hypot(dy).max(1e-6);
    let (ux, uy) = (dx / n, dy / n);
    // As inclinadas afastam-se mais da aresta, para não tocarem no canto.
    let folga = FOLGA + 6.35 * ux.abs();
    let inicio = (de.0 + ux * folga, de.1 + uy * folga);
    seta_ate(d, inicio, (para.0 - ux * folga, para.1 - uy * folga));
}

/// Linha com ponta cheia em `ponta`.
fn seta_ate(d: &mut Desenho, de: (f64, f64), ponta: (f64, f64)) {
    let (dx, dy) = (ponta.0 - de.0, ponta.1 - de.1);
    let n = dx.hypot(dy).max(1e-6);
    let (ux, uy) = (dx / n, dy / n);
    let base = (ponta.0 - ux * 12.0, ponta.1 - uy * 12.0);
    d.linha(&[de, base]).triangulo([
        ponta,
        (base.0 - uy * 4.0, base.1 + ux * 4.0),
        (base.0 + uy * 4.0, base.1 - ux * 4.0),
    ]);
}

/// Duas vias do mesmo lado ligadas em U, a meia altura da casa (`meio`).
pub(super) fn ligacao_u(d: &mut Desenho, de: (f64, f64), para: (f64, f64), meio: f64) {
    let sentido = (meio - de.1).signum();
    let inicio = (de.0, de.1 + sentido * FOLGA);
    let ponta = (para.0, para.1 + sentido * FOLGA);
    d.linha(&[inicio, (de.0, meio), (para.0, meio)]);
    seta_ate(d, (para.0, meio), ponta);
}

/// Via fechada; `para_dentro` é `1` numa via de cima e `-1` numa de baixo.
pub(super) fn tampao(d: &mut Desenho, x: f64, y: f64, para_dentro: f64) {
    let fim = y + 8.0 * para_dentro;
    d.linha(&[(x, y), (x, fim)])
        .linha(&[(x - 4.0, fim), (x + 4.0, fim)]);
}

/// Triângulo de escape de ar, com a base em `y`.
pub(super) fn escape(d: &mut Desenho, x: f64, y: f64) {
    d.triangulo_vazio([(x - 4.0, y), (x + 4.0, y), (x, y + 8.0)]);
}

// --- Acionamentos ---------------------------------------------------------------------------
// Cada função devolve até onde vai o desenho, a contar da aresta.

/// Pontos da mola: distância à aresta, com os dentes inclinados da mola do cilindro.
const MOLA: [f64; 7] = [0.0, 3.36, 5.12, 8.64, 10.4, 13.92, 16.0];

pub(super) fn mola(d: &mut Desenho, l: Sitio) -> f64 {
    d.abre("Spring");
    let p: Vec<_> = MOLA
        .iter()
        .enumerate()
        .map(|(i, &x)| (x, if i % 2 == 0 { -6.0 } else { 6.0 }))
        .collect();
    l.linha(d, &p);
    d.encerra();
    16.0
}

pub(super) fn mola_pneumatica(d: &mut Desenho, l: Sitio, meio: Meio) -> f64 {
    d.abre("Air_Spring");
    l.caixa(d, 0.0, 24.0, 8.0);
    // Os dentes junto à válvula e o triângulo, de fora, a apontar para ela.
    let dentes = [2.0, 4.31, 5.52, 7.94, 9.15, 11.57, 13.0];
    let p: Vec<_> = dentes
        .iter()
        .enumerate()
        .map(|(i, &x)| (x, if i % 2 == 0 { -5.0 } else { 5.0 }))
        .collect();
    l.linha(d, &p);
    l.pressao(d, meio, 15.0, 22.0, 4.0);
    d.encerra();
    24.0
}

pub(super) fn solenoide(d: &mut Desenho, l: Sitio) -> f64 {
    d.abre("Solenoid");
    l.caixa(d, 0.0, 16.0, 8.0);
    l.linha(d, &[(0.0, -8.0), (16.0, 8.0)]);
    d.encerra();
    16.0
}

pub(super) fn piloto(d: &mut Desenho, l: Sitio, meio: Meio) -> f64 {
    d.abre("Pilot");
    l.caixa(d, 0.0, 12.0, 6.0);
    l.pressao(d, meio, 2.0, 10.0, 4.0);
    d.encerra();
    12.0
}

pub(super) fn solenoide_com_piloto(d: &mut Desenho, l: Sitio, meio: Meio) -> f64 {
    d.abre("Solenoid_Pilot");
    l.caixa(d, 0.0, 12.0, 8.0);
    l.pressao(d, meio, 2.0, 10.0, 4.0);
    l.caixa(d, 12.0, 28.0, 8.0);
    l.linha(d, &[(12.0, -8.0), (28.0, 8.0)]);
    d.encerra();
    28.0
}

/// Andar da servopilotagem, entre a válvula e o comando.
pub(super) fn servopiloto(d: &mut Desenho, l: Sitio, meio: Meio) -> f64 {
    d.abre("Servo_Pilot");
    l.caixa(d, 0.0, 12.0, 8.0);
    l.pressao(d, meio, 2.0, 10.0, 4.0);
    d.encerra();
    12.0
}

pub(super) fn manual(d: &mut Desenho, l: Sitio, m: Manual) -> f64 {
    d.abre(match m {
        Manual::Geral => "Manual",
        Manual::Botao => "Push_Button",
        Manual::Cogumelo => "Mushroom_Button",
        Manual::Alavanca => "Lever",
        Manual::AlavancaRetencao => "Lever_Detent",
        Manual::Pedal => "Pedal",
    });
    let fim = match m {
        Manual::Geral => {
            l.caixa(d, 0.0, 12.0, VEIO);
            l.linha(d, &[(12.0, -6.0), (12.0, 6.0)]);
            12.0
        }
        Manual::Botao => {
            l.caixa(d, 0.0, 10.0, VEIO);
            l.caixa(d, 10.0, 14.0, 6.0);
            14.0
        }
        Manual::Cogumelo => {
            l.caixa(d, 0.0, 9.0, VEIO);
            l.arco(d, 9.0, 7.0);
            l.linha(d, &[(9.0, -7.0), (9.0, 7.0)]);
            16.0
        }
        Manual::Alavanca | Manual::AlavancaRetencao => {
            l.veio(d, 10.75, 11.75);
            l.linha(d, &[(13.25, 8.0), (8.728, -10.09)]);
            l.circulo(d, 8.0, -13.0, 3.0);
            if m == Manual::AlavancaRetencao {
                let entalhes = [
                    (9.5, -7.0),
                    (8.0, -7.0),
                    (6.75, -4.5),
                    (5.5, -7.0),
                    (4.0, -7.0),
                    (2.75, -4.5),
                    (1.5, -7.0),
                    (0.0, -7.0),
                ];
                l.linha(d, &entalhes);
            }
            16.0
        }
        Manual::Pedal => {
            l.veio(d, 12.0, 11.0);
            l.linha(d, &[(14.0, -10.0), (9.0, 10.0), (13.0, 11.0)]);
            14.0
        }
    };
    d.encerra();
    fim
}

pub(super) fn mecanico(d: &mut Desenho, l: Sitio, m: Mecanico) -> f64 {
    d.abre(match m {
        Mecanico::Apalpador => "Plunger",
        Mecanico::Rolete => "Roller",
        Mecanico::RoleteEscamoteavel => "One_Way_Roller",
    });
    let fim = match m {
        Mecanico::Apalpador => {
            l.veio(d, 12.0, 12.0);
            l.arco(d, 12.0, VEIO);
            14.0
        }
        Mecanico::Rolete => {
            l.veio(d, 7.969, 7.969);
            l.circulo(d, 12.0, 0.0, 4.5);
            l.ponto(d, 12.0, 0.0);
            16.5
        }
        Mecanico::RoleteEscamoteavel => {
            l.veio(d, 5.5, 5.5);
            l.circulo(d, 7.0, 0.0, 2.5);
            l.linha(d, &[(7.7, -2.4), (11.134, -4.975)]);
            l.linha(d, &[(9.5, 0.0), (12.934, -2.575)]);
            l.circulo(d, 15.0, -6.0, 4.0);
            l.ponto(d, 15.0, -6.0);
            19.0
        }
    };
    d.encerra();
    fim
}

// --- Válvulas de bloqueio e de caudal -------------------------------------------------------
//
// Medidas de `Docs/Estilo-Valvulas-SVG/outras-valvulas-ar`.

/// Seta de regulação: linha de `de` até `ponta`, com a ponta cheia (6 px de comprimento).
pub(super) fn regulacao(d: &mut Desenho, de: (f64, f64), ponta: (f64, f64)) {
    seta_fina(d, de, ponta, 6.0, 2.4);
}

/// Linha de `de` até `ponta` com a ponta cheia, de `comprimento` e `meia` largura.
pub(super) fn seta_fina(
    d: &mut Desenho,
    de: (f64, f64),
    ponta: (f64, f64),
    comprimento: f64,
    meia: f64,
) {
    let (dx, dy) = (ponta.0 - de.0, ponta.1 - de.1);
    let n = dx.hypot(dy).max(1e-6);
    let (ux, uy) = (dx / n, dy / n);
    let base = (ponta.0 - ux * comprimento, ponta.1 - uy * comprimento);
    d.linha(&[de, base]).triangulo([
        ponta,
        (base.0 - uy * meia, base.1 + ux * meia),
        (base.0 + uy * meia, base.1 - ux * meia),
    ]);
}

/// Curva de Bézier quadrática, em segmentos.
fn bezier(d: &mut Desenho, a: (f64, f64), c: (f64, f64), b: (f64, f64)) {
    let p: Vec<_> = (0..=8)
        .map(|i| {
            let t = f64::from(i) / 8.0;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
            )
        })
        .collect();
    d.linha(&p);
}

/// Estrangulamento no tubo horizontal: dois arcos virados um para o outro, centrados em `x`.
pub(super) fn estrangulamento(d: &mut Desenho, x: f64, y: f64) {
    for s in [-1.0, 1.0] {
        bezier(
            d,
            (x + s * 5.0, y - 6.5),
            (x - s, y),
            (x + s * 5.0, y + 6.5),
        );
    }
}

/// Retângulo a traço-ponto (traço 11, espaço 2, ponto 1, espaço 2), o invólucro de um conjunto.
pub(super) fn involucro(d: &mut Desenho, x: f64, y: f64, w: f64, h: f64) {
    const PADRAO: [(f64, bool); 4] = [(11.0, true), (2.0, false), (1.0, true), (2.0, false)];
    let cantos = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)];
    let (mut fase, mut resta) = (0, PADRAO[0].0 - 1.5);
    for par in cantos.windows(2) {
        let ((x0, y0), (x1, y1)) = (par[0], par[1]);
        let lado = (x1 - x0).hypot(y1 - y0);
        let mut feito = 0.0;
        while feito < lado - 1e-9 {
            let passo = resta.min(lado - feito);
            if PADRAO[fase].1 {
                let a = feito / lado;
                let b = (feito + passo) / lado;
                d.linha(&[
                    (x0 + (x1 - x0) * a, y0 + (y1 - y0) * a),
                    (x0 + (x1 - x0) * b, y0 + (y1 - y0) * b),
                ]);
            }
            feito += passo;
            resta -= passo;
            if resta <= 1e-9 {
                fase = (fase + 1) % PADRAO.len();
                resta = PADRAO[fase].0;
            }
        }
    }
}

/// Sede em "V" com o vértice em `x_sede`, aberta para o lado `para` (`-1` à esquerda), e a esfera
/// de raio `r` encostada às duas abas, ou `afastada` px mais longe.
pub(super) fn retencao(d: &mut Desenho, x_sede: f64, y: f64, para: f64, r: f64, afastada: f64) {
    let aba = r + 2.0;
    d.linha(&[
        (x_sede + para * aba, y - aba),
        (x_sede, y),
        (x_sede + para * aba, y + aba),
    ]);
    d.circulo(
        x_sede + para * (r * std::f64::consts::SQRT_2 + afastada),
        y,
        r,
    );
}

/// Reguladora de caudal com retenção entre `x0` (entrada do caudal regulado) e `x0 + 72·sx`,
/// num tubo horizontal em `y`. Com `livre`, a esfera sai da sede (caudal de volta, sem
/// estrangulamento).
pub(super) fn reguladora_com_retencao(d: &mut Desenho, x0: f64, y: f64, sx: f64, livre: bool) {
    let p = |dx: f64, dy: f64| (x0 + sx * dx, y + dy);
    d.abre("Body");
    involucro(d, p(8.0, 0.0).0.min(p(64.0, 0.0).0), y - 14.0, 56.0, 40.0);
    d.encerra();
    d.abre("Throttle");
    d.linha(&[p(0.0, 0.0), p(72.0, 0.0)]);
    estrangulamento(d, p(36.0, 0.0).0, y);
    regulacao(d, p(23.0, 9.0), p(49.0, -9.0));
    d.encerra();
    d.abre("Check_Valve");
    let afastada = if livre { 6.0 } else { 0.0 };
    // O caudal regulado empurra a esfera contra a sede; o de volta afasta-a.
    let bola = 43.0 - 4.0 * std::f64::consts::SQRT_2 - afastada;
    d.linha(&[p(16.0, 0.0), p(16.0, 16.0), p(bola - 4.0, 16.0)])
        .linha(&[p(43.0, 16.0), p(56.0, 16.0), p(56.0, 0.0)]);
    retencao(d, p(43.0, 0.0).0, y + 16.0, -sx, 4.0, afastada);
    let (j1, j2) = (p(16.0, 0.0), p(56.0, 0.0));
    d.disco(j1.0, j1.1, 1.5).disco(j2.0, j2.1, 1.5);
    d.encerra();
}

/// Depósito de ar pequeno, o volume dos temporizadores: 40 × 16 px de cantos redondos, a começar
/// em `x` e a crescer para o lado `sx`.
pub(super) fn deposito(d: &mut Desenho, x: f64, y: f64, sx: f64) {
    d.abre("Reservoir");
    let (x0, x1) = if sx > 0.0 {
        (x, x + 40.0)
    } else {
        (x - 40.0, x)
    };
    let meia_volta = |d: &mut Desenho, cx: f64, lado: f64| {
        let p: Vec<_> = (0..=12)
            .map(|i| {
                let a = std::f64::consts::PI * (f64::from(i) / 12.0 - 0.5);
                (cx + lado * 8.0 * a.cos(), y + 8.0 * a.sin())
            })
            .collect();
        d.linha(&p);
    };
    d.linha(&[(x0 + 8.0, y - 8.0), (x1 - 8.0, y - 8.0)])
        .linha(&[(x0 + 8.0, y + 8.0), (x1 - 8.0, y + 8.0)]);
    meia_volta(d, x0 + 8.0, -1.0);
    meia_volta(d, x1 - 8.0, 1.0);
    d.encerra();
}
