//! O desenho de cada cilindro de ar, e onde ficam as câmaras dele. Os de óleo com as mesmas
//! escolhas são o mesmo desenho, com as vias `A` e `B`.
//!
//! A via 1 está em (0, 0), o eixo em y = −44, e o êmbolo anda 80 px. No cilindro que só
//! avança por mola a origem é a via 2; o configurável guarda as vias no sítio.

use super::construcao::{Acao, Amortecimento, Construcao, Haste};
use crate::symbols::pneu::tela::{Lado, Tela};
use crate::symbols::pneu::TerminalSimbolo;

const CURSO: f64 = 80.0;
/// A face de trás do êmbolo recolhido, e a largura dele.
const EMBOLO_X: f64 = 12.0;
const LARGURA: f64 = 16.0;
const HASTE: f64 = 112.0;
/// O interior do corpo, da esquerda à direita.
const INTERIOR: [f64; 2] = [-12.0, 124.0];
/// Os dois êmbolos das hastes gémeas: o eixo de cada um.
const GEMEOS: [f64; 2] = [-58.0, -30.0];
/// O cilindro de várias posições: a via do meio, a da frente, e o êmbolo da haste recolhido.
const MEIO: f64 = 96.0;
const FRENTE: f64 = 216.0;
const DA_HASTE_X: f64 = 108.0;
/// Quanto o segundo cilindro de um simulador de carga está à direita do primeiro.
const ENTRE_CILINDROS: f64 = 168.0;
/// O que o êmbolo de trás anda no desenho.
const CURTO: f64 = 40.0;

fn corpo(t: &mut Tela, haste: Haste, w: f64) {
    t.camada("Casing").caixa([-20.0, -76.0, w + 32.0, 64.0]);
    if haste.gemeas() {
        // Com a parede do meio.
        t.caixa([-12.0, -70.0, w + 16.0, 52.0]);
        t.caixa([0.0, -46.0, w - 8.0, 4.0]);
    } else {
        t.caixa([-12.0, -68.0, w + 16.0, 48.0]);
    }
    porta(t, 0.0);
    porta(t, w);
}

pub(in crate::symbols::pneu) fn porta(t: &mut Tela, x: f64) {
    (t.camada("Port")).triangulo([(x - 4.0, -12.0), (x + 4.0, -12.0), (x, -4.0)]);
}

/// Um êmbolo dentro do corpo: o eixo, e a meia altura dele, da haste, da manga e da mola.
#[derive(Clone, Copy)]
struct Furo {
    eixo: f64,
    embolo: f64,
    haste: f64,
    manga: f64,
    mola: f64,
}

const FURO: Furo = Furo {
    eixo: -44.0,
    embolo: 24.0,
    haste: 8.0,
    manga: 14.0,
    mola: 18.0,
};

fn furos(haste: Haste) -> Vec<Furo> {
    if !haste.gemeas() {
        return vec![FURO];
    }
    (GEMEOS.iter())
        .map(|&eixo| Furo {
            eixo,
            embolo: 12.0,
            haste: 5.0,
            manga: 8.0,
            mola: 9.0,
        })
        .collect()
}

impl Furo {
    /// Uma caixa à volta do eixo, de `x` para a direita.
    fn caixa(self, x: f64, w: f64, meia: f64) -> [f64; 4] {
        [x, self.eixo - meia, w, 2.0 * meia]
    }

    fn mola(self, t: &mut Tela, a: f64, b: f64) {
        let voltas = ((b - a) / 13.0).round().clamp(2.0, 6.0) as usize * 2;
        let mut pontos = vec![(a, self.eixo), (a + 2.0, self.eixo)];
        for i in 0..voltas {
            let x = a + 2.0 + (i as f64 + 0.5) * (b - a - 4.0) / voltas as f64;
            let y = if i % 2 == 1 { self.mola } else { -self.mola };
            pontos.push((x, self.eixo + y));
        }
        pontos.extend([(b - 2.0, self.eixo), (b, self.eixo)]);
        t.camada("Spring").linha(&pontos);
    }

    fn embolo(self, t: &mut Tela, x: f64, vedante: bool) {
        (t.camada("Piston")).frente(self.caixa(x, LARGURA, self.embolo));
        if vedante {
            t.cheia(self.caixa(x + 7.0, 2.0, self.embolo));
        }
    }

    /// As mangas do amortecimento, de cada lado do êmbolo.
    fn mangas(self, t: &mut Tela, x: f64, lados: [bool; 2]) {
        t.camada("Cushion");
        for (lado, em) in lados.into_iter().zip([x - 10.0, x + LARGURA]) {
            if lado {
                t.frente(self.caixa(em, 10.0, self.manga));
            }
        }
    }
}

/// Uma linha de cada via até à ponta do triângulo dela.
fn ligacoes(t: &mut Tela, xs: &[f64]) {
    t.camada("Ports");
    for &x in xs {
        t.linha(&[(x, -4.0), (x, 0.0)]);
    }
}

/// O que se vê de fora de cada haste: a ponteira, ou a placa que junta duas.
fn ponteira(t: &mut Tela, haste: Haste, x: f64) {
    if haste.gemeas() {
        t.camada("Yoke");
        t.frente([x, -72.0, 12.0, 56.0]);
        if haste.passante() {
            t.frente([x - HASTE - LARGURA - 132.0, -72.0, 12.0, 56.0]);
        }
    } else {
        t.camada("Rod_Tip").frente([x, -60.0, 16.0, 32.0]);
        if haste.passante() {
            t.frente([x - HASTE - LARGURA - 136.0, -60.0, 16.0, 32.0]);
        }
    }
}

/// Os ímanes são as barras cheias; a ranhura do acoplamento mecânico corre por cima do corpo.
fn carro(t: &mut Tela, x: f64, haste: Haste, lados: [bool; 2]) {
    if haste == Haste::Magnetica {
        FURO.mangas(t, x, lados);
        FURO.embolo(t, x, false);
        t.camada("Magnet");
        for dx in [2.0, 10.5] {
            t.cheia([x + dx, -64.0, 3.5, 40.0]);
        }
        t.camada("Carriage").frente([x - 12.0, -100.0, 40.0, 24.0]);
        for dx in [2.0, 10.5] {
            t.cheia([x + dx, -94.0, 3.5, 16.0]);
        }
        t.camada("Coupling");
        for dx in [3.75, 12.25] {
            t.tracejada(&[(x + dx, -78.0), (x + dx, -64.0)]);
        }
    } else {
        t.camada("Rail").caixa([-8.0, -80.0, 128.0, 4.0]);
        FURO.mangas(t, x, lados);
        t.camada("Coupling").frente([x + 4.0, -82.0, 8.0, 14.0]);
        FURO.embolo(t, x, true);
        t.camada("Carriage").frente([x - 8.0, -92.0, 32.0, 12.0]);
    }
}

/// O desenho com o êmbolo a `pos` do curso (de 0 a 1), e as vias.
pub fn svg(classe: &str, c: Construcao, pos: f64) -> (String, Vec<TerminalSimbolo>) {
    let mut t = Tela::default();
    let x = EMBOLO_X + CURSO * pos;
    let desvio = desvio(classe);
    t.origem.0 = desvio;
    corpo(&mut t, c.haste, 120.0);
    let amortece = c.amortecimento != Amortecimento::Nenhum;
    let lados = [Acao::AvancoPorMola, Acao::RecuoPorMola].map(|sem| amortece && c.acao != sem);
    let furos = furos(c.haste);
    for furo in &furos {
        match c.acao {
            Acao::Dupla => {}
            Acao::RecuoPorMola => furo.mola(&mut t, x + LARGURA, INTERIOR[1]),
            Acao::AvancoPorMola => furo.mola(&mut t, INTERIOR[0], x),
        }
    }
    if c.haste.carro() {
        carro(&mut t, x, c.haste, lados);
    } else {
        for furo in &furos {
            t.camada("Rod");
            if c.haste.passante() {
                t.frente(furo.caixa(x - 120.0, 120.0, furo.haste));
            }
            t.frente(furo.caixa(x + LARGURA, HASTE, furo.haste));
            furo.mangas(&mut t, x, lados);
            furo.embolo(&mut t, x, true);
        }
        ponteira(&mut t, c.haste, x + LARGURA + HASTE);
    }
    if c.amortecimento == Amortecimento::Regulavel {
        (t.camada("Cushion_Adjustment")).seta((x - 9.0, -24.0), (x + 25.0, -64.0), [9.0, 3.0]);
    }
    let [avanco, recuo] = match super::de_oleo(classe) {
        true => [("A", 0.0), ("B", 120.0)],
        false => [("1", 0.0), ("2", 120.0)],
    };
    let vias: &[(&'static str, f64)] = match c.acao {
        Acao::Dupla => &[avanco, recuo],
        Acao::RecuoPorMola => &[avanco],
        Acao::AvancoPorMola => &[recuo],
    };
    ligacoes(&mut t, &vias.iter().map(|v| v.1).collect::<Vec<_>>());
    for &(nome, em) in vias {
        let em = em + desvio;
        t.via(nome, (em as i32, 0), Lado::Sul, (em + 8.0, 2.5));
    }
    let [x, y, w, h] = match c.haste {
        Haste::Uma | Haste::Gemeas => [-32, -88, 284, 104],
        Haste::Passante | Haste::GemeasPassantes => [-140, -88, 392, 104],
        Haste::Magnetica | Haste::Mecanica => [-32, -112, 176, 128],
    };
    t.fecha([x + desvio as i32, y, w, h])
}

/// No que só avança por mola não há via 1: a peça anda para a 2 ficar na origem.
fn desvio(classe: &str) -> f64 {
    match classe {
        super::AVANCO_POR_MOLA => -120.0,
        _ => 0.0,
    }
}

/// O cilindro de várias posições: um êmbolo solto que empurra o da haste até meio.
pub fn svg_posicoes(pos: f64) -> (String, Vec<TerminalSimbolo>) {
    let mut t = Tela::default();
    let (a, b) = embolos_das_posicoes(pos);
    corpo(&mut t, Haste::Uma, FRENTE);
    porta(&mut t, MEIO);
    t.camada("Stop");
    for y in [-68.0, -28.0] {
        t.caixa([68.0, y, 8.0, 8.0]);
    }
    (t.camada("Rod")).frente([a + LARGURA, -50.0, 80.0, 12.0]);
    FURO.embolo(&mut t, a, true);
    (t.camada("Rod")).frente(FURO.caixa(b + LARGURA, HASTE, FURO.haste));
    FURO.embolo(&mut t, b, true);
    ponteira(&mut t, Haste::Uma, b + LARGURA + HASTE);
    ligacoes(&mut t, &[0.0, MEIO, FRENTE]);
    for (nome, x) in [("1", 0.0), ("2", MEIO), ("3", FRENTE)] {
        t.via(nome, (x as i32, 0), Lado::Sul, (x + 8.0, 2.5));
    }
    t.fecha([-32, -88, 380, 104])
}

/// Um cilindro preso a um músculo: sem ponteira, que é a placa do músculo, e sem as vias, que são
/// dele.
pub(in crate::symbols::pneu) fn cilindro_do_musculo(t: &mut Tela, pos: f64) {
    let x = EMBOLO_X + CURSO * pos;
    corpo(t, Haste::Uma, 120.0);
    (t.camada("Rod")).frente(FURO.caixa(x + LARGURA, HASTE, FURO.haste));
    FURO.embolo(t, x, true);
    ligacoes(t, &[0.0, 120.0]);
}

/// Onde se desenham o êmbolo de trás e o da haste. O de trás fica encostado até ao fim do curso
/// dele: é aí que o ar o deixa.
fn embolos_das_posicoes(pos: f64) -> (f64, f64) {
    let anda = CURSO * pos;
    (EMBOLO_X + anda.min(CURTO), DA_HASTE_X + anda)
}

/// Uma parte do interior com o ar de uma via: o índice da via e a área, em px.
pub type Zona = (usize, [f64; 4]);

/// As câmaras com o êmbolo a `pos`, fora das hastes, que têm o fundo da folha.
pub fn zonas(classe: &str, c: Construcao, pos: f64) -> Vec<Zona> {
    let x = EMBOLO_X + CURSO * pos;
    let [e, d] = INTERIOR;
    let desvio = desvio(classe);
    let mut out = Vec::new();
    for furo in furos(c.haste) {
        let haste = [
            if c.haste.passante() { furo.haste } else { 0.0 },
            if c.haste.carro() { 0.0 } else { furo.haste },
        ];
        for (lado, [x0, x1]) in [[e, x], [x + LARGURA, d]].into_iter().enumerate() {
            out.extend(a_volta(lado, [x0 + desvio, x1 + desvio], furo, haste[lado]));
        }
    }
    out
}

/// As do cilindro de várias posições.
pub fn zonas_das_posicoes(pos: f64) -> Vec<Zona> {
    let (a, b) = embolos_das_posicoes(pos);
    let [e, d] = INTERIOR;
    let d = d + FRENTE - 120.0;
    let mut out = a_volta(0, [e, a], FURO, 0.0);
    out.extend(a_volta(1, [a + LARGURA, b], FURO, 6.0));
    out.extend(a_volta(2, [b + LARGURA, d], FURO, FURO.haste));
    out
}

/// As de dois cilindros presos pela mesma haste, com o corpo `acima` do de um só. Pela ordem das
/// vias no cálculo: o êmbolo e a haste do primeiro, e as mesmas do segundo.
pub fn zonas_do_simulador(acima: f64, pos: f64) -> Vec<Zona> {
    let x = EMBOLO_X + CURSO * pos;
    let [e, d] = INTERIOR;
    let segundo = x + ENTRE_CILINDROS;
    let furo = Furo {
        eixo: FURO.eixo - acima,
        ..FURO
    };
    let mut out = a_volta(0, [e, x], furo, 0.0);
    out.extend(a_volta(1, [x + LARGURA, d], furo, FURO.haste));
    let fim = d + ENTRE_CILINDROS;
    out.extend(a_volta(2, [segundo + LARGURA, fim], furo, 0.0));
    out.extend(a_volta(3, [e + ENTRE_CILINDROS, segundo], furo, FURO.haste));
    out
}

/// Uma câmara entre `x0` e `x1`: por cima e por baixo da haste, se lá houver uma.
fn a_volta(via: usize, [x0, x1]: [f64; 2], furo: Furo, haste: f64) -> Vec<Zona> {
    let (topo, h) = (furo.eixo - furo.embolo, furo.embolo - haste);
    let em = |y: f64, h: f64| (via, [x0, y, x1 - x0, h]);
    match haste > 0.0 {
        true => vec![em(topo, h), em(furo.eixo + haste, h)],
        false => vec![em(topo, 2.0 * h)],
    }
}
